# Luixiang Native Windows Host (`rust-windows`)

Host nativo de **Luixiang Desktop Notch Studio** (**v0.1.0**) para **Windows 10 / 11**, construido con **Tauri v2**, **Rust** (`windows` `0.58`), **Axum**, **rusqlite (SQLite WAL)** y **rustls**.

Convive en el [monorepo Luixiang](../README.md) junto con la interfaz React/WebView (`../src/`) y el cliente compañero Android ([`../app-android/`](../app-android/README.md)).

---

## Qué Contiene

El crate `luixiang-desktop-notch` ([`Cargo.toml`](./Cargo.toml)) compila dos binarios empaquetados juntos de forma automática en los instaladores Windows:

| Binario | Entrada | Función |
| :--- | :--- | :--- |
| **`luixiang.exe`** | [`src/main.rs`](./src/main.rs) | Ventana overlay transparente `alwaysOnTop` (`main`), ventana `settings` (`960×680`) bajo demanda, bandeja del sistema EN/ES, servidor Android Bridge y runtime MCP. |
| **`luixiang-mcp.exe`** | [`src/bin/luixiang_mcp.rs`](./src/bin/luixiang_mcp.rs) | Helper ligero `stdio` (`JSON-RPC 2.0`) y `--hook-approve` que conecta clientes IA externos con `luixiang.exe` mediante Named Pipe local. |

---

## Estructura de Módulos (`src/`)

```text
rust-windows/
├── Cargo.toml                  # Binarios luixiang + luixiang-mcp y dependencias Win32/WinRT
├── tauri.conf.json             # Overlay main, CSP estricta y bundles WiX MSI / NSIS
├── capabilities/default.json   # Permisos mínimos de ventana y tray para main y settings
└── src/
    ├── lib.rs / main.rs        # Inicialización de host Tauri v2, tray localizada y lifecycle
    ├── bin/luixiang_mcp.rs     # Relay stdio ↔ Named Pipe (4 pruebas)
    ├── desktop_window.rs       # Hooks HWND (WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW), click-through 60 Hz y WTS_SESSION_LOCK
    ├── ipc/                    # Comandos invoke/emit modulares: vault_cmds, bridge_cmds, mcp_cmds, data_cmds, hardware_cmds, window_cmds, tray_i18n
    ├── storage.rs              # %APPDATA%\Luixiang\config.json atómico + SQLite WAL (%LOCALAPPDATA%\Luixiang\luixiang.db)
    ├── vault.rs                # Windows Credential Manager + DPAPI + CredUI + Windows Hello fail-closed
    ├── command_bus.rs          # Puerta unificada de aprobaciones (120 s), espejo Android y auditoría 0 bytes
    ├── android_bridge.rs       # Contratos DeskDeck v1.1/v1.2 y validación anti-CSWSH / TLS / host
    ├── bridge_server/          # Servidor Axum (:8765), dispatcher, HTTP/WS y bt_rfcomm.rs (Bluetooth Classic SPP)
    ├── bridge_tls.rs           # Certificado X.509 P-256 + clave privada cifrada con DPAPI (lan-bridge.key.dpapi)
    ├── bridge_mdns.rs          # Descubrimiento multicast _luixiang._tcp.local
    ├── mcp_server.rs           # Catálogo de 13 permisos (4 categorías) y 28 herramientas
    ├── mcp_runtime/            # Named Pipe con DACL por USER_SID, WinVerifyTrust y ejecución de tools
    ├── mcp_client_config.rs    # Inyector atómico con respaldo .bak para Claude, Cursor, Codex y Antigravity
    ├── hardware_audio/         # WASAPI por app, brillo WMI, GSMTC, Stay Awake, telemetría y autostart
    ├── media_service.rs        # Cliente persistente WinRT GSMTC + carátulas JPEG en data URL
    ├── lyrics_client.rs        # Letras sincronizadas LRC vía allowlist HTTPS hacia LRCLIB
    ├── ai_service.rs           # Dictado SMART y Ask AI directos desde Rust usando clave DPAPI (x-goog-api-key)
    ├── text_injector.rs        # Inyección de texto en ventana activa
    └── hotkeys.rs              # Validación sin colisiones y RegisterHotKey
```

---

## Modelo de Seguridad Nativo

- **Cero secretos en WebView:** `GEMINI_API_KEY` (`luixiang/gemini_api`) y el Bearer token del puente (`luixiang/deskdeck_bridge_token`) residen cifrados en **Windows Credential Manager + DPAPI**, se leen dentro de `Zeroizing<String>` en Rust y cualquier error HTTP de Gemini redacta patrones `AIza...` antes de llegar a la UI.
- **Biometría fail-closed:** `vault.rs` e `ipc/window_cmds.rs` exigen `UserConsentVerifier` (Windows Hello) cuando la política está activa, incluso antes de deshabilitar `requireWindowsHello`.
- **Puente Android opt-in (`:8765` / Bluetooth):** apagado por defecto; USB en `127.0.0.1:8765`, Wi-Fi LAN exige TLS 1.3 + pinning `SHA-256` (regla de Firewall solo en perfil `Private`), Bluetooth RFCOMM exige primer frame `auth` en `5 s`, y todo HTTP rechaza headers `Origin` y `?token=`.
- **MCP 100 % local:** cero puertos TCP; Named Pipe `\\.\pipe\luixiang-mcp-<USER_SID>` con DACL exclusivo del usuario, 13 permisos en `OFF` por defecto, verificación Authenticode / aviso de *script runners* y expiración ante `WTS_SESSION_LOCK`.

Ver el detalle completo en [`../docs/SECURITY_AND_VAULT.md`](../docs/SECURITY_AND_VAULT.md).

---

## Comandos de Desarrollo, Pruebas y Empaquetado

### Requisitos
- **Rust (toolchain MSVC)** + **Cargo**
- **Visual Studio Build Tools C++** (`Microsoft.VisualStudio.Component.VC.Tools.x86.x64` / Windows SDK para `link.exe` y APIs Win32/WinRT)
- **Node.js 20+** en la raíz (para el frontend React/Vite y `@tauri-apps/cli`)

### Ejecución desde la raíz del monorepo

```powershell
# Desarrollo nativo en vivo (compila luixiang-mcp debug + Tauri v2 dev sobre Vite HMR)
npm run dev:desktop

# Verificar compilación y ejecutar las 102 pruebas declaradas (98 lib + 4 luixiang_mcp)
npm run rust:check
npm run rust:test

# Generar instaladores nativos en rust-windows/target/release/bundle/
npm run build:msi        # WiX MSI (es-ES y en-US)
npm run build:nsis       # NSIS currentUser (Spanish / English, sin UAC)
npm run build:installer  # Ambos paquetes (luixiang.exe + luixiang-mcp.exe)
```

---

## Documentación Relacionada

- [`../README.md`](../README.md) — Portada del monorepo completo.
- [`../AGENTS.md`](../AGENTS.md) — Arquitectura y principios de desarrollo del monorepo.
- [`../docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) — Flujo WebView ↔ Rust ↔ Android/MCP.
- [`../docs/IPC_CONTRACTS.md`](../docs/IPC_CONTRACTS.md) — Comandos `invoke` y eventos `emit`.
- [`../docs/PERSISTENCE_AND_STORAGE.md`](../docs/PERSISTENCE_AND_STORAGE.md) — `config.json`, SQLite WAL y respaldos `.bak`.
- [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md) — Firewall Privado de Windows y enlace con DeskDeck.
- [`../docs/PACKAGING_AND_RELEASE.md`](../docs/PACKAGING_AND_RELEASE.md) — MSI/NSIS, firma Authenticode y checklist de release.
