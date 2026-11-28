# Contributing to Luixiang

Thank you for your interest in contributing to **Luixiang** by **Luiccian**! Luixiang is a native Windows desktop notch application written in pure Rust (`edition = "2021"`) using only the `windows = "0.58"` crate.

By participating in this project, you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md).

---

## Environment Prerequisites

1. **Windows 10 or Windows 11 (x64).**
2. **Rust stable toolchain** installed via `rustup` (`rustc` and `cargo`).
3. **Microsoft C++ Build Tools / MSVC** (Windows 10/11 SDK for Win32, Direct2D, DirectWrite, and WinRT).
4. Optional: Python 3 for running `docs-craft` documentation checks (`check_docs.py`).

---

## Repository Architecture

- `src/config/`: `%LOCALAPPDATA%\Luixiang` directory resolution, one-time legacy `NusaApp` migration, and `settings.txt` persistence.
- `src/modules/`: Pure domain state (`music`, `focus`, `water`, `prayer`, `todo`, `shelf`, `ask`, `integrations`).
- `src/platform/`: Windows OS adapters (`smtc`, `audio`, `ocr`, `bluetooth`, `display`, `gemini`, `dpapi`, `icon`, `services`).
- `src/ui/`: Direct2D notch and settings renderers, logical hit-testing, tray menu, Win32 window loop, and headless PNG preview exporter.
- `docs/`: Diataxis documentation (`getting-started.md`, `configuration.md`, `architecture.md`, `troubleshooting.md`).
- `assets/`: Official Xiang Stag artwork (`new_ico_xiang.jpg`, `luixiang_logo.png`) and multi-resolution icon (`luixiang.ico`).
- `.github/`: Issue templates, pull request template, and GitHub Actions workflows (`ci.yml`, `codeql.yml`, `release.yml`).

---

## Git Workflow and Branches

1. **Branch Naming:**
   Use semantic prefixes:
   - `feature/<feature-name>`: New notch pages, widgets, or platform adapters.
   - `fix/<bug-description>`: Bug fixes or rendering/concurrency stability fixes.
   - `docs/<doc-improvement>`: Documentation guides, references, or README updates.
   - `refactor/<area>`: Internal refactoring preserving observable behavior.

2. **Commit Convention (Conventional Commits):**
   Write clear, present-tense commit messages in English:
   - `feat(music): add split-view lyric seek indicator`
   - `fix(renderer): preserve premultiplied alpha on glass backdrop`
   - `docs(config): document --write-ico CLI option`
   - `refactor(services): isolate Bluetooth battery query errors`

---

## Local Build and Verification

Run all verification commands from the repository root (`to_xiang/`):

```powershell
# Run unit tests
cargo test --offline

# Build debug and release binaries
cargo build --offline
cargo build --release --offline

# Smoke-test headless Direct2D PNG previews and icon generation
.\target\debug\luixiang.exe --export-previews previews
```

If you edit `README.md` or any file under `docs/`, validate Markdown formatting against `docs-craft` rules:

```powershell
python "C:\Users\DAVID\.gemini\config\plugins\docs-craft\scripts\check_docs.py" --repo-root .
```

---

## Coding and Architectural Standards

All changes must preserve the core architectural and security invariants documented in [AGENTS.md](AGENTS.md) and [Architecture Overview](docs/architecture.md):

1. **Non-blocking UI thread:** Never run WinRT `.get()`, CoreAudio, OCR, Bluetooth enumeration, or HTTPS requests on the Win32 `wnd_proc` thread. Dispatch them through `ServiceBridge` (`src/platform/services.rs`) and wake the UI via `PostMessageW(hwnd, WM_APP_SERVICE_EVENT, ...)`.
2. **Zero external crates:** Keep `windows = "0.58"` as the sole dependency in `Cargo.toml` so `--offline` builds remain deterministic.
3. **DPAPI secret protection:** Store user API keys exclusively as Windows DPAPI ciphertext (`%LOCALAPPDATA%\Luixiang\ai.key`). Never write secrets into `settings.txt`, logs, or URL query strings.
4. **Strict HTTPS allowlist:** Validate every outbound URL with `validate_https_url` or `validate_calendar_url` (`src/modules/integrations.rs`) before dispatching requests. Gemini sends keys only in the `x-goog-api-key` header.
5. **Premultiplied alpha rendering:** Keep `D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE` on `ID2D1DCRenderTarget` layered surfaces; ClearType corrupts alpha channels on `UpdateLayeredWindow`.
6. **Logical-to-physical scaling:** Convert cursor coordinates `(x, y)` to logical coordinates `(x / scale, y / scale)` before `hit_test` so `Notch size` presets stay aligned.

---

## Submitting Pull Requests

1. Push your branch to GitHub and open a Pull Request targeting `main`.
2. Complete the checklist in [PULL_REQUEST_TEMPLATE.md](.github/PULL_REQUEST_TEMPLATE.md).
3. Ensure GitHub Actions checks (CI Build and CodeQL) pass before requesting review.
