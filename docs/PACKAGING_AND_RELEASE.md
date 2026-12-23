# PACKAGING_AND_RELEASE.md — Empaquetado, Firma Authenticode y Distribución en Windows

Guía oficial para compilar, empaquetar, firmar y distribuir **Luixiang Desktop Notch Studio** (**v0.1.0**) en **Windows 10 / 11**, asegurando que el ejecutable principal (`luixiang.exe`) y el helper MCP (`luixiang-mcp.exe`) se instalen juntos de forma determinista y sin fricciones de Firewall ni SmartScreen.

---

## 1. Estructura del Paquete Instalado en Windows

`rust-windows/Cargo.toml` declara ambos binarios (`luixiang` y `luixiang-mcp`), por lo que Tauri v2 los empaqueta automáticamente en el mismo directorio de instalación para que `resolve_mcp_helper_path()` (`mcp_client_config.rs`) encuentre siempre a su binario hermano `luixiang-mcp.exe`:

### Instalación por Usuario — NSIS (`installMode: "currentUser"`, sin elevación UAC)
```text
%LOCALAPPDATA%\Programs\Luixiang Notch\
├── luixiang.exe              # Aplicación principal (Host Tauri v2 + Win32 + Bridge + MCP + IPC)
├── luixiang-mcp.exe          # Helper ligero stdio / --hook-approve (JSON-RPC 2.0 ↔ Named Pipe por SID)
└── uninstall.exe             # Desinstalador limpio registrado en Aplicaciones instaladas del usuario
```

### Instalación Corporativa / Sistema — WiX MSI (`es-ES` y `en-US`)
```text
%ProgramFiles%\Luixiang Notch\
├── luixiang.exe
└── luixiang-mcp.exe          # Gestionado por Windows Installer (upgradeCode fijo 7d3e94c2-8b6a-4f41-9d8c-2f5c1e8b4a10)
```

> **Nota técnica importante sobre Tauri v2 y WiX:** No añadas `"externalBin"` para `luixiang-mcp` en `rust-windows/tauri.conf.json`. Al estar declarado como `[[bin]]` en `Cargo.toml`, Tauri ya lo incluye en el instalador; duplicarlo mediante `externalBin` provoca el error `LGHT0204: ICE30` en WiX (`light.exe`).

> **Preservación de datos entre actualizaciones y desinstalaciones:** Ni el instalador MSI ni el desinstalador NSIS borran `%APPDATA%\Luixiang\config.json`, `%LOCALAPPDATA%\Luixiang\luixiang.db`, `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.key.dpapi` ni los slots de Windows Credential Manager (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`).

---

## 2. Compilación de Producción y Generación de Instaladores (MSI / NSIS)

Desde la raíz del proyecto (`luixiang`):

```powershell
# 1. Puerta de calidad previa (tipos + tests TS + tests Rust)
npm ci
npm run lint
npm run test
npm run rust:test

# 2. Generar instaladores nativos de Windows (ejecuta automáticamente "npm run build" antes de empaquetar)
npm run build:msi        # Genera solo los instaladores WiX MSI (es-ES y en-US)
npm run build:nsis       # Genera solo el instalador NSIS (selector Spanish / English)
npm run build:installer  # Genera ambos paquetes (MSI + NSIS) en una sola corrida
```

### Artefactos Generados

- **WiX MSI (español):** `rust-windows/target/release/bundle/msi/Luixiang Notch_0.1.0_x64_es-ES.msi`
- **WiX MSI (inglés):** `rust-windows/target/release/bundle/msi/Luixiang Notch_0.1.0_x64_en-US.msi`
- **NSIS Setup (selector interactivo Español / Inglés, `currentUser`, compresión `lzma`):** `rust-windows/target/release/bundle/nsis/Luixiang Notch_0.1.0_x64-setup.exe`

### Compilación Manual de Binarios Sueltos (`--release`)

```powershell
cd rust-windows
cargo test --release
cargo build --release --bins
```

### Perfil de Optimización Activo en `rust-windows/Cargo.toml`
```toml
[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
strip = "symbols"
panic = "abort"
```

---

## 3. Firma Digital Authenticode (Por Qué Es Crítica para Distribución Pública)

Firmar tanto `luixiang.exe`, `luixiang-mcp.exe` como los instaladores `.msi` y `-setup.exe` con un certificado **Code Signing (OV/EV o Azure Trusted Signing)** cumple dos objetivos:

1. **Evita advertencias de Windows SmartScreen** al distribuir a usuarios finales.
2. **Habilita verificación Authenticode completa en MCP:** `luixiang.exe` comprueba con `WinVerifyTrust` la firma digital del proceso cliente que conecta al Named Pipe y advierte explícitamente ante binarios sin firma o *script runners* (`node.exe`, `python.exe`).

```powershell
# Firma automática durante `npm run build:installer` vía `bundle.windows.signCommand`
# (`scripts/sign-windows.mjs`). Si las variables no están definidas, la firma se omite
# limpiamente en local; en CI/release se exige con `REQUIRE_WINDOWS_SIGNING=1`
# (fallo cerrado con `resolveExitCode` estricto).
$env:WINDOWS_CERT_THUMBPRINT = "<THUMBPRINT_CERTIFICADO>"
# Alternativa con archivo PFX:
# $env:WINDOWS_CERT_PFX_PATH = "C:\ruta\certificado.pfx"
# $env:WINDOWS_CERT_PFX_PASSWORD = "<PASSWORD_PFX>"
# Opcionales:
# $env:WINDOWS_SIGN_TIMESTAMP_URL = "http://timestamp.digicert.com"
# $env:WINDOWS_SIGNTOOL_PATH = "signtool.exe"
npm run build:installer

# Ejemplo de firma manual con signtool.exe y sello de tiempo RFC 3161
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
  /sha1 <THUMBPRINT_CERTIFICADO> `
  rust-windows\target\release\luixiang.exe `
  rust-windows\target\release\luixiang-mcp.exe `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_es-ES.msi" `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_en-US.msi" `
  "rust-windows\target\release\bundle\nsis\Luixiang Notch_0.1.0_x64-setup.exe"
```

### Firma y Empaquetado de Producción en Android (DeskDeck)

Las compilaciones locales rápidas firmadas con `debugConfig` usan los scripts `local-release`:

```powershell
npm run android:build-local-release    # :app:assembleLocalRelease (firmado con debug.keystore)
npm run android:install-local-release  # :app:installLocalRelease (pruebas locales en dispositivo)
```

Para generar artefactos de producción firmados (`release`), configura las variables de entorno del keystore (`app-android/app/build.gradle.kts`, alias `upload`):

```powershell
$env:KEYSTORE_PATH = "C:\ruta\my-upload-key.jks"
$env:STORE_PASSWORD = "<STORE_PASSWORD>"
$env:KEY_PASSWORD = "<KEY_PASSWORD>"

npm run android:build-release   # :app:assembleRelease (APK firmado de producción)
npm run android:bundle-release  # :app:bundleRelease (AAB firmado para Google Play)
```

---

## 4. Reglas de Firewall de Windows (Solo Red Privada y Opt-in)

- **Modo USB (`adb reverse`, predeterminado):** **No requiere ninguna regla de Firewall**, ya que escucha exclusivamente en loopback (`127.0.0.1:8765`).
- **Modo Bluetooth RFCOMM (SPP):** **No requiere reglas de Firewall ni puertos TCP** (`AF_BTH`/`BTHPROTO_RFCOMM`).
- **Modo Wi-Fi LAN (`wss://`, opt-in):** Crear una regla de entrada restringida **únicamente al perfil de Red Privada (`Private`)** para el binario instalado `luixiang.exe` en TCP `8765`. **Nunca abrir el perfil `Public`.** (`bridge_firewall_status` en `ipc/bridge_cmds.rs` audita automáticamente que la regla no incluya `Public` y formatea el comando PowerShell con comillas simples seguras). El instalador WiX MSI (`rust-windows/wix/firewall.wxs`, con `Directory="SystemFolder"`) gestiona automáticamente la regla `Luixiang Android Bridge (LAN Privada TLS)` al instalar y desinstalar; el hook NSIS `currentUser` (`rust-windows/nsis/hooks.nsh`) no invoca `netsh add rule` sin privilegios elevados y conserva intactos los datos de usuario. Ver [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) para diagnóstico y reglas de desarrollo.

```powershell
# Regla segura para instalación NSIS currentUser (ajustar ruta a $env:ProgramFiles si se instaló vía MSI)
New-NetFirewallRule `
  -DisplayName "Luixiang Android Bridge (LAN Privada TLS)" `
  -Direction Inbound `
  -Program "$env:LOCALAPPDATA\Programs\Luixiang Notch\luixiang.exe" `
  -Protocol TCP `
  -LocalPort 8765 `
  -Profile Private `
  -Action Allow
```

---

## 5. Inicio Automático y Ciclo de Vida de Servicios

1. **Inicio con Windows (opt-in):** registrado en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` sin privilegios de administrador (`asInvoker`).
2. **Respeto estricto al estado opt-in al arrancar (`main.rs`):**
   - Android Bridge abre `0` sockets salvo que `android_bridge.enabled == true` **y** `android_bridge.auto_start_with_notch == true`.
   - El servidor MCP crea `0` instancias de Named Pipe salvo que `mcp_server.enabled == true`.
   - Al salir desde el menú de bandeja (`Salir de Luixiang`), se detienen ordenadamente `StayAwakeManager` (restaurando `ES_CONTINUOUS`), `MediaServiceHandle`, `McpServerManager`, `BridgeServerManager`, el tracker click-through y el hilo de `RegisterHotKey`.

---

## 6. Checklist Pre-Release en Windows

- [ ] `npm run check:release`, `npm run verify:contracts`, `npm run lint`, `npx tsc --noEmit --noUnusedLocals --noUnusedParameters`, `npm run test`, `npm run rust:test` y `npm run android:test` aprobados en verde (o todos los jobs de [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) en verde).
- [ ] `npm run build:installer` genera `.msi` (`es-ES` y `en-US`) y `-setup.exe` (NSIS) sin errores.
- [ ] Instalador NSIS probado en cuenta estándar sin elevación UAC, verificando presencia conjunta de `luixiang.exe` y `luixiang-mcp.exe` y desinstalación limpia desde Configuración de Windows.
- [ ] Binarios e instaladores firmados y verificados con `signtool verify /pa` (para distribución externa).
- [ ] Regla de Firewall verificada en perfil `Private` únicamente (bloqueada en `Public`).
- [ ] Actualización de versión `v0.1.0 -> v0.1.x` conserva `config.json`, `luixiang.db`, certificados DPAPI y credenciales sin pedir reconfiguración.
- [ ] Controles de seguridad y conectividad de [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md) y [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) validados.

---

## 7. Automatización CI/CD y Releases en GitHub Actions

El repositorio centraliza la verificación multi-stack y la publicación de tags en `.github/workflows/` junto con `scripts/release.mjs`:

| Workflow / Script | Disparador | Propósito |
| :--- | :--- | :--- |
| [`.github/workflows/pr-governance.yml`](../.github/workflows/pr-governance.yml) | `pull_request` | Valida títulos semánticos (*Conventional Commits*) mediante `Semantic PR Title`. |
| [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) | `push` (`master`), `pull_request`, `workflow_call`, `schedule` | Filtra rutas afectadas y ejecuta el job unificado `Manifests, Scripts & Contracts` (`node --check`, `node --test scripts/*.test.mjs`, `npm run verify:contracts`), TypeScript (`tsc` estricto, `test`, `build`), Rust (`windows-latest`, caché `windows-ci`) y Android (`testDebugUnitTest`), consolidando en `CI Gate`. |
| [`.github/workflows/codeql.yml`](../.github/workflows/codeql.yml) | `push`/`pull_request` (`master`), `schedule` | Análisis estático CodeQL sobre `javascript-typescript` y `actions` en repositorio público. |
| [`.github/workflows/bump-release.yml`](../.github/workflows/bump-release.yml) | `workflow_dispatch` | Sincroniza versión y `CHANGELOG.md` vía `scripts/release.mjs --set-version` (restringido a `refs/heads/master`), valida contratos (`npm run verify:contracts`), abre PR `release/vX.Y.Z` y ejecuta `ci.yml` (en `dry_run` ejecuta también la suite TypeScript local). |
| [`.github/workflows/release.yml`](../.github/workflows/release.yml) | `push` tag `vX.Y.Z`, `workflow_dispatch` | Verifica paridad tag/manifiestos/changelog sobre `refs/tags/` y `commit_sha` inmutable (`--expect-tag`), reutiliza de forma *fail-closed* un run `ci.yml` exitoso del mismo SHA en `origin/master` (o ejecuta `verify-ci` si no existe o si `force_full_ci: true`, validado por `release-gate`), opera en `environment: release`, compila MSI/NSIS en un solo paso (`shared-key: windows-release`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=4`) y APK (falla cerrado si faltan secretos de firma Android salvo `allow_unsigned_prerelease: true`), genera `SHA256SUMS.txt` (sin `--clobber`), atesta procedencia SLSA y publica la GitHub Release. |

### Validación Local de Manifiestos y Notas de Release

```powershell
# Verifica paridad de versión entre package.json, Cargo.toml, tauri.conf.json y build.gradle.kts,
# además del invariante WiX (luixiang-mcp fuera de bundle.externalBin)
npm run check:release

# Valida un tag candidato contra los manifiestos y CHANGELOG.md
node scripts/release.mjs --check --expect-tag v0.1.0
```
