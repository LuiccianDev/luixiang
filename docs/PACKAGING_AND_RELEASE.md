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
# Ejemplo de firma con signtool.exe y sello de tiempo RFC 3161
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 `
  /sha1 <THUMBPRINT_CERTIFICADO> `
  rust-windows\target\release\luixiang.exe `
  rust-windows\target\release\luixiang-mcp.exe `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_es-ES.msi" `
  "rust-windows\target\release\bundle\msi\Luixiang Notch_0.1.0_x64_en-US.msi" `
  "rust-windows\target\release\bundle\nsis\Luixiang Notch_0.1.0_x64-setup.exe"
```

---

## 4. Reglas de Firewall de Windows (Solo Red Privada y Opt-in)

- **Modo USB (`adb reverse`, predeterminado):** **No requiere ninguna regla de Firewall**, ya que escucha exclusivamente en loopback (`127.0.0.1:8765`).
- **Modo Bluetooth RFCOMM (SPP):** **No requiere reglas de Firewall ni puertos TCP** (`AF_BTH`/`BTHPROTO_RFCOMM`).
- **Modo Wi-Fi LAN (`wss://`, opt-in):** Crear una regla de entrada restringida **únicamente al perfil de Red Privada (`Private`)** para el binario instalado `luixiang.exe` en TCP `8765`. **Nunca abrir el perfil `Public`.** (`bridge_firewall_status` en `ipc/bridge_cmds.rs` audita automáticamente que la regla no incluya `Public`). Ver [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) para diagnóstico y reglas de desarrollo.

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

## 6. Automatización CI/CD y Checklist Pre-Release

### 6.1 Puertas Automáticas en GitHub Actions

- **Integración Continua ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)):** Se ejecuta automáticamente en cada `pull_request` y `push` a `master` con 4 jobs en paralelo:
  - `typescript` (`ubuntu-latest`): `npm ci`, `npm run lint`, `npm run test` y `npm run build`.
  - `contracts` (`ubuntu-latest`): `npm run verify:contracts` (paridad de versiones entre los 4 manifiestos, contratos IPC Tauri y contrato DeskDeck Bridge v1.2).
  - `rust` (`windows-latest`): `npm run rust:check` y `npm run rust:test` con caché de Cargo.
  - `android` (`ubuntu-latest`, Java 21): `npm run android:test` mediante `scripts/run-android.mjs` con caché de Gradle.
- **Publicación por Etiqueta ([`.github/workflows/release.yml`](../.github/workflows/release.yml)):** Al publicar un tag `v*` (por ejemplo `v0.1.1`), valida paridad de versión contra el tag (`scripts/check-manifests.mjs --tag`), ejecuta `npm run build:installer` en `windows-latest` verificando la presencia de `luixiang.exe`, `luixiang-mcp.exe`, los instaladores `.msi` (`es-ES`, `en-US`) y NSIS `-setup.exe`, compila el `.apk` de Android (`assembleRelease` si existen secretos `KEYSTORE_PATH`/`ANDROID_KEYSTORE_BASE64`, `STORE_PASSWORD` y `KEY_PASSWORD`, o `assembleLocalRelease` como respaldo) y adjunta todos los artefactos junto con `SHA256SUMS.txt` a un **GitHub Release en borrador (draft)**.

### 6.2 Checklist Pre-Release en Windows

- [ ] Todos los jobs de [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) (`typescript`, `contracts`, `rust`, `android`) y `npm run verify:contracts` aprobados en verde.
- [ ] El workflow [`.github/workflows/release.yml`](../.github/workflows/release.yml) (o `npm run build:installer` local) genera `.msi` (`es-ES` y `en-US`), `-setup.exe` (NSIS) y `.apk` de Android verificando la presencia de `luixiang.exe` y `luixiang-mcp.exe`.
- [ ] Instalador NSIS probado en cuenta estándar sin elevación UAC, verificando presencia conjunta de `luixiang.exe` y `luixiang-mcp.exe` y desinstalación limpia desde Configuración de Windows.
- [ ] Binarios e instaladores firmados y verificados con `signtool verify /pa` (para distribución externa).
- [ ] Regla de Firewall verificada en perfil `Private` únicamente (bloqueada en `Public`).
- [ ] Actualización de versión `v0.1.0 → v0.1.x` conserva `config.json`, `luixiang.db`, certificados DPAPI y credenciales sin pedir reconfiguración.
- [ ] Controles de seguridad y conectividad de [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md) y [`ANDROID_CONNECTION_GUIDE.md`](./ANDROID_CONNECTION_GUIDE.md) validados.
