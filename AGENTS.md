# AGENTS.md

Repository guidance for AI coding and documentation agents working on **Luixiang** by **Luiccian**.

## Project Overview

Luixiang is a native Windows desktop notch application written in pure Rust (`edition = "2021"`) using only the `windows = "0.58"` crate (Win32, Direct2D, DirectWrite, WinRT, CoreAudio, DPAPI, and Configuration Manager).

## Directory Structure

```text
.
├── .github/
│   ├── ISSUE_TEMPLATE/         # Bug report, feature request, and issue config
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── workflows/              # ci.yml, codeql.yml, release.yml
├── .editorconfig               # Line endings and indentation defaults
├── .gitattributes              # LF normalization for source/docs and binary rules
├── .gitignore                  # Excludes target/, previews/, keys, and local artifacts
├── Cargo.toml                  # Package manifest (name = "luixiang", author = "Luiccian")
├── CHANGELOG.md                # Keep a Changelog release history
├── CODE_OF_CONDUCT.md          # Contributor Covenant 2.1
├── CONTRIBUTING.md             # Contributor workflow and build checks
├── INTEGRATION_PLAN.md         # Phased service connection and security plan
├── LICENSE                     # Apache License 2.0
├── README.md                   # Project entry point (GitHub GFM, docs-craft validated)
├── AGENTS.md                   # Repository agent instructions
├── SECURITY.md                 # Security model and private advisory reporting
├── SUPPORT.md                  # Support channels and diagnostic commands
├── assets/
│   ├── new_ico_xiang.jpg       # Official Xiang Stag artwork source
│   ├── luixiang_logo.png       # Rounded-corner PNG logo for README
│   └── luixiang.ico            # Multi-resolution Xiang Stag icon (16/32/48/256)
├── docs/
│   ├── architecture.md         # Diataxis Explanation: rendering, concurrency, and security boundaries
│   ├── configuration.md        # Diataxis Reference: settings.txt, hotkeys, CLI, and data files
│   ├── getting-started.md      # Diataxis Tutorial: build, launch, and initial setup
│   └── troubleshooting.md      # Diataxis How-to: runtime, hotkey, OCR, and Gemini fixes
└── src/
    ├── main.rs                 # DPI V2, SingleInstanceGuard, --export-previews CLI, message loop
    ├── config/                 # %LOCALAPPDATA%\Luixiang paths and Settings key=int persistence
    ├── modules/                # Domain state (music, focus, water, prayer, todo, shelf, ask, integrations)
    ├── platform/               # OS adapters (smtc, audio, ocr, bluetooth, display, gemini, dpapi, icon, services)
    └── ui/                     # Direct2D notch/settings renderers, hit-testing, tray, preview PNG exporter
```

## Build, Test, and Verification Commands

Run all commands from the repository root (`to_xiang/`):

```powershell
cargo test --offline
cargo build --offline
cargo build --release --offline
.\target\debug\luixiang.exe --export-previews previews
```

GitHub Actions CI (`.github/workflows/ci.yml`) runs `cargo build --locked --all-targets`, `cargo test --locked`, and `cargo build --release --locked` on `windows-latest`; `cargo fmt --check` is not enforced in CI yet.

Validate Markdown documentation against `docs-craft` rules after editing `README.md` or `docs/*.md`:

```powershell
python "C:\Users\DAVID\.gemini\config\plugins\docs-craft\scripts\check_docs.py" --repo-root .
```

## Architectural and Security Invariants

1. **Non-blocking UI thread:** Never run WinRT `.get()`, CoreAudio, OCR, Bluetooth enumeration, or HTTPS requests on the Win32 `wnd_proc` thread. Dispatch them through `ServiceBridge` (`src/platform/services.rs`) on the MTA worker thread (`luixiang-local-services`) and wake the UI with `PostMessageW(hwnd, WM_APP_SERVICE_EVENT, ...)`.
2. **Zero external crates:** Keep `windows = "0.58"` as the sole dependency in `Cargo.toml` so `--offline` builds remain deterministic.
3. **DPAPI secret protection:** Store user API keys exclusively as Windows DPAPI ciphertext (`%LOCALAPPDATA%\Luixiang\ai.key` via `src/platform/dpapi.rs`). Never write secrets into `settings.txt`, logs, or URL query strings.
4. **Strict HTTPS allowlist:** Validate every outbound URL with `validate_https_url` or `validate_calendar_url` (`src/modules/integrations.rs`) before dispatching requests. Gemini sends keys only in the `x-goog-api-key` header.
5. **Premultiplied alpha rendering:** Keep `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE` on `ID2D1DCRenderTarget` layered surfaces; ClearType corrupts alpha channels on `UpdateLayeredWindow`.
6. **Logical-to-physical scaling:** Convert cursor coordinates `(x, y)` to logical coordinates `(x / scale, y / scale)` before `hit_test` so `Notch size` presets (`Auto`, `100%`, `115%`, `130%`, `150%`) stay aligned.

## Documentation Standards (`docs-craft`)

- Zero decorative icons or emojis in headings, lists, or tables.
- Verify every CLI flag, file path, hotkey, and setting key against `Cargo.toml` and `src/` before documenting it.
- Keep `docs/` files aligned to a single Diataxis quadrant (`architecture.md` = Explanation, `configuration.md` = Reference, `getting-started.md` = Tutorial, `troubleshooting.md` = How-to).
- Always leave a blank line after `</summary>` and between HTML block tags (`<div align="center">`) and Markdown lines.
