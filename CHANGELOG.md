# Changelog

All notable changes to **Luixiang** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) and this project adheres to [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

---

## [0.1.0] - 2026-12-23

### Added

- **Luixiang Notch (Windows 10/11):** native Tauri v2 + Rust Win32 overlay (`WS_EX_NOACTIVATE` + 60 Hz hit-regions) with floating Notch/Island shell, React 19, Vite 8, Tailwind CSS v4, and WebGL2 Living Glow with idle hibernation.
- **Audio, Dictation, and Native AI:** WASAPI/GSMTC integration, SMART dictation (STT), and `Ask AI` executed exclusively in Rust (`ai_service.rs`) reading secrets encrypted in DPAPI with fail-closed **Windows Hello** verification.
- **Local MCP Server:** `luixiang-mcp.exe` binary over `stdio` and private Named Pipe with a `USER_SID` DACL, 13 granular permissions disabled by default, approval cards (`120 s` cancelled on `WTS_SESSION_LOCK`), and 0-byte payload auditing.
- **DeskDeck Bridge v1.2:** opt-in synchronization over USB (`adb reverse`), Wi-Fi LAN (`wss://` TLS 1.3 + `SHA-256` pinning + ephemeral 60 s QR), and Bluetooth Classic RFCOMM with first-frame NDJSON authentication.
- **Android Client (`app-android/`):** Kotlin 2.4 + Jetpack Compose Material 3 app with 9 pages synced 1:1, AGSL ambient shader adapted to light and dark modes, editorial splash screen, and token storage in Android Keystore (`AES-256-GCM`).
- **Unified Visual Identity:** Windows icons (`rust-windows/icons/`), web UI (`public/assets/luixiang-icon.png`, `favicon.ico`), and editorial cover (`docs/assets/luixiang-logo-editorial.png`) synchronized with the new Android profile design.
- **Governance and Licensing:** `LICENSE` (MIT), `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, and version, platform, stack, and license badges in `README.md`.
- Standalone `Notch y Shelf` page (`DeskPageId.NOTCH_CONTROLS`) separated from `Agentes` (`DeskPageId.AGENTS_NOTCH`) on Android with automatic migration in `DeskPreferencesRepository`.
- `@Preview` previews in `LuixiangPreviews.kt` covering all 9 active pages (portrait and landscape, dark and light).
- Automated multi-stack test suites: Vitest + React Testing Library (`happy-dom`) with V8 coverage on the frontend, JVM/Robolectric unit tests + Kover on Android, and Rust integration tests (`host_workflows.rs`, `mcp_pipe_security.rs`).
- CI contract parity validation (`npm run verify:contracts` via `scripts/check-ipc-contracts.mjs` and `scripts/check-bridge-contracts.mjs`).
- Per-device paired HMAC-SHA256 tokens (`pairedDevices[].tokenHash`) and immediate session termination upon revocation (`ActiveSessionRegistry`).

### Changed

- Android package identifier (`applicationId`) updated to `com.luixiang.deskdeck` in `app-android/app/build.gradle.kts` and `scripts/run-android.mjs` (without the `google-services` plugin).
- Unified metadata across `package.json` (`luixiang`), `rust-windows/Cargo.toml`, and the *About* tab (`Luixiang Studio`).
- `README.md` reorganized with a unified structure without subproject sections or redundant references.
- Android Dark OLED background updated to a luminous rose-pearl gradient (`#FDF0F3` → `#000000`) with dark ink in the top header and clock/date.
- Android visual cleanup: `LUIXIANG` header and transparent `Tune` icon in `Home`, removal of duplicate volume sliders in `Home` (portrait and landscape) and `Music`, removal of `← Overview`, `SPOTIFY` badge in `Music`, redundant banner in `Control Deck`, and the `34%` quota ring (`QuotaRingCard`).
- Performance optimizations: Latin font subsets, `LazyMotion`, `React.lazy` views, WebGL2 hibernation, lightweight `media:position` ticker, compact startup/fullscreen suspension on Windows, and shader throttling/IO backoff on Android.
- Documentation alignment across IPC, MCP, Bridge v1.2, architecture, and release guides.

### Fixed

- Single-line `STOPPED` badge and icon-only `Tune` settings button in `Live Charts`.
- `"pause"` alias added in `MaterialIconCatalog.kt` to display the pause icon in `Media Playback` inside `Control Deck`.
- CodeQL process execution alerts fixed by using `shell: false` in `scripts/run-tauri.mjs` and `scripts/run-android.mjs`.
- Removal of nested `backdrop-blur` in the Notch and strict exit code validation in runners and signing scripts.
- Explicit `O:<USER_SID>` owner in the MCP Named Pipe SDDL for elevated Windows hosts.
- Race condition stabilization in `DeskMacrosAndNotesCoordinatorTest`.

### Security

- Comprehensive hardening of 25 audit findings across the Rust host, MCP server, DeskDeck Bridge v1.2, Android client, installers, and CI/CD (`docs/SECURITY_AND_VAULT.md`):
  - **Rust / Persistence / IPC:** strict allowlists for `pairedDevices` and `shell` values, `sanitized_for_ipc()` in `notch_get_settings`, rejection of `androidBridge`/`mcpServer` in `notch_patch_settings`, `HelloUnlockLease` and `WTS_SESSION_LOCK` enforcement in clipboard/MCP, and suppression of plaintext previews in `clipboard:entry_added` while locked.
  - **Local MCP:** anonymous QoS and identity/Authenticode verification on the Named Pipe, bounded concurrency (`Semaphore(16)`), per-session cancellation, permission re-verification after the 120 s gate, `clear_always_allowed()` when disabling permissions, expanded *script runner* list, and schema validation in `notch_notify`.
  - **Bridge v1.2 (LAN / RFCOMM):** atomic single-use QR session consumption (16-device cap), `is_allowed_lan_peer_ip` validation, `DefaultBodyLimit(64 KiB)` on `/api/shelf/push`, WebSocket limits `512 KiB` / `128 KiB`, RFCOMM NDJSON limit `512 KiB` (with `5 s` auth timeout), mandatory Winsock encryption (`SO_BTH_AUTHENTICATE`/`SO_BTH_ENCRYPT`), `AuthRateLimiter`, `notch_controls` + `WTS_SESSION_LOCK` checks in `system_power`/`process_kill`, `PhoneStatus` identity derived from the authenticated peer, and 1 s mDNS suppression.
  - **Android:** `ACTION_SEND` preloaded into `ShelfQuickSendCard` without automatic sending, `allowRestWhenPreview = false`, HTTP/REST blocked in `BLUETOOTH_RFCOMM`, token masked with `PasswordVisualTransformation` and `FLAG_SECURE`, `ArtworkModelResolver` restricted to `data:image/...;base64` (`≤ 256 KiB`), `BridgeOkHttpFactory` without redirects or external DNS, and `10.0.2.2` limited to `debug` builds.
  - **Installers and CI/CD:** removal of `netsh add rule` in NSIS `currentUser`, `Directory="SystemFolder"` in WiX, safe single quotes in PowerShell previews, `refs/tags/` + immutable `commit_sha` + `environment: release` without `--clobber` in `release.yml` (fail-closed without signing secrets unless `allow_unsigned_prerelease: true`), `REQUIRE_WINDOWS_SIGNING=1` in `scripts/sign-windows.mjs`, and `refs/heads/master` guard in `bump-release.yml`.
