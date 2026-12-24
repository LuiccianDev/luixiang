<div align="center">
  <br />
  <img src="./docs/assets/luixiang-logo-editorial.png" alt="Luixiang" width="144" height="144" />
  <br />
  <br />

  <h1>Luixiang</h1>

</div>

<div align="center">

![Version](https://img.shields.io/badge/version-0.1.0-111318?style=flat-square)
![Platforms](https://img.shields.io/badge/platforms-Windows%2010%2F11%20%C2%B7%20Android-2563EB?style=flat-square)
![Desktop](https://img.shields.io/badge/desktop-Tauri%20v2%20%C2%B7%20Rust%20%C2%B7%20React%2019-F59E0B?style=flat-square)
![Android](https://img.shields.io/badge/android-Kotlin%202.4%20%C2%B7%20Compose-10B981?style=flat-square)
[![License](https://img.shields.io/badge/license-MIT-8B5CF6?style=flat-square)](./LICENSE)

**Luixiang** integrates a native floating Notch/Island overlay for Windows (WASAPI audio, AI dictation, DPAPI vault, and local MCP server) with the **DeskDeck** touch console for Android (live telemetry, media control, and remote agent approval).

[Architecture](#architecture) &nbsp;&middot;&nbsp;
[Quick Start](#quick-start) &nbsp;&middot;&nbsp;
[Commands](#commands) &nbsp;&middot;&nbsp;
[Security](#security) &nbsp;&middot;&nbsp;
[Documentation](#documentation) &nbsp;&middot;&nbsp;
[Contributing](#contributing) &nbsp;&middot;&nbsp;
[Changelog](#changelog)

</div>

---

## Architecture

The desktop and Android components maintain independent toolchains (`npm`/`Cargo` and `Gradle`), communicating in real time over **Tauri v2 IPC** on Windows and the **DeskDeck v1.2** protocol between both devices:

```mermaid
flowchart LR
  subgraph WIN["Windows 10/11: Luixiang Notch (src/ + rust-windows/)"]
    UI["Web UI / WebView2\nReact 19 · Vite 8 · Tailwind v4 · WebGL"]
    RUST["Native Host Tauri v2 + Rust\nWASAPI · GSMTC · DPAPI · SQLite WAL"]
    MCP["Local MCP Server\nluixiang-mcp.exe · Named Pipe DACL · 28 tools"]
    UI <-->|"IPC nativeIpc.ts"| RUST
    RUST <--> MCP
  end

  subgraph BRIDGE["DeskDeck Bridge v1.2 (Opt-in · 7 capabilities)"]
    USB["USB adb reverse\n127.0.0.1:8765"]
    WIFI["Wi-Fi LAN\nTLS 1.3 wss:// + QR 60 s"]
    BT["Bluetooth Classic RFCOMM\nSPP NDJSON + 1st-frame Auth"]
  end

  subgraph AND["Android: DeskDeck (app-android/)"]
    CLIENT["DeskDeckClient + HostMonitorService\nKtor 3.1.2 · Keystore AES-256-GCM"]
    COMPOSE["Jetpack Compose Material 3\n9 pages 1:1 · 240° Arcs 60 fps"]
    CLIENT <--> COMPOSE
  end

  RUST <--> USB <--> CLIENT
  RUST <--> WIFI <--> CLIENT
  RUST <--> BT <--> CLIENT
```

---

## Quick Start

Requires **Node.js 20+**, **Rust** with **MSVC Build Tools** (Windows), and **Android SDK** (only to build `app-android/`).

```powershell
# 1. Install Web / Tauri dependencies
npm install

# 2. Windows Native Desktop (Tauri v2 + Vite 8 HMR at http://127.0.0.1:3000)
npm run dev:desktop

# 3. Per-platform verification from the repo root
npm run lint && npm run test && npm run build   # Frontend TS
npm run rust:check && npm run rust:test          # Windows Rust host (requires MSVC link.exe)
npm run android:test                             # DeskDeck Android (JVM/Robolectric tests)
npm run android:adb-reverse                      # USB tunnel adb reverse tcp:8765 tcp:8765
```

---

## Commands

| Command | Scope | Description |
| :--- | :--- | :--- |
| `npm run dev` | Vite | Vite 8 HMR server at `127.0.0.1:3000` (started automatically by `dev:desktop`). |
| `npm run dev:desktop` | Windows | Builds `luixiang-mcp` in debug mode and launches Tauri v2 dev from `rust-windows/`. |
| `npm run lint` / `test` / `build` | Frontend TS | Typecheck (`tsc --noEmit`), unit tests (`engine` + `connections`), and build into `dist/`. |
| `npm run rust:check` / `rust:test` | Rust Windows | Checks and tests `rust-windows/Cargo.toml`. |
| `npm run build:msi` / `nsis` / `installer` | Win Release | Generates WiX MSI (`es-ES`/`en-US`) and NSIS (`currentUser`) installers with `luixiang.exe` + `luixiang-mcp.exe`. |
| `npm run android:test` / `android:build` | Android | Runs `:app:testDebugUnitTest` or `:app:assembleDebug` via `scripts/run-android.mjs` (auto-detects SDK and `debug.keystore`). |
| `npm run android:install` / `android:reinstall` | Android USB | Installs `:app:installDebug` on the connected phone (`reinstall` uninstalls first if the signature or `applicationId` changed). |
| `npm run android:adb-reverse` / `android:stop` | USB Bridge | Opens `adb reverse tcp:8765 tcp:8765` by auto-detecting `adb`, or stops the Gradle daemon (`--stop`) to free RAM. |

---

## Security

- **Zero-Secrets in Frontend:** No API key inputs or credentials in `localStorage` or `config.json`. On native Windows, secrets (`luixiang/gemini_api` and `luixiang/deskdeck_bridge_token`) live encrypted in **DPAPI** behind a fail-closed **Windows Hello** gate; SMART dictation (STT) and `Ask AI` run exclusively in Rust (`ai_service.rs`).
- **Opt-In Android Bridge (3 Transports):** Disabled by default (`0` sockets). Supports **USB (`adb reverse`)**, **Wi-Fi LAN (`wss://` TLS 1.3 + `SHA-256` pinning + 60 s QR)** —requires a **Private** network profile and a TCP `8765` rule in Windows Firewall (see [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md))— and **Bluetooth Classic RFCOMM** with an NDJSON handshake in the first frame. On Android, tokens are encrypted in **Android Keystore (`AES-256-GCM`)**.
- **100% Local MCP Server:** Zero TCP ports; operates over `stdio` (`luixiang-mcp.exe`) ↔ private Named Pipe with a `USER_SID` DACL, 13 permissions off by default, an approval gate in the Notch (`120 s` + `WTS_SESSION_LOCK`), and **0-byte** payload auditing.

For the private vulnerability reporting protocol and full scope, see [`SECURITY.md`](./SECURITY.md) and [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md).

---

## Documentation

| Document | Contents |
| :--- | :--- |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | 3-layer web architecture, Tauri v2 host, `command_bus.rs`, and relationship with Android. |
| [`docs/SECURITY_AND_VAULT.md`](./docs/SECURITY_AND_VAULT.md) | Zero-Secrets policy, DPAPI vault, Bridge v1.2 security, local MCP, and verification controls. |
| [`docs/ANDROID_CONNECTION_GUIDE.md`](./docs/ANDROID_CONNECTION_GUIDE.md) | **Single source for connection and Windows Firewall** (`Private` profile TCP `8765`, USB, Wi-Fi QR, and Bluetooth RFCOMM). |
| [`docs/IPC_CONTRACTS.md`](./docs/IPC_CONTRACTS.md) | `invoke` commands and `emit` events between `src/engine/nativeIpc.ts` and `rust-windows/src/ipc/`. |
| [`docs/PERSISTENCE_AND_STORAGE.md`](./docs/PERSISTENCE_AND_STORAGE.md) | `config.json` schemas, SQLite WAL (`luixiang.db`), `.bak` backups, and exclusions. |
| [`docs/MCP_AND_AGENTS.md`](./docs/MCP_AND_AGENTS.md) | The 13 granular permissions, 28 tools, 5 compatible clients, and `120 s` approval cards. |
| [`docs/PACKAGING_AND_RELEASE.md`](./docs/PACKAGING_AND_RELEASE.md) | MSI/NSIS packaging, Authenticode signing, and Windows release checklist. |
| [`app-android/docs/BRIDGE_PROTOCOL.md`](./app-android/docs/BRIDGE_PROTOCOL.md) | **Single Bridge v1.2 contract** (REST, WebSocket `/ws`, events, commands, and Bluetooth RFCOMM). |
| [`app-android/docs/ARCHITECTURE.md`](./app-android/docs/ARCHITECTURE.md) | Android MVVM topology, recomposition isolation, and ANR prevention. |
| [`DESIGN.md`](./DESIGN.md) / [`AGENTS.md`](./AGENTS.md) | OLED/Liquid Glass visual constitution and engineering guide for desktop (`app-android/DESIGN.md` and `app-android/AGENTS.md` for Android). |

---

## Contributing

See [`CONTRIBUTING.md`](./CONTRIBUTING.md) for local requirements, workflow on `master`, and verification commands before submitting changes.

---

## Changelog

Current version **`v0.1.0`**. Change history is maintained in [`CHANGELOG.md`](./CHANGELOG.md).

---

## License

Distributed under the **MIT License**. See [`LICENSE`](./LICENSE) for details.
