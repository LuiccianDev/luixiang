# ARCHITECTURE.md — Technical Architecture of Luixiang Desktop Notch Studio

Architectural overview of **Luixiang** (**v0.1.0**): how the React/TypeScript web layer (`src/` + Vite 8 in `vite.config.ts`), the native Tauri v2 + Win32 Rust host ([`../rust-windows/`](../rust-windows/README.md)), the local MCP server (`luixiang-mcp.exe`), and the companion Android client ([`../app-android/`](../app-android/README.md)) interact.

---

## 1. High-Level Ecosystem Diagram

```text
┌────────────────────────────────────────────────────────────────────────────┐
│                       LUIXIANG DESKTOP NOTCH STUDIO                        │
│                                                                            │
│  ┌────────────────────────────────────┐   ┌─────────────────────────────┐  │
│  │ WEB / WEBVIEW LAYER (React 19+TW4) │   │ DEV SERVER (vite.config.ts) │  │
│  │  • src/config/  (types & catalogs) │◄─►│  • Pure Vite 8 HMR          │  │
│  │  • src/engine/  (engines + IPC)    │   │  • http://127.0.0.1:3000    │  │
│  │  • src/components/ (UI + WebGL)    │   │  • beforeDevCommand Tauri   │  │
│  └────────────────┬───────────────────┘   └─────────────────────────────┘  │
│                   │ IPC Tauri v2 (nativeIpc.ts ↔ ipc.rs, zero secrets)     │
│  ┌────────────────▼─────────────────────────────────────────────────────┐  │
│  │ NATIVE WINDOWS RUNTIME (rust-windows · Tauri v2 + Win32 + DPAPI)     │  │
│  │  • main.rs / desktop_window.rs (WS_EX_NOACTIVATE + click-through)    │  │
│  │  • storage.rs (atomic config.json + SQLite WAL luixiang.db)          │  │
│  │  • vault.rs (Windows Credential Manager + DPAPI + Windows Hello)     │  │
│  │  • hardware_audio.rs / media_service.rs / lyrics_client.rs           │  │
│  │  • ai_service.rs (Gemini SMART Dictation and Ask AI from Rust)       │  │
│  │  • command_bus.rs (Notch Gate 120 s + WTS_SESSION_LOCK + Audit 0B)   │  │
│  └───────────────┬───────────────────────────────────┬──────────────────┘  │
└──────────────────┼───────────────────────────────────┼─────────────────────┘
                   │                                   │
   Opt-in: USB 127.0.0.1:8765             Opt-in: stdio + Named Pipe DACL
   Wi-Fi LAN TLS 1.3 | BT RFCOMM SPP      \\.\pipe\luixiang-mcp-<USER_SID>
                   │                                   │
┌──────────────────▼──────────────────┐ ┌──────────────▼─────────────────────┐
│   DESKDECK ANDROID (app-android/)   │ │       LOCAL MCP CLIENTS            │
│  Kotlin 2.4 + Compose + Ktor 3.1    │ │  Claude Desktop · Claude Code      │
│  Protocol v1.2 (9 1:1 pages)        │ │  Cursor · Codex · Antigravity      │
└─────────────────────────────────────┘ └────────────────────────────────────┘
```

---

## 2. Three Web Layers + Native Runtime Separation

### Layer 1 — Contracts and Catalogs (`src/config/`)
- **`types.ts`:** Global domain types (shell, carousel views, tracks, notifications, plugins, dictation config, audio, eyes, and shortcuts).
- **`data.ts`:** Initial data, module catalogs, aurora presets, and safe default settings (opt-in services disabled by default, Settings window closed on startup).

### Layer 2 — Pure Engines, i18n, IPC Adapter, and Tests (`src/engine/`, `src/i18n/`, `src/app/`)
All math, pure state logic, localization, IPC communication, and security validation live outside React and are verified with **Vitest + React Testing Library (`happy-dom`)** via `npm run test` and `npm run test:coverage`:

| Domain | Modules in `src/engine/`, `src/i18n/`, and `src/app/` | Primary Responsibility |
| :--- | :--- | :--- |
| **EN/ES Internationalization** | `src/i18n/` (`en.ts`, `es.ts`, `index.ts`, `I18nContext.tsx`, `types.ts`) | Typed dictionaries with 1:1 key and `{var}` placeholder parity, first-launch locale autodetection, IPC error localization (`err.ipc.*`), and live sync via `settingsBridge.ts`. |
| **Native IPC Adapter** | `nativeIpc.ts`, `settingsBridge.ts` | Typed bridge to `window.__TAURI__`, clean browser degradation, optimistic Settings snapshot/actions (`language`, sliders), and differential hit-rect calculation for click-through. |
| **WYSIWYG Camera** | `cameraFrame.ts`, `devices.ts` | Exact centered cropping (`1:1`, `4:3`, `16:9`), symmetric driver black-bar detection (`detectSymmetricBlackBars`), and fail-closed Windows Hello verification. |
| **Connections, Android Bridge, QR, and MCP** | `connections.ts`, `qrCode.ts`, `connections.test.ts` | DeskDeck v1.1/v1.2 contracts, ephemeral 60 s ISO/IEC 18004 QR encoder, anti-CSWSH/LAN-TLS validation, 13 MCP permissions in 4 categories, presets, 120 s approval gate, and zero-payload audit filters. |
| **SMART AI Dictation and Acoustics** | `dictation.ts`, `dictationClient.ts` | Bilingual ES/EN Push-to-Talk SMART mode (executed exclusively in Rust via `ai_service.rs` + DPAPI), explicit 2 s ambient calibration on 32-bit `Float32Array`, 4-environment classification, and atomic undo. |
| **60 FPS Optical Engine** | `fluid.ts`, `glow.ts`, `rim.ts`, `rhythm.ts`, `telemetry.ts`, `ambient.ts`, `color.ts` | Quarter-resolution WebGL FBO (3 planes/px, no `pow()`), BPM sync, dynamic inner glow, deferred hibernation, and allocation-free 60 FPS certification. |
| **Geometry, Physics, and Eyes** | `spring.ts`, `scale.ts`, `stage.ts`, `perimeter.ts`, `eyes.ts`, `wallpaper.ts` | Persistent damped spring physics, global scale tiers (`100%`–`120%`), side dictation scale (`80%`/`90%`/`100%`), concave SVG ears, 5 expressive eye gestures, and adaptive contrast over HD wallpapers. |
| **Hardware, Shortcuts, and SFX** | `shortcuts.ts`, `sfx.ts`, `plugins.ts`, `engine.test.ts` | Collision-free recorder for 6 global shortcuts (no `open_ring`), Glass Marimba synthesis mapped by category, and formatting utilities. |

### Layer 3 — Modular React UI (`src/components/` and `src/hooks/`)
- **Main Stage (`src/App.tsx` + `src/hooks/`):** Orchestrates visual state and composes 4 runtime hooks (`useMediaRuntime`, `useDictationRuntime`, `useConnectionsRuntime`, `useWindowOverlay`) along with `MiniNotch`, `CarouselChrome`, `GlowLayer`, `RimGlow`, `ConcurrentBubbles`, `Dock` (monochrome `Ask AI` in the main bar + `"More"` / `"Más"` popover of 7 modules), `SideNotch` (Notch Do Not Disturb + `Stay Awake`), `ClipboardStrip` (preserving Camera PNG captures in session), and `AgentApprovalCard`. Starts with an unobstructed desktop (`settingsModalOpen = false`), mounts a persistent `<input type="file" multiple>` for `File Tray`, and hides `ControlStudioDeck` on native desktop. `ActionRing` (`Ring.tsx`) was retired from the UI.
- **Notch Modules (`src/components/modules/`):** `Home`, `Media` (automatic `Music ↔ Lyrics ↔ Pill` on hover), `Audio`, `Camera` (`1:1 / 4:3 / 16:9` WYSIWYG selector + real PNG capture), `Tasks` (`Pomodoro`, `Water` SQLite `hydration_daily`, `File Tray`, `Todo/Notes`), `AskAi` (inline dictation), `Dev`.
- **On-Demand Modular Settings (`src/SettingsWindowRoot.tsx` + `src/components/SettingsPanel.tsx` + `src/components/settings/`):** Shared primitives in `ui.tsx` and **11 tabs in 4 groups** (**System:** `GeneralTab`, `SecurityTab`; **Notch:** `TopTab`, `SideTab`, `AppearanceTab`, `EyesTab`; **Voice & Controls:** `AudioSfxTab`, `DictationTab`, `ShortcutsRingTab`; **Integrations:** `ConnectionsTab`, `AboutTab`; `AudioDictationTab.tsx` removed). On Tauri, the `settings` window (`960×680`) is created on demand and destroyed on close.
- **Production Connections (`src/components/settings/ConnectionsTab.tsx` + `connections/`):** 4 production sub-tabs (**AI Vault**, **Android Bridge**, **MCP & Agents**, and **Audit** via `AuditSubTab.tsx`) with a shared `table-fixed` audit table.
- **Load, Rendering, and Lifecycle Optimization:** Lazy loading (`React.lazy` + `Suspense` + `useEverOpened`) for `SettingsModal` and `ClipboardStrip`, deferred WebGL2 hibernation with a static `204×34` 2D snapshot during silent idle, `manualChunks` in `vite.config.ts` (`vendor-react`, `vendor-motion`, `vendor-icons`), `React.memo` on hot layers (`GlowLayer` decoupled from `useI18n()`), `ResizeObserver`, and pause on `document.hidden`.

### Development Server (`vite.config.ts`)
- Pure Vite 8 at `http://127.0.0.1:3000` (`strictPort: true`, `import.meta.dirname`), launched automatically by `rust-windows/tauri.conf.json` (`beforeDevCommand: "npm run dev"`).
- No Node/Express proxy exists: all SMART dictation (STT) and `Ask AI` run in Rust (`ai_service.rs` + DPAPI key).

### Native Windows Runtime (`/rust-windows`)
- **`main.rs` and `desktop_window.rs`:** Tauri v2 host, system tray icon updated live to the active language (`apply_tray_menu_language` / `GetUserDefaultUILanguage()`, no debug DevTools option), WebView2 media permissions restricted to trusted local origins (`configure_webview2_media_permissions`), Win32 `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` styles, `window_set_focusable` for `camera`/`ai`/`todo`/clipboard, 60 Hz click-through tracker, clipboard listener, and `WTS_SESSION_LOCK` detection.
- **`ipc/` (modularized by domain):** Typed IPC commands with `IpcEnvelope<T>` (including `water_get_today`, `water_add`, `water_reset`), Windows Hello verification in `notch_patch_settings` when disabling `vaultPolicy.requireWindowsHello`, and non-blocking execution (`run_blocking_ipc`).
- **`storage.rs` and `vault.rs`:** Atomic `config.json` writes (`schemaVersion: 2`, backward-compatible with `ringConfig`/`open_ring` and sanitized `language`), SQLite WAL database (`luixiang.db`) with `hydration_daily` (> 90-day pruning), `notifications`, canonical UUIDs, concealed clipboard exclusion, and DPAPI vault in Windows Credential Manager (`Zeroizing<String>`) + anchored CredUI + safe degradation without Windows Hello.
- **`android_bridge.rs`, `bridge_server/`, `bridge_tls.rs`, and `bridge_mdns.rs`:** Transport serialized as `usb_adb` / `wifi_wss` / `bluetooth_rfcomm` (with legacy aliases `usb_adb_loopback` / `wifi_lan_wss` / `bluetooth`), modular Axum HTTP/WebSocket server on `:8765`, Bluetooth Classic RFCOMM SPP transport (`bt_rfcomm.rs` + SDP), anti-CSWSH validation, self-signed P-256 TLS certificate with DPAPI-encrypted private key (`lan-bridge.key.dpapi`), TLS 1.3 (`tokio-rustls`), and mDNS advertisement (`_luixiang._tcp.local`).
- **`mcp_server.rs`, `mcp_runtime/`, `mcp_client_config.rs`, and `bin/luixiang_mcp.rs`:** Modular Named Pipe server protected by the user SID DACL, `luixiang-mcp.exe` helper binary (`stdio` / `--hook-approve`), 13 granular permissions (28 tools), and atomic config injector with `.bak` backup for 5 clients.
- **`hardware_audio/`, `media_service.rs`, and `lyrics_client.rs`:** Modular per-app WASAPI mixer, Stay Awake (`SetThreadExecutionState`), CPU/RAM telemetry, persistent GSMTC Now Playing client, and synced lyrics via HTTPS allowlist (`lrclib.net`).
- **`ai_service.rs` and `hotkeys.rs`:** Native HTTPS Gemini client (`SMART Dictation` and `Ask AI`) reading `luixiang/gemini_api` with `Zeroizing<String>` and `x-goog-api-key` header, `AIza...` key redaction (`redact_google_api_keys`) in HTTP errors, plus collision-free `RegisterHotKey` validation and registration.
- **`tauri.conf.json` + `scripts/run-tauri.mjs`:** Packaging configuration producing **WiX MSI** (`es-ES` and `en-US`) and **NSIS** (`currentUser`, `Spanish` / `English` selector) installers bundling both `luixiang.exe` and `luixiang-mcp.exe`.

For internal details of **DeskDeck Android** (`DeskViewModel`, Compose recomposition isolation, Keystore, and 60 fps Canvas), see [`../app-android/docs/ARCHITECTURE.md`](../app-android/docs/ARCHITECTURE.md).

---

## 3. Unified Command and Approval Flow

Actions originating from either **DeskDeck Android** or a **local MCP** agent pass through the same policy in `command_bus.rs`:

1. **Input and transport validation:**
   - Android: `validate_bridge_request` (loopback/RFC-1918 host, no `Origin`, no query-string token, mandatory TLS 1.3 on LAN, and constant-time Bearer token comparison).
   - MCP: per-`USER_SID` private Named Pipe, process-chain/signature inspection (`is_script_runner_executable`), and verification that the tool is enabled under the 13 permissions.
2. **Sensitivity evaluation:**
   - Critical actions (`system_power`, `process_kill`, `delete_clear_items`, `capture_ocr`, `read_files_shelf`, `manage_plugins`, `run_quick_actions`) open a card in the Notch with a **120 s** countdown.
   - If Android mirroring is active, `agent_prompt` is broadcast simultaneously to DeskDeck; whichever channel replies first wins atomically and emits `agent_prompt_resolved` to close the other.
   - When Windows raises `WTS_SESSION_LOCK`, every pending approval is cancelled immediately (`locked_out`).
3. **Zero-payload auditing:**
   - Only `{ id, timestamp_utc_ms, channel, client_id, action_name, outcome }` is recorded in `connection_audit` with **0 bytes of arguments or responses**.
