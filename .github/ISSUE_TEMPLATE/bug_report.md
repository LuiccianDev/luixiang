---
name: Bug Report
about: Report an issue or unexpected behavior in Luixiang
title: "[BUG] <concise description of the issue>"
labels: ["bug", "triage"]
assignees: ""
---

## Description

A clear and concise description of the unexpected behavior.

## Affected Area

Select the area where the issue occurs:
- [ ] Notch rendering and animation (`src/ui/renderer.rs`, `src/ui/window.rs`)
- [ ] Settings window (`src/ui/settings_window.rs`, `src/ui/settings_state.rs`)
- [ ] Media controls (SMTC) and synced lyrics (`src/platform/smtc.rs`, `src/platform/lyrics.rs`)
- [ ] Audio and system HUDs (volume, Caps Lock, keyboard language, Bluetooth, charging)
- [ ] Focus (Pomodoro), Water, To-do, or Shelf / Clipboard
- [ ] Smart OCR (`Ctrl + Alt + T`, `src/platform/ocr.rs`)
- [ ] Ask Luixiang / Gemini (`Ctrl + Alt + Space`, `src/platform/gemini.rs`)
- [ ] Multi-monitor placement or DPI scaling (`src/platform/display.rs`)
- [ ] System tray or Windows startup registration

## Environment

- **Windows Version / Build:** (run `winver`, e.g. Windows 11 24H2)
- **Display Scale & Resolution:** (e.g. 1920x1080 at 125%)
- **Monitor Count:** (e.g. 1, 2)
- **Luixiang Version / Commit:** (e.g. `v0.1.0` or commit hash)
- **Rust Toolchain (if built from source):** (run `rustc --version`)

## Steps to Reproduce

1. Configure or trigger: `...`
2. Interact with notch / hotkey / setting: `...`
3. Observe result: `...`

## Expected Behavior

A clear description of what you expected to happen.

## Screenshots or Preview Exports

If visual rendering is affected, attach a screenshot or output from:

```powershell
.\target\debug\luixiang.exe --export-previews previews
```

> [!CAUTION]
> Never paste your Google Gemini API key or the contents of `%LOCALAPPDATA%\Luixiang\ai.key` in an issue report.
