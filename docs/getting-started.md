# Getting Started

This guide walks through building, launching, and configuring **Luixiang** on Windows 10 or Windows 11.

## Prerequisites

1. **Windows 10 or Windows 11 (x64).**
2. **Rust stable toolchain** installed via `rustup` (`cargo` and `rustc`).
3. **Microsoft C++ Build Tools (MSVC)** with a Windows 10 or Windows 11 SDK.

## Build and Launch

Clone the repository and verify the build offline from the `to_xiang/` workspace directory:

```powershell
git clone https://github.com/LuiccianDev/luixiang.git
cd luixiang
cargo test --offline
cargo build --release --offline
.\target\release\luixiang.exe
```

Release binaries compile with `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`, so `luixiang.exe` starts directly in the desktop notch and system tray without opening a console window.

## First Interactions

1. **Expand the notch:** Hover over the dark notch pill at the top center of your primary display (or click it if `open_click=1` is enabled).
2. **Open Settings:** Right-click the Luixiang icon in the Windows system tray and select **Settings...** to open the `680x560` Settings window.
3. **Open Ask Luixiang:** Press `Ctrl + Alt + Space` anywhere on Windows to expand the AI prompt inside the notch.
4. **Capture text with Smart OCR:** Press `Ctrl + Alt + T` to launch Windows screen snipping (`ms-screenclip:`). The captured region is recognized locally via WinRT `OcrEngine` and copied to your clipboard.

## Optional: Configure Ask Luixiang (Gemini)

1. Copy your Google Gemini API key to the Windows clipboard.
2. Right-click the tray icon -> **Settings...** -> **Ask Luixiang**.
3. Click **Paste key**. Luixiang validates the key format and encrypts it per-user with Windows DPAPI into `%LOCALAPPDATA%\Luixiang\ai.key`.

## Optional: Start with Windows

Right-click the system tray icon and check **Start with Windows** (or toggle it under **General** in Settings). This registers `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Luixiang`.

## Local Data Directory

All local state and preferences are stored under `%LOCALAPPDATA%\Luixiang`:

- `settings.txt`: Integer preferences (`key=value`).
- `water.txt`: Hydration goal and hourly logs.
- `todo.txt`: Persistent to-do items.
- `shelf.txt`: Pinned file paths dropped onto the Shelf.
- `ai.key`: DPAPI-encrypted Google Gemini API key.

See [Configuration Reference](configuration.md) for every setting key and CLI flag.
