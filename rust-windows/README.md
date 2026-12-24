# Luixiang Native Windows Host (`rust-windows`)

Native host for **Luixiang Notch** on **Windows 10 / 11**, built with **Tauri v2**, **Rust**, **Axum**, **rusqlite (SQLite WAL)**, and **rustls**. It integrates with the React/WebView interface (`../src/`) and the Android client ([`../app-android/`](../app-android/README.md)).

## Binaries

The `luixiang-desktop-notch` crate ([`Cargo.toml`](./Cargo.toml)) compiles two binaries packaged together in the Windows installers:

| Binary | Entry Point | Role |
| :--- | :--- | :--- |
| **`luixiang.exe`** | [`src/main.rs`](./src/main.rs) | `alwaysOnTop` overlay (`main`), on-demand `settings` window, system tray, Android bridge, and MCP runtime. |
| **`luixiang-mcp.exe`** | [`src/bin/luixiang_mcp.rs`](./src/bin/luixiang_mcp.rs) | `stdio` (`JSON-RPC 2.0`) and `--hook-approve` helper connected to `luixiang.exe` via a local Named Pipe. |

## Requirements

- **Rust (MSVC toolchain)** + **Cargo**
- **Visual Studio 2022 Build Tools C++** (Windows SDK for `link.exe` and Win32/WinRT APIs)
- **Node.js 20+** at the repository root (React/Vite frontend and `@tauri-apps/cli`)

## Commands

From the repository root:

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

## Documentation

- [`../docs/ARCHITECTURE.md`](../docs/ARCHITECTURE.md) — WebView, Rust, Android, and MCP flow.
- [`../docs/SECURITY_AND_VAULT.md`](../docs/SECURITY_AND_VAULT.md) — DPAPI vault, Windows Hello, TLS 1.3 Bridge, and MCP Named Pipe.
- [`../docs/IPC_CONTRACTS.md`](../docs/IPC_CONTRACTS.md) — `invoke` commands and `emit` events.
- [`../docs/PERSISTENCE_AND_STORAGE.md`](../docs/PERSISTENCE_AND_STORAGE.md) — `config.json`, SQLite WAL, and `.bak` backups.
- [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md) — Windows Private Firewall and Android pairing.
- [`../docs/PACKAGING_AND_RELEASE.md`](../docs/PACKAGING_AND_RELEASE.md) — MSI/NSIS packaging and Authenticode signing.
