# Service Connection Implementation Plan

This document defines the phased, security-hardened architecture for connecting real local Windows APIs and external HTTPS services to `to_xiang` (Luixiang) without blocking the Win32 UI thread or exposing user credentials.

## Current Baseline

`to_xiang` already enforces the following offline boundaries in source code:

- `src/modules/integrations.rs`: defines `ServiceId`, `ServiceTransport`, `ServiceStatus`, `ServiceRegistry`, and pure boundary validators (`extract_host`, `validate_https_url`, `validate_calendar_url`, `validate_api_key_format`) plus provider traits (`LyricsProvider`, `RatesProvider`, `AiProvider`, `CalendarProvider`, `OcrProvider`, `PrayerProvider`).
- `src/platform/dpapi.rs`: wraps `CryptProtectData` and `CryptUnprotectData` (`CRYPTPROTECT_UI_FORBIDDEN`) for per-user Windows credential storage in `%LOCALAPPDATA%\Luixiang\ai.key`.
- `src/ui/window.rs`: owns the single-threaded Win32 message loop and layered Direct2D renderer. All external I/O must stay off this thread.

## Threading and Message-Passing Architecture

Every live provider runs on a dedicated background worker thread communicating with `NotchWindow` through bounded channels and Win32 wakeups:

1. UI thread pushes typed `ServiceCommand` requests into a `std::sync::mpsc::SyncSender` (bounded capacity, e.g., 32).
2. Worker thread executes blocking WinRT async calls or HTTPS requests with explicit timeouts and cancellation tokens.
3. Worker thread pushes `ServiceEvent` results into an inbox queue and notifies the window via `PostMessageW(hwnd, WM_APP_SERVICE_EVENT, ...)`.
4. `wnd_proc` drains `ServiceEvent` non-blockingly, mutates `AppModules` or `NotchState`, and triggers `ensure_anim_timer`.

## Phased Rollout

| Phase | Scope | Transport | Network Required | Primary Cargo Features |
| --- | --- | --- | --- | --- |
| Phase 1 | Media SMTC, System HUDs, Bluetooth Battery, Smart OCR | WinRT Local / Win32 | No | `Media_Control`, `Media_Ocr`, `Graphics_Imaging`, `Storage_Streams`, `Win32_Media_Audio`, `Win32_Devices_DeviceAndDriverInstallation` |
| Phase 2 | Synced Lyrics (LRCLIB), Currency Rates | WinRT HTTPS (Allowlisted) | Yes (read-only) | `Web_Http`, `Foundation` |
| Phase 3 | Calendar (.ics), Ask Luixiang (Gemini) | WinRT HTTPS + DPAPI | Yes (user-configured) | `Web_Http`, `Win32_Security_Cryptography` |
| Phase 4 | Store Notifications Listener | WinRT Local | No | `UI_Notifications_Management` |

### Phase 1: Local Windows Services (Zero Network)

1. **Media Control (`ServiceId::MediaSmtc`)**:
   - Module: `src/platform/smtc.rs`.
   - API: `GlobalSystemMediaTransportControlsSessionManager::RequestAsync()` on an MTA worker thread.
   - Events: subscribe to `CurrentSessionChanged`, `MediaPropertiesChanged`, `PlaybackInfoChanged`, and `TimelinePropertiesChanged`.
   - Commands: route `UiAction::MusicPlayPause`, `MusicPrev`, `MusicNext`, and `MusicSeekLyric` to `TryTogglePlayPauseAsync`, `TrySkipPreviousAsync`, `TrySkipNextAsync`, and `TryChangePlaybackPositionAsync`.
   - Verification: play a track in Spotify or browser, confirm title/artist/timeline update live in the notch, and confirm Play/Pause/Seek operate without freezing hover animations.

2. **System HUDs and Hardware Popups**:
   - **Volume**: CoreAudio `IAudioEndpointVolumeCallback` triggers a clean volume HUD overlay when `settings.hud_volume` is enabled.
   - **Caps Lock and Keyboard Layout**: low-level poll or `WM_INPUTLANGCHANGE` + `GetKeyState(VK_CAPITAL)` when `settings.hud_caps` or `settings.hud_language` is enabled.
   - **Bluetooth Headphones Popup**: poll `SetupDiGetClassDevsW` / `CM_Get_DevNode_PropertyW` (`DEVPKEY_Bluetooth_Battery` `{104EA319-6EE2-4701-BD47-8DDBF425BBE5}, 2`) on the 2.5s hardware timer and invoke `NotchState::show_headphones_popup(name, pct)` on connect when `settings.popup_bluetooth` is enabled.
   - **Wi-Fi Status Popup**: `WlanRegisterNotification` or `NetworkListManager` disconnect/reconnect event when `settings.popup_wifi` is enabled.

3. **Smart OCR (`ServiceId::SmartOcr`)**:
   - Module: `src/platform/ocr.rs`.
   - Flow: hotkey `HOTKEY_OCR` launches `ms-screenclip:` via `ShellExecuteW`, waits for the next `WM_CLIPBOARDUPDATE` containing `CF_DIB` / PNG bitmap, decodes via `BitmapDecoder`, runs `OcrEngine::TryCreateFromUserProfileLanguages()`, writes recognized UTF-8 text back via `write_clipboard_text`, and displays a confirmation `NotchPopup::Notification`.

### Phase 2: Read-Only Allowlisted HTTPS Services

Use `Windows::Web::Http::HttpClient` on the worker thread (inherits system TLS trust store and Windows proxy settings without adding OpenSSL or heavy Rust HTTP stacks).

1. **Synced Lyrics (`ServiceId::LyricsLrclib`)**:
   - Endpoint: `https://lrclib.net/api/get?artist_name=...&track_name=...&duration=...` (fallback `/api/search`).
   - Boundary checks: validate URL via `validate_https_url(url, &["lrclib.net"])`, enforce 6-second timeout, cap response body at 256 KB.
   - Parser: parse `[mm:ss.xx]` LRC lines into `Vec<LyricLine>` sorted by `timestamp_ms`, cache per `(artist, title)` in memory, and fall back gracefully to `"No synced lyrics available"` on 404 or timeout.

2. **Currency Rates (`ServiceId::RatesExchange`)**:
   - Primary endpoint: `https://open.er-api.com/v6/latest/USD`.
   - Fallback endpoint: `https://api.frankfurter.app/latest?from=USD`.
   - Boundary checks: validate via `validate_https_url(url, &["open.er-api.com", "api.frankfurter.app"])`, cache rates for 6 hours in `%LOCALAPPDATA%\Luixiang\rates_cache.txt`, cap response body at 128 KB.

### Phase 3: User-Configured and Authenticated Services

1. **Calendar Subscriptions (`ServiceId::CalendarIcs`)**:
   - Source: URL saved by the user in `%LOCALAPPDATA%\Luixiang\calendar.txt` (edited from Settings).
   - Boundary checks: normalize `webcal://` to `https://` via `validate_calendar_url`, reject private/loopback IP literals (`127.0.0.0/8`, `10.0.0.0/8`, `169.254.0.0/16`, `::1`, `localhost`) to block SSRF, cap response at 1 MB, refresh every 30 minutes.
   - Parser: extract read-only `VEVENT` (`SUMMARY`, `DTSTART`, `DTEND`) for the current week and feed the `THIS WEEK` widget card.

2. **Ask Luixiang AI (`ServiceId::AiGemini`)**:
   - Secret storage: Settings UI accepts key input, validates via `validate_api_key_format`, encrypts bytes with `platform::dpapi::protect_secret`, and writes only the DPAPI blob to `%LOCALAPPDATA%\Luixiang\ai.key`.
   - Request boundary: validate endpoint against `&["generativelanguage.googleapis.com"]`, send key in the `x-goog-api-key` HTTP header (never in the URL query string so it cannot leak into proxy or crash logs), enforce 15-second timeout, zeroize plaintext key buffer immediately after header construction.

### Phase 4: Windows Notifications Popup

1. **User Notification Listener**:
   - API: `Windows::UI::Notifications::Management::UserNotificationListener`.
   - Requirement: requires package identity (MSIX / sparse package manifest) to receive cross-app toast notifications; when unpackaged, stay gracefully offline and show status in Settings -> Notifications.

## Security Invariants Checklist

Before enabling any online phase, verify every invariant with automated tests:

1. **Strict HTTPS and Allowlist Enforcement**: every outbound URL passes `validate_https_url` or `validate_calendar_url` immediately prior to `HttpClient::GetAsync` / `PostAsync`.
2. **No Plaintext Secrets**: `settings.txt` contains only integer configuration keys; `ai.key` stores only DPAPI-encrypted ciphertext; error messages and logs never print headers or API keys.
3. **Bounded Memory and Timeouts**: every network request enforces a hard timeout (6-15s) and response size ceiling (128 KB - 1 MB).
4. **Non-Blocking UI Guarantee**: zero synchronous network calls or WinRT `.get()` waits on the Win32 `wnd_proc` thread.
5. **Graceful Offline Degradation**: DNS failure, HTTP 4xx/5xx, or missing credentials transition `ServiceStatus` cleanly without crashing or blocking local notch pages.
