# Luixiang Native Windows Host (`rust-windows`)

Host nativo de **Luixiang Notch** para **Windows 10 / 11**, construido con **Tauri v2**, **Rust**, **Axum**, **rusqlite (SQLite WAL)** y **rustls**. Se integra con la interfaz React/WebView (`../src/`) y el cliente Android ([`../app-android/`](../app-android/README.md)).

## Binarios

El crate `luixiang-desktop-notch` ([`Cargo.toml`](./Cargo.toml)) compila dos binarios empaquetados juntos en los instaladores Windows:

| Binario | Entrada | Función |
| :--- | :--- | :--- |
| **`luixiang.exe`** | [`src/main.rs`](./src/main.rs) | Overlay `alwaysOnTop` (`main`), ventana `settings` bajo demanda, bandeja del sistema, puente Android y runtime MCP. |
| **`luixiang-mcp.exe`** | [`src/bin/luixiang_mcp.rs`](./src/bin/luixiang_mcp.rs) | Helper `stdio` (`JSON-RPC 2.0`) y `--hook-approve` conectado a `luixiang.exe` vía Named Pipe local. |

## Requisitos

- **Rust (toolchain MSVC)** + **Cargo**
- **Visual Studio 2022 Build Tools C++** (Windows SDK para `link.exe` y APIs Win32/WinRT)
- **Node.js 20+** en la raíz (frontend React/Vite y `@tauri-apps/cli`)

## Comandos

Desde la raíz del proyecto:

```powershell
# Desarrollo nativo en vivo (compila luixiang-mcp debug + Tauri v2 dev sobre Vite HMR)
npm run dev:desktop

# Verificar compilación y pruebas Rust
npm run rust:check
npm run rust:test

# Generar instaladores nativos en rust-windows/target/release/bundle/
npm run build:msi        # WiX MSI (es-ES y en-US)
npm run build:nsis       # NSIS currentUser (Spanish / English, sin UAC)
npm run build:installer  # Ambos paquetes (luixiang.exe + luixiang-mcp.exe)
```

## Documentación

- [`../docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) — Flujo WebView, Rust, Android y MCP.
- [`../docs/SECURITY_AND_VAULT.md`](../docs/SECURITY_AND_VAULT.md) — Bóveda DPAPI, Windows Hello, Puente TLS 1.3 y Named Pipe MCP.
- [`../docs/IPC_CONTRACTS.md`](../docs/IPC_CONTRACTS.md) — Comandos `invoke` y eventos `emit`.
- [`../docs/PERSISTENCE_AND_STORAGE.md`](../docs/PERSISTENCE_AND_STORAGE.md) — `config.json`, SQLite WAL y respaldos `.bak`.
- [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md) — Firewall Privado de Windows y enlace con Android.
- [`../docs/PACKAGING_AND_RELEASE.md`](../docs/PACKAGING_AND_RELEASE.md) — Empaquetado MSI/NSIS y firma Authenticode.
