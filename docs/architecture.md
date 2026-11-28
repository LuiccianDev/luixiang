# Architecture Overview

This document explains how **Luixiang** (by **Luiccian**) structures rendering, OS integration, concurrency, and credential isolation on Windows using only the `windows` crate (`0.58`).

## Design Goals

1. **Zero framework overhead:** Render directly onto `WS_EX_LAYERED` windows with `ID2D1DCRenderTarget`, premultiplied BGRA DIB sections, and `UpdateLayeredWindow` so concave top-attached ears, floating pills, and translucent `Glass` backdrops remain crisp at any scale.
2. **Non-blocking UI loop:** Keep all WinRT `.get()` waits, CoreAudio COM calls, OCR decoding, Configuration Manager queries, and Gemini HTTPS requests off the Win32 message thread.
3. **Deterministic offline verification:** Separate pure domain state (`src/modules/`, `src/ui/state.rs`, `src/ui/layout.rs`, `src/ui/settings_state.rs`) from Win32/WinRT side effects so unit tests and headless PNG preview exports run without live network access.

## System Topology

```mermaid
flowchart LR
    UI["Win32 UI Thread (wnd_proc + Direct2D)"] -->|"SyncSender ServiceCommand (cap 32)"| MTA["MTA Worker Thread (luixiang-local-services)"]
    MTA -->|"Arc Mutex VecDeque (cap 64) + PostMessageW"| UI
    MTA --> SMTC["WinRT SMTC"]
    MTA --> Audio["CoreAudio Endpoint"]
    MTA --> OCR["WinRT OcrEngine"]
    MTA --> BT["BTHENUM DevNode Battery"]
    MTA --> Gemini["WinRT HttpClient -> Gemini 2.5 Flash"]
    DPAPI["Windows DPAPI (ai.key)"] --> Gemini
```

## Rendering and Animation Pipeline

- **Single scale transform:** `NotchRenderer::render_into_hdc` renders in logical coordinates (`200x36` collapsed, `144x30` minimal, `492x204` expanded, `620x190` lyrics split, `520x212` Ask Luixiang) scaled to physical window dimensions via `scale_translate(scale, dx, dy)`.
- **Critically damped springs:** `NotchAnimation` interpolates `(current_w, current_h)` and `current_scale` using true elapsed frame `dt` (`Instant`) rather than fixed timer increments.
- **Masked layer transitions:** `with_masked_layer` pushes an `ID2D1Layer` clipped to the active `notch_geom` silhouette for smooth content unfold, popup fade-in, and optional `Motion blur` page trails.
- **Multi-monitor alignment:** `enumerate_monitors` sorts primary first and resolves `(mon.left + (mon.width() - w) / 2, mon.top + y_offset)` where `y_offset` is `8 px` in `Floating` mode and `0 px` in `Classic` mode.

## Security Boundaries

> [!IMPORTANT]
> Plaintext API keys are never written to `settings.txt`, logs, or URL query strings.

- **DPAPI storage:** `save_gemini_api_key` validates key format with `validate_api_key_format`, encrypts bytes with `CryptProtectData` (`CRYPTPROTECT_UI_FORBIDDEN`), and stores only ciphertext in `%LOCALAPPDATA%\Luixiang\ai.key`.
- **Header-only transport:** `ask_gemini` validates `GEMINI_ENDPOINT` against `generativelanguage.googleapis.com` via `validate_https_url`, attaches the decrypted key in the `x-goog-api-key` header, and zeroizes the in-memory key buffer immediately after the request completes.
- **Optional HTTPS integrations:** `Lyrics (LRCLIB)` is active when `lyrics=1` (default) behind `ALLOWED_LRCLIB_HOSTS` (`lrclib.net`), while `Calendar (.ics)` remains `Offline` behind `ServiceRegistry` boundary validators until explicitly wired.

## Related Documents

- [Getting Started](getting-started.md) covers building, launching, and first-time setup.
- [Configuration Reference](configuration.md) documents CLI arguments, hotkeys, and `settings.txt` keys.
- [Troubleshooting Guide](troubleshooting.md) covers single-instance locks, hotkeys, OCR, and Gemini issues.
