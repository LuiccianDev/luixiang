<div align="center">

<img src="assets/luixiang_logo.png" alt="Luixiang Xiang Stag logo" width="160">

<h1>Luixiang</h1>
<p><em>Native Windows desktop notch in pure Rust by Luiccian</em></p>

![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-111318?style=flat-square)
![Language](https://img.shields.io/badge/rust-2021-F59E0B?style=flat-square)
![Stack](https://img.shields.io/badge/UI-Win32%20%C2%B7%20Direct2D%20%C2%B7%20DirectWrite-F472B6?style=flat-square)
[![CI](https://img.shields.io/badge/CI-GitHub_Actions-2ea44f?style=flat-square&logo=githubactions&logoColor=white)](.github/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache%202.0-8B5CF6?style=flat-square)](LICENSE)

</div>

Luixiang is a lightweight, hardware-accelerated Windows desktop notch built directly on Win32, Direct2D, DirectWrite, and WinRT with zero Electron, WebView2, or third-party runtime dependencies. Styled with the **Xiang Stag** palette (`#8B5CF6`, `#EC4899`, `#F59E0B`), it keeps live media controls, focus timers, hydration tracking, configurable widgets, file/clipboard shelf, to-do reminders, system HUDs, multi-monitor placement, and optional Gemini 2.5 Flash queries one hover away.

---

## Quick Start

Requires Rust (`cargo` / `rustc`) and MSVC Windows SDK on Windows 10 or Windows 11.

```powershell
cargo test --offline
cargo build --release --offline
.\target\release\luixiang.exe
```

To export headless PNG previews of every notch and settings state plus `assets/luixiang.ico`:

```powershell
cargo run --offline -- --export-previews previews
```

---

## Core Capabilities

| Capability | Implementation | Backing Engine |
| :--- | :--- | :--- |
| Media & Synced Lyrics | Play/pause, skip, progress seek, split-view lyrics | WinRT SMTC (`src/platform/smtc.rs`) |
| Master Audio Control | Mute toggle and external volume change HUD | CoreAudio `IAudioEndpointVolume` (`src/platform/audio.rs`) |
| Focus & Hydration | 4-session Pomodoro round, Water gauge and hourly bar chart | Local timers and `water.txt` (`src/modules/`) |
| Widgets | 2-slot configurable widget cards | Local clock, battery, focus, water, and to-do stores (`src/ui/renderer.rs`) |
| Shelf & Clipboard | Drag-and-drop file tray plus recent clipboard snippet copy | `WM_DROPFILES` and `WM_CLIPBOARDUPDATE` (`src/platform/clipboard.rs`) |
| Smart OCR | Screen snip capture directly to clipboard text | `ms-screenclip:` and WinRT `OcrEngine` (`src/platform/ocr.rs`) |
| Ask Luixiang (AI) | Interactive prompt inside the notch (`Ctrl + Alt + Space`) | Official Gemini 2.5 Flash HTTPS + DPAPI (`src/platform/gemini.rs`) |
| Multi-Monitor & Popups | Interactive monitor diagram, tray display switcher, Bluetooth battery, charger, Caps Lock, language | `EnumDisplayMonitors`, `CM_Get_DevNode_PropertyW`, `SHQueryUserNotificationState` |

---

## Configuration and Hotkeys

| Trigger / Storage | Scope | Behavior |
| :--- | :--- | :--- |
| `Ctrl + Alt + Space` | Global hotkey | Opens **Ask Luixiang** inside the notch and focuses text input |
| `Ctrl + Alt + T` | Global hotkey | Launches Windows screen snipping (`ms-screenclip:`) and runs local WinRT OCR |
| Tray **Settings...** / Dock gear | UI surface | Opens **Luixiang Settings** (`680x560`) across 14 configuration sections |
| `%LOCALAPPDATA%\Luixiang` | Local storage | Stores `settings.txt`, `water.txt`, `todo.txt`, `shelf.txt`, and DPAPI `ai.key` |

<details>
<summary>Project Layout</summary>

```text
luixiang/
├── .github/
│   ├── ISSUE_TEMPLATE/
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/
│       ├── ci.yml
│       ├── codeql.yml
│       └── release.yml
├── Cargo.toml
├── AGENTS.md
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── INTEGRATION_PLAN.md
├── LICENSE
├── README.md
├── SECURITY.md
├── SUPPORT.md
├── assets/
│   ├── luixiang.ico
│   ├── luixiang_logo.png
│   └── new_ico_xiang.jpg
├── docs/
│   ├── architecture.md
│   ├── configuration.md
│   ├── getting-started.md
│   └── troubleshooting.md
└── src/
    ├── main.rs
    ├── config/
    ├── modules/
    ├── platform/
    └── ui/
```

</details>

---

## Documentation & Governance

| Resource | Purpose |
| :--- | :--- |
| [Getting Started](docs/getting-started.md) | Step-by-step build, launch, hotkeys, and optional Gemini setup |
| [Configuration Reference](docs/configuration.md) | All `settings.txt` keys, hotkeys, CLI flags, and `%LOCALAPPDATA%\Luixiang` files |
| [Architecture Overview](docs/architecture.md) | Direct2D layered rendering pipeline, MTA `ServiceBridge` concurrency, and DPAPI boundaries |
| [Troubleshooting Guide](docs/troubleshooting.md) | Single-instance locks, hotkey conflicts, fullscreen hiding, OCR, and config resets |
| [Service Integration Plan](INTEGRATION_PLAN.md) | Phased roadmap and security invariants for online providers |
| [Agent Guidelines](AGENTS.md) | Repository conventions, build checks, and `docs-craft` validation commands |

Licensed under the [Apache License 2.0](LICENSE). See [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md), and [SUPPORT.md](SUPPORT.md).
