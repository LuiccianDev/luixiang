<div align="center">

# Luixiang Android

**Desktop companion client for Android, live telemetry, and v1.2 bridge with Luixiang Notch**

[![Kotlin](https://img.shields.io/badge/Kotlin-2.4.21-7F52FF?style=flat-square&logo=kotlin&logoColor=white)](https://kotlinlang.org)
[![Jetpack Compose](https://img.shields.io/badge/Jetpack%20Compose-Material%203-6D4CD4?style=flat-square&logo=jetpackcompose&logoColor=white)](https://developer.android.com/compose)
[![Android SDK](https://img.shields.io/badge/Android-SDK%2024%E2%80%9336-1F7A68?style=flat-square&logo=android&logoColor=white)](https://developer.android.com)
[![Protocol](https://img.shields.io/badge/Bridge-Protocol%20v1.2-6D4CD4?style=flat-square)](docs/BRIDGE_PROTOCOL.md)

[Home](../README.md) &middot; [Preview](#interface-preview) &middot; [Pages](#synchronized-pages) &middot; [Architecture](#architecture) &middot; [Transports](#transports-and-windows-pairing) &middot; [Security](#android-security) &middot; [Build](#build-and-tests) &middot; [Documentation](#documentation)

</div>

---

**Luixiang Android** (DeskDeck) is the Android companion app for the [**Luixiang**](../README.md) project, built with **Kotlin `2.4.21`**, **AGP `9.1.1`**, **Jetpack Compose (Material 3)**, and **Ktor `3.1.2`**, under package ID `com.luixiang.deskdeck`.

When no PC is connected, it runs in local standby mode (clock, local notes, timers, and stopwatch with zero idle wakeups); once paired with Windows (`../rust-windows/`), it synchronizes live 1 s telemetry, WASAPI audio, lyrics, Notch controls, and AI agent approvals over the **v1.2** protocol.

---

## Interface Preview

<table>
  <tr>
    <td align="center" width="25%">
      <img src="../docs/assets/screenshots/android-home-portrait.png" alt="DeskDeck Home portrait" width="100%" /><br />
      <sub><strong>Home</strong> &middot; Clock, media, and health</sub>
    </td>
    <td align="center" width="25%">
      <img src="../docs/assets/screenshots/android-music-portrait.png" alt="DeskDeck Music Focus portrait" width="100%" /><br />
      <sub><strong>Music Focus</strong> &middot; Waveform and output</sub>
    </td>
    <td align="center" width="25%">
      <img src="../docs/assets/screenshots/android-deck-portrait.png" alt="DeskDeck Control Deck portrait" width="100%" /><br />
      <sub><strong>Control Deck</strong> &middot; Macros and launchers</sub>
    </td>
    <td align="center" width="25%">
      <img src="../docs/assets/screenshots/android-notch-portrait.png" alt="DeskDeck Notch Controls portrait" width="100%" /><br />
      <sub><strong>Notch &amp; Shelf</strong> &middot; Remote views</sub>
    </td>
  </tr>
</table>

<details>
<summary><strong>Landscape Rail Views &amp; Modular Settings</strong></summary>

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../docs/assets/screenshots/android-home-landscape.png" alt="DeskDeck Home landscape" width="100%" /><br />
      <sub><strong>Landscape Home</strong> &middot; Vertical rail, player, and synced lyrics</sub>
    </td>
    <td align="center" width="50%">
      <img src="../docs/assets/screenshots/android-music-landscape.png" alt="DeskDeck Music Focus landscape" width="100%" /><br />
      <sub><strong>Landscape Music</strong> &middot; Wide waveform and output controls</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="../docs/assets/screenshots/android-notch-landscape.png" alt="DeskDeck Notch Controls landscape" width="100%" /><br />
      <sub><strong>Landscape Notch &amp; Shelf</strong> &middot; Quick actions and clipboard paste</sub>
    </td>
    <td align="center" width="50%">
      <img src="../docs/assets/screenshots/android-settings-workspace.png" alt="DeskDeck Settings Workspace" width="100%" /><br />
      <sub><strong>Settings &rsaquo; Workspace</strong> &middot; Custom Deck profiles and alerts</sub>
    </td>
  </tr>
</table>

</details>

---

## Synchronized Pages

`DeskPageStateDiff.kt` exposes **9 active synchronized pages** in the `HorizontalPager` (the `DeskPageId` enum retains `PRODUCTIVITY` as a 10th value filtered out of the pager):

| # | `DeskPageId` | Page | Primary Role |
| :-: | :--- | :--- | :--- |
| 1 | `HOME` | **Desk Overview** | Digital clock, compact media player, and quick hardware health summary. |
| 2 | `MUSIC` | **Now Playing** | Album art, playback controls, output device picker, and live synced lyrics (`media_lyrics`). |
| 3 | `TELEMETRY_DASHBOARD` | **Live Charts** | 60 fps **240°** arc gauges (CPU, RAM, GPU) with >85 % threshold ticks, history charts, and alerts (`system_stats`). |
| 4 | `DECK_GAUGES` | **Control Deck** | Configurable macro profiles (*Work*, *Gaming*, and custom profiles created in *Settings &rsaquo; Workspace*), app launchers (*Warp*, *Antigravity*, *WhatsApp*, *VS Code*, and more), and correlated `ack` receipts (`action`). |
| 5 | `PC_CONTROLS` | **PC Controls & Audio** | Per-app WASAPI mixer, mic level/mute (`audio_mixer`), brightness, and power actions. |
| 6 | `AGENTS_NOTCH` | **Agents** | Live cards to approve/deny MCP tools and the active sessions list (`agents_mirror`). |
| 7 | `NOTCH_CONTROLS` | **Notch & Shelf** | Quick Notch actions (`notch_controls`) and direct send / **Share (`ACTION_SEND`)** → Shelf. |
| 8 | `STAY_AWAKE` | **Stay Awake** | Synchronized Keep-Awake dial and Pomodoro timer (`stay_awake_pomodoro`). |
| 9 | `NOTES` | **Notes** | Pinned quick notes synchronized bidirectionally with SQLite on Windows (`notes_sync`). |

Built with the **Porcelain Light** design system, featuring a 6-icon floating dock in portrait mode (sliding active pill), a left vertical rail in landscape mode, 3-module Settings (*Connection*, *Workspace*, *Preferences*), and live language switching (**System / English / Spanish**) without recreating `MainActivity`.

---

## Architecture

The app follows a **layered MVVM** architecture designed to isolate Compose recompositions and maintain a steady 60 fps. For the full diagram and performance details, see [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md).

| Layer | Location | Responsibility |
| :--- | :--- | :--- |
| **UI** | `ui/` | Screens, visual components, `DeskDeckTheme`, and `HorizontalPager`. |
| **State** | `viewmodel/` | `DeskViewModel`, coordinators, and `HostTelemetryViewModel`. |
| **Service** | `service/` | `HostMonitorService` (foreground monitor over WebSocket + HTTP fallback). |
| **Data & Bridge** | `data/` | DeskDeck v1.2 client (WS/REST/RFCOMM), DataStore preferences, Keystore vault, and telemetry. |

---

## Transports and Windows Pairing

Automatically negotiates **7 v1.2 capabilities** during `hello` / `hello_ack` across 3 transports:

| Transport | Android Mode | Link & Usage |
| :--- | :--- | :--- |
| **USB (`adb reverse`)** | `USB_ADB` | `127.0.0.1:8765` (`ws://` + `http://`) over USB tunnel. Recommended; no Firewall rules required. |
| **Wi-Fi LAN (Opt-in)** | `WIFI_LAN` | `wss://<IP-LAN>:8765/ws` + `https://.../api/*` with `SHA-256` pinning via ephemeral 60 s QR code. |
| **Bluetooth RFCOMM** | `BLUETOOTH_RFCOMM` | `BluetoothSocket` SPP (`94f39d29-7d6d-437d-973b-fba39e49d4ee`), NDJSON, and first-frame auth. |

> [!NOTE]
> To configure the **Windows Firewall on the Private profile (TCP 8765)** for Wi-Fi LAN mode or troubleshoot networking, see [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md).

---

## Android Security

- **Local network only (`BridgeEndpointValidator`):** blocks public IPs and external domains before opening sockets; `USB_ADB` allows loopback only, `WIFI_LAN` allows local networks only, and `BLUETOOTH_RFCOMM` validates MAC format.
- **Anti-CSWSH and zero secrets in URLs:** never sends an `Origin` header or tokens in query strings (`?token=...`). Authenticates via `Authorization: Bearer <token>` (or initial `{"type":"auth","token":"..."}` frame on Bluetooth).
- **TLS 1.3 + mandatory `SHA-256` Pinning on Wi-Fi:** rejects unencrypted LAN connections or fingerprints that do not match the 60 s QR code (the QR never contains the token).
- **Hardware-backed custody (`SecureTokenVault`):** encrypts the token with **Android Keystore (`AES/GCM/NoPadding`)** without writing plaintext secrets to DataStore or logs.
- **File privacy:** custom icon selection uses the native **Android Photo Picker** without requesting broad storage permissions.

---

## Build and Tests

**Requirements:** JDK 11+ (tested with JDK 21), Android SDK 36 (`minSdk 24`, `targetSdk 36`, `compileSdk 36.1`), and Gradle Wrapper `9.3.1`.

```powershell
# From the repository root (auto-detects ANDROID_HOME and adb)
npm run android:test                   # JVM unit and Robolectric tests (no emulator required)
npm run android:build                  # Build debug APK (requires local debug.keystore or Android Studio)
npm run android:install-local-release  # Build and install R8-optimized localRelease APK
npm run android:reinstall              # Clean reinstall (recommended after signing or applicationId changes)
npm run android:adb-reverse            # Create USB tunnel: adb reverse tcp:8765 tcp:8765

# Directly inside app-android/
.\gradlew.bat :app:testDebugUnitTest   # Windows PowerShell / CMD
./gradlew :app:testDebugUnitTest       # POSIX / macOS / Linux
```

---

## Documentation

| Document | Contents |
| :--- | :--- |
| [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | MVVM topology, recomposition isolation, ANR prevention, and 60 fps Canvas rendering. |
| [`docs/BRIDGE_PROTOCOL.md`](./docs/BRIDGE_PROTOCOL.md) | v1.2 technical contract: REST, WebSocket `/ws`, Bluetooth RFCOMM NDJSON, QR schema, commands, and events. |
| [`DESIGN.md`](./DESIGN.md) | **Ivory Light / OLED Obsidian** visual system, typography, and motion physics. |
| [`AGENTS.md`](./AGENTS.md) | Performance/security invariants and Compose/Ktor testing standards. |
| [`../docs/ANDROID_CONNECTION_GUIDE.md`](../docs/ANDROID_CONNECTION_GUIDE.md) | Windows Private Firewall setup and PC ↔ Android pairing steps. |
| [`../README.md`](../README.md) | General **Luixiang** overview. |
