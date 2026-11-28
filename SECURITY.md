# Security Policy for Luixiang

Luixiang runs as a native Windows desktop process with direct Win32/WinRT integration, local DPAPI credential storage, and optional outbound HTTPS queries to Google Gemini. Strict security boundaries apply to protect local state and API credentials.

---

## Supported Versions

Active security updates and bug fixes are provided for the following version line:

| Component | Version | Support Status |
| --- | --- | --- |
| `luixiang` | `0.1.x` | Supported |
| Target Platform | Windows 10 / 11 (x64) | Supported |

---

## Security Model

1. **Windows DPAPI Credential Isolation (`ai.key`):**
   - Google Gemini API keys are encrypted per-user using Windows DPAPI (`CryptProtectData` with `CRYPTPROTECT_UI_FORBIDDEN`) and stored only as binary ciphertext in `%LOCALAPPDATA%\Luixiang\ai.key` (`src/platform/dpapi.rs`).
   - Plaintext API keys are never written to `settings.txt`, logs, or URL query strings.
   - In-memory key buffers in `src/platform/gemini.rs` are zeroized immediately after each request completes.

2. **Header-Only API Transport and Strict HTTPS Allowlist:**
   - Outbound HTTPS endpoints are validated before dispatch using `validate_https_url` or `validate_calendar_url` (`src/modules/integrations.rs`).
   - Gemini requests target `generativelanguage.googleapis.com` and transmit the key exclusively in the `x-goog-api-key` HTTP header.

3. **Zero Telemetry and Local-Only Storage:**
   - Luixiang collects no analytics or telemetry.
   - Preferences, hydration counts, to-do items, and pinned shelf paths reside locally under `%LOCALAPPDATA%\Luixiang`.
   - Notification banners can mask body content via `notification_preview=0` (default).

4. **Single-Instance Session Boundary:**
   - A per-session named mutex (`Local\Luixiang.SingleInstance`) ensures only one instance owns the tray icon, global hotkeys, and local files at a time.

---

## Reporting a Vulnerability

If you discover a security vulnerability in Luixiang:

1. **Do not file a public GitHub issue.**
2. Submit a report privately through **GitHub Private Vulnerability Reporting** (`Security` -> `Advisories` -> `New draft advisory` at `https://github.com/LuiccianDev/luixiang/security/advisories/new`).
3. Include:
   - A clear description of the vulnerability and affected module.
   - Reproduction steps or proof-of-concept.
   - Potential impact on the Windows user session, DPAPI keys, or local files.
4. Maintainers will acknowledge your report within 48 business hours and coordinate a fix prior to public disclosure.
