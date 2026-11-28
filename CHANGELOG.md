# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- **Repository Governance and CI/CD Workflows:**
  - Added GitHub Actions workflows for Rust build/test validation (`.github/workflows/ci.yml`), CodeQL security scanning (`.github/workflows/codeql.yml`), and tagged Windows x64 releases with SHA-256 checksums (`.github/workflows/release.yml`).
  - Added GitHub issue templates (`bug_report.md`, `feature_request.md`, `config.yml`) and pull request template (`PULL_REQUEST_TEMPLATE.md`).
  - Added community documentation (`LICENSE` Apache-2.0, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`, `SUPPORT.md`, `CHANGELOG.md`) and repository hygiene configs (`.gitattributes`, `.editorconfig`).
- **Expanded Documentation Suite:**
  - Added [Getting Started](docs/getting-started.md) and [Troubleshooting Guide](docs/troubleshooting.md) following Diataxis structure.
  - Documented `--write-ico [path]` in [Configuration Reference](docs/configuration.md) and added rounded-corner logo asset `assets/luixiang_logo.png` to `README.md`.

---

## [0.1.0] - 2026-11-28

### Added
- **Native Windows Desktop Notch (`luixiang`):**
  - Built in pure Rust (`edition = "2021"`) using `windows = "0.58"` with `WS_EX_LAYERED`, `ID2D1DCRenderTarget` grayscale antialiasing, critically damped spring animations, and `Classic` / `Floating` / `Glass` visual modes.
  - Added `SingleInstanceGuard` (`Local\Luixiang.SingleInstance`), Per-Monitor DPI Awareness V2, multi-monitor placement, and system tray controls.
- **Notch Modules and Windows Platform Adapters:**
  - **Media and Synced Lyrics:** WinRT SMTC playback controls, artwork glow, timeline seek, and split-view lyrics (`src/platform/smtc.rs`, `src/platform/lyrics.rs`).
  - **Focus and Hydration:** 4-session Pomodoro timer (`focus`, `short_break`, `long_break`) and Water tracker with hourly bar chart (`water.txt`).
  - **Widgets, To-Do, and Shelf:** 2-slot configurable widget cards, persistent task list (`todo.txt`), drag-and-drop file shelf (`shelf.txt`), and clipboard history (`WM_CLIPBOARDUPDATE`).
  - **Smart OCR (`Ctrl + Alt + T`):** Screen snipping via `ms-screenclip:` and local WinRT `OcrEngine` text extraction to clipboard (`src/platform/ocr.rs`).
  - **Ask Luixiang (`Ctrl + Alt + Space`):** Interactive Gemini 2.5 Flash prompt inside the notch with DPAPI-encrypted `ai.key` and `x-goog-api-key` header transport (`src/platform/gemini.rs`, `src/platform/dpapi.rs`).
  - **System HUDs and Popups:** Master volume (`IAudioEndpointVolume`), Caps Lock, keyboard input language, charger power state, and Bluetooth headset battery popups.
- **Settings Window, CLI Tools, and Migration:**
  - Added `680x560` Direct2D Settings window with 14 sections (`settings.txt` persistence and English/Spanish localization).
  - Added headless CLI modes `--export-previews [dir]` (28 PNG previews + icon) and `--write-ico [path]`, plus one-time migration from `%LOCALAPPDATA%\NusaApp` to `%LOCALAPPDATA%\Luixiang`.
