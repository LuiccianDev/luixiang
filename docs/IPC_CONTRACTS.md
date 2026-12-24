# IPC_CONTRACTS.md — Host-Agnostic IPC Contract (React Frontend ↔ Windows Rust Runtime)

Exact specification of commands (`invoke`) and push events (`emit`) between the React web interface (`src/engine/nativeIpc.ts`) and the submodules under `rust-windows/src/ipc/` (`vault_cmds.rs`, `bridge_cmds.rs`, `mcp_cmds.rs`, `data_cmds.rs`, `hardware_cmds.rs`, `window_cmds.rs`, `tray_i18n.rs`).

---

## 1. Standard Message Envelope and Host Adaptation

### 1.1 Uniform Response and Typed Error Format
Every IPC command returns a uniform result envelope:

```json
{
  "ok": true,
  "data": { "...": "..." }
}
```

```json
{
  "ok": false,
  "error": {
    "code": "VAULT_HELLO_CANCELLED",
    "message": "The user cancelled Windows Hello verification.",
    "recoverable": true
  }
}
```

**Standard error codes (`error.code`):**
- `VAULT_NOT_FOUND` | `VAULT_CREDENTIAL_REVOKED` | `VAULT_HELLO_CANCELLED` | `VAULT_DPAPI_ERROR`
- `BRIDGE_PORT_IN_USE` | `BRIDGE_TLS_CERT_ERROR` | `BRIDGE_DEVICE_NOT_FOUND`
- `MCP_PIPE_ERROR` | `MCP_PERMISSION_DEPENDENCY_BLOCKED` | `MCP_CLIENT_CONFIG_WRITE_FAILED`
- `APPROVAL_NOT_FOUND` | `APPROVAL_EXPIRED` | `APPROVAL_LOCKED_OUT`
- `STORAGE_IO_ERROR` | `INVALID_PAYLOAD`

### 1.2 Host Mapping Table (Tauri v2 vs. Direct WebView2)

| Direction | Tauri v2 | Direct WebView2 (`windows` crate) |
| :--- | :--- | :--- |
| **UI → Rust (Command)** | `invoke<T>(command, payload)` → `#[tauri::command]` | `window.chrome.webview.postMessage({ id, command, payload })` → `WebMessageReceived` responds with `{ id, ok, data \| error }` |
| **Rust → UI (Push Event)** | `app.emit(event, payload)` → `listen(event, cb)` | `ICoreWebView2::PostWebMessageAsJson({ event, payload })` → global listener on `window.chrome.webview` |

> **Implementation rule in `src/`:** Centralize all calls in a single client adapter (e.g., `src/engine/nativeIpc.ts`) that detects `window.__TAURI_INTERNALS__` or `window.chrome?.webview` and degrades cleanly in browser mode without coupling React components to the host.

---

## 2. Domain 1 — Native AI Vault (`vault_*`)

> **Zero-Secrets Invariant:** No `vault_*` command accepts or returns a raw API key to the WebView. The `vaultPolicy.requireWindowsHello` policy is read directly in Rust from `config.json`.

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `vault_status` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | `{ "target": string, "state": "linked" \| "pending" \| "revoked", "storage": "windows_dpapi", "helloProtected": boolean, "updatedAtIso": string \| null }` (`VaultStatusData`) |
| `vault_prompt_store` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | Opens `CredUIPromptForWindowsCredentialsW` outside the WebView and returns `{ "state": "linked", "updatedAtIso": string }` (`VaultPromptStoreData`) |
| `vault_verify_gemini` | `{ "target": "luixiang/gemini_api", "model"?: string \| null }` *(default `"gemini-2.5-flash"`)* | `{ "reachable": boolean, "latencyMs": number, "model": string, "message": string }` (`VaultVerifyGeminiData`) |
| `vault_revoke` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | `{ "state": "revoked" }` (`VaultRevokeData`) |
| `vault_hello_availability` | `{}` | `{ "available": boolean, "status": string, "message": string }` (`HelloAvailabilityData`) |
| `vault_hello_verify` | `{ "reason": string }` | `{ "verified": boolean, "message": string }` (`HelloVerifyData`, fail-closed) |

---

## 3. Domain 2 — Android Companion Bridge (`bridge_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `bridge_get_state` | `{}` | `{ "config": PersistedAndroidBridgeConfig, "listening": boolean, "activeClients": number, "qrSession": QrPairingSessionDto \| null, "bluetooth": BluetoothAdapterStatusDto, "error": string \| null }` (`BridgeStateData`) |
| `bridge_update_config` | `{ "patch": Partial<PersistedAndroidBridgeConfig> }` | `{ "config": PersistedAndroidBridgeConfig, "listening": boolean, "activeClients": number, "qrSession": QrPairingSessionDto \| null, "bluetooth": BluetoothAdapterStatusDto, "error": string \| null }` (`BridgeStateData`) |
| `bridge_toggle_capability` | `{ "capabilityId": AndroidSyncCapabilityId, "enabled": boolean }` | `Record<string, boolean>` *(direct `BTreeMap<String, bool>` map of updated capabilities)* |
| `bridge_rotate_qr` | `{}` | `{ "sessionId": string, "hostHint": string, "port": number, "fingerprintSha256": string, "vaultSlot": "luixiang/deskdeck_bridge_token", "remainingSec": number, "expired": boolean }` (`QrPairingSessionDto`) |
| `bridge_firewall_status` | `{ "port"?: number \| null }` *(default `8765`)* | `{ "rulePresent": boolean, "profilePrivateOnly": boolean, "commandPreview": string }` (`BridgeFirewallStatusData`) |
| `bridge_revoke_device` | `{ "deviceId": string }` | `PersistedAndroidBridgeConfig` *(full updated config after removing the device from `pairedDevices`)* |
| `bridge_sync_pomodoro_state` | `{ "isRunning": boolean, "remainingSeconds": number, "totalSeconds": number, "modeLabel": string }` | `{ "saved": true }` *(emits Pomodoro state to connected DeskDeck)* |

**Push Events (`Rust → UI`):**
- `bridge:status_changed` → `{ "listening": boolean, "transport": "usb_adb" \| "wifi_wss" \| "bluetooth_rfcomm", "activeClients": number, "port": number, "error": string \| null }`
- `bridge:device_paired` → `{ "device": PairedAndroidDeviceRecord }`
- `bridge:device_presence` → `{ "deviceId": string, "connected": boolean, "batteryPercent"?: number, "isCharging"?: boolean }`
- `bridge:shelf_push` → `{ "itemId": string, "kind": string, "title": string, "content": string, "addedAtMs": number }`
- `bridge:notch_control` → `{ "action": "open_view" \| "collapse" \| "toggle_shell_style" \| "start_dictation", "viewId": string \| null }`
- `bridge:note_upsert` → `{ "noteId": string, "title": string, "body": string, "pinned": boolean, "updatedAtMs"?: number }` *(emitted from DeskDeck and MCP `notes_upsert`)*
- `bridge:note_deleted` → `{ "noteId": string }`
- `bridge:stay_awake_set` → `{ "enabled": boolean, "durationMinutes"?: number, "remainingSeconds"?: number }` *(emitted from DeskDeck, Rust expiration timer, and MCP `stay_awake_set`)*
- `bridge:pomodoro_control` → `{ "command": "start" \| "pause" \| "resume" \| "reset" \| "stop", "durationMinutes": number \| null }` *(emitted from DeskDeck and MCP `pomodoro_control`)*
- `bridge:audio_output_selected` → `{ "outputDevice": string }`
- `bridge:macro_action` → `{ "id": string, "label": string, "actionType": string, "payload": string }`
- `bridge:obs_toggled` → `{ "onAir": boolean }`
- `bridge:rule_toggled` → `{ "ruleId": string, "active": boolean }`
- `bridge:power_profile_set` → `{ "profile": "gaming" \| "silent" \| "performance" }`

**Internal / Reserved Push Events (`Rust → UI`, no active TypeScript listener):**
- `bridge:system_power` → `{ "action": "lock" \| "display_off" \| "sleep" \| "restart" \| "shutdown" }` *(internal/reserved; requires `notch_controls`, checks `WTS_SESSION_LOCK`, and uses the 120 s confirmation gate with `MAX_PENDING_ANDROID_GATES = 1`)*
- `bridge:process_kill` → `{ "pid": number, "name": string }` *(internal/reserved; requires `notch_controls`, checks `WTS_SESSION_LOCK`, and uses the 120 s confirmation gate with `MAX_PENDING_ANDROID_GATES = 1`)*

---

## 4. Domain 3 — Local MCP Server and 13 Permissions (`mcp_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `mcp_get_state` | `{}` | `{ "config": PersistedMcpServerConfig, "pipePath": "\\\\.\\pipe\\luixiang-mcp-<USER_SID>", "visibleTools": string[] }` (`McpStateData`) |
| `mcp_update_config` | `{ "patch": Partial<PersistedMcpServerConfig> }` | `{ "config": PersistedMcpServerConfig, "pipePath": "\\\\.\\pipe\\luixiang-mcp-<USER_SID>", "visibleTools": string[] }` (`McpStateData`) |
| `mcp_toggle_permission` | `{ "permissionId": McpPermissionId }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[], "blockedReason": string \| null, "autoDisabled": McpPermissionId[] }` (`McpTogglePermissionData`) |
| `mcp_apply_preset` | `{ "presetId": "read_only" \| "productivity" \| "revoke_all" }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[], "blockedReason": null, "autoDisabled": [] }` (`McpTogglePermissionData`) |
| `mcp_connect_client` | `{ "clientId": "claude_desktop" \| "claude_code" \| "cursor" \| "codex" \| "antigravity", "connect": boolean }` | `{ "clientId": string, "connected": boolean, "configPath": string, "backupPath": string \| null, "cliCommandPreview"?: string }` (`McpConnectClientData`; `cliCommandPreview` is only included for `claude_code`) |

> **Mandatory side effect:** `mcp_toggle_permission`, `mcp_apply_preset`, and `mcp_update_config` must emit `notifications/tools/list_changed` over the Named Pipe to all active `luixiang-mcp.exe` processes.

**Push Events (`Rust → UI`):**
- `mcp:todo_created` → `{ "todo": StoredTodo }`
- `mcp:shelf_updated` → `{ "action": "add", "item": StoredShelfItem } \| { "action": "delete", "itemId": string } \| { "action": "clear", "deletedCount": number }`
- `mcp:items_deleted` → `{ "kind": "todo" \| "note" \| "shelf", "id": string, "deleted": boolean }`
- `mcp:notch_notify` → `{ "id": string, "source": string, "title": string, "message": string, "level": "info" \| "success" \| "warning" \| "error", "copyText": string \| null, "openTarget": string \| null, "createdAtMs": number }`
- `mcp:notch_status_banner` → `{ "text": string, "badge": string \| null, "durationSec": number }`
- `mcp:water_logged` → `{ "amountMl": number, "totalMl": number, "reset": boolean, "day": StoredHydrationDay \| null }`
- `mcp:settings_patched` → `{ "shell": PersistedShellConfig, "askAiProfile": "fast" \| "balanced" }`
- `mcp:plugin_toggled` → `{ "pluginId": string, "enabled": boolean }`
- `mcp:ring_preset_triggered` → `{ "presetId": string, "label": string \| null }` *(legacy — consumed in `src/App.tsx`)*

---

## 5. Domain 4 — Notch Approval Gate (`agent_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `agent_get_pending` | `{}` | `{ "prompt": PendingApproval \| null }` (`AgentPendingData`) |
| `agent_resolve_prompt` | `{ "requestId": string, "decision": "allow" \| "always_allow" \| "deny" \| "choice" \| "lock_session", "choiceLabel"?: string \| null }` | `{ "requestId": string, "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" \| "locked_out" }` (`AgentResolvedData`) |

**Push Events (`Rust → UI`):**
- `agent:prompt_opened` → `{ "prompt": PendingApproval }` (expands the Notch to the `agents` view and plays SFX feedback)
- `agent:prompt_tick` → `{ "requestId": string, "remainingSec": number }` (countdown `120 → 0`)
- `agent:prompt_resolved` → `{ "requestId": string, "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" \| "expired" \| "locked_out", "choiceLabel": string \| null, "resolvedBy": "notch" \| "android" \| "system" }`

---

## 6. Domain 5 — Zero-Payload Audit (`audit_*`) and Notch State (`notch_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `audit_list` | `{ "channel"?: "all" \| "mcp" \| "android", "outcome"?: "all" \| "ok" \| "denied" \| "expired" \| "blocked", "limit"?: number }` *(defaults: `"all"`, `"all"`, `200`)* | `{ "entries": StoredAuditEntry[] }` (always `payloadStored: false`) |
| `audit_record` | `{ "channel": "mcp" \| "android", "client": string, "action": string, "outcome": "ok" \| "denied" \| "expired" \| "blocked" }` | `{ "id": string, "timestampUtcMs": number, "channel": string, "client": string, "action": string, "outcome": string, "payloadStored": false }` (`StoredAuditEntry`, emits `audit:entry_appended`) |
| `audit_clear` | `{}` | `{ "cleared": true }` |
| `notch_get_settings` | `{}` | `AppPersistedSettings` object sanitized via `sanitized_for_ipc()` (no secrets or device hashes, `schemaVersion: 2`, `language?: "en" \| "es" \| null`) |
| `notch_patch_settings` | `{ "patch": Partial<AppPersistedSettings> }` | `{ "saved": true }` (rejects direct patches to `androidBridge`/`mcpServer`, requires Windows Hello when disabling `vaultPolicy.requireWindowsHello` or `protectClipboard`, and updates the System Tray menu when `language` changes) |
| `notch_sync_hotkeys` | `{ "shortcuts": Record<NotchQuickActionId, string> }` | `{ "registered": string[], "failed": string[] }` (`SyncHotkeysData`) |

**Push Events (`Rust → UI`):**
- `audit:entry_appended` → `{ "entry": StoredAuditEntry }`
- `notch:hotkey_triggered` → `{ "actionId": NotchQuickActionId }`
- `notch:session_locked` → `{ "locked": true }` (reflects `WTS_SESSION_LOCK`)
- `notch:native_hover` → `{ "hovered": boolean }`
- `notch:native_cursor` → `{ "x": number, "y": number }` (`WindowCursorPos`)
- `notch:monitor_changed` → `{ "displayIndex": number, "activeMonitor": NativeMonitorInfo, "monitors": NativeMonitorInfo[] }` (`MonitorChangedPayload`)
- `notch:settings_window_opened` → `{ "initialTab": string \| null }` *(targeted at `main` window)*
- `notch:settings_window_closed` → `{}` *(targeted at `main` window)*

---

## 7. Domains 6, 7, and 8 — Window (`window_*`), Data (`data_cmds`), Hardware (`hw_*`), and AI (`ai_*`)

### 7.1 Overlay and Settings Window (`window_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `window_set_hit_regions` | `{ "payload": { "rects": HitRect[], "fullCapture": boolean, "topRects"?: HitRect[] } }` | `{ "saved": true }` |
| `window_set_focusable` | `{ "focusable": boolean }` | `{ "saved": true }` |
| `window_get_cursor_pos` | `{}` | `{ "x": number, "y": number }` (`WindowCursorPos`) |
| `window_set_compact_idle_strip` | `{ "compact": boolean }` | `{ "saved": true }` |
| `window_reveal_main` | `{}` | `{ "saved": true }` |
| `window_set_cursor_gaze_enabled` | `{ "enabled": boolean }` | `{ "saved": true }` |
| `window_list_monitors` | `{}` | `NativeMonitorInfo[]` (`{ "index", "id", "name", "left", "top", "width", "height", "isPrimary", "scaleFactor" }`) |
| `window_set_monitor` | `{ "displayIndex": number }` | `{ "displayIndex": number, "activeMonitor": NativeMonitorInfo, "monitors": NativeMonitorInfo[] }` (`MonitorChangedPayload`, emits `notch:monitor_changed`) |
| `window_open_settings` | `{ "initialTab"?: string \| null, "triggerCalibration"?: boolean }` | `{ "saved": true }` *(creates or focuses the `960×680` `settings` window)* |
| `window_close_settings` | `{}` | `{ "saved": true }` *(destroys the `settings` window and emits `notch:settings_window_closed`)* |
| `window_settings_control` | `{ "action": "start_dragging" \| "minimize" \| "toggle_maximize" \| "close" }` | `{ "saved": true }` |
| `window_settings_relay` | `{ "target": "main" \| "settings", "eventName": "settings:*", "payload": unknown }` | `{ "saved": boolean }` *(`false` if `target === "settings"` and the window does not exist)* |

**Settings Window Events (`Rust → settings` and inter-window relay via `window_settings_relay`):**
- `settings:visibility` → `{ "visible": boolean }` *(Rust → `settings`)*
- `settings:focus_tab` → `{ "initialTab": string \| null, "triggerCalibration": boolean }` *(Rust → `settings`)*
- `settings:request_snapshot` → `{}` *(relay `settings` → `main`)*
- `settings:snapshot` → `SettingsSnapshotPayload` *(relay `main` → `settings`)*
- `settings:wallpaper_data` → `{ "customWallpaper": CustomWallpaperData \| null }` *(relay `main` → `settings`)*
- `settings:mic_rms` → `{ "rms": number }` *(relay `main` → `settings`)*
- `settings:action` → `SettingsBridgeAction` *(relay `settings` → `main`)*
- `settings:action_result` → `{ "requestId": string, "value": boolean }` *(relay `main` → `settings`)*

### 7.2 SQLite Data and Notifications (`notes_*`, `shelf_*`, `todos_*`, `water_*`, `notifications_*`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `notes_list` | `{}` | `StoredNote[]` (`{ "noteId", "title", "body", "pinned", "updatedAtMs" }`) |
| `notes_upsert` | `{ "noteId": string, "title": string, "body": string, "pinned": boolean }` | `StoredNote[]` *(persists in `luixiang.db` and broadcasts `notes_sync` to Android)* |
| `notes_delete` | `{ "noteId": string }` | `StoredNote[]` *(deletes from `luixiang.db` and broadcasts `notes_sync` to Android)* |
| `shelf_list` | `{}` | `StoredShelfItem[]` (`{ "itemId", "kind", "title", "refValue", "addedAtMs" }`) |
| `shelf_upsert` | `{ "itemId"?: string \| null, "kind": string, "title": string, "refValue": string }` | `StoredShelfItem` (`{ "itemId", "kind", "title", "refValue", "addedAtMs" }`) |
| `shelf_delete` | `{ "itemId": string }` | `{ "saved": true }` |
| `todos_list` | `{}` | `StoredTodo[]` (`{ "todoId", "text", "done", "createdAtMs" }`) |
| `todos_upsert` | `{ "todoId"?: string \| null, "text": string, "done": boolean }` | `StoredTodo` (`{ "todoId", "text", "done", "createdAtMs" }`) |
| `todos_delete` | `{ "todoId": string }` | `{ "saved": boolean }` *(`true` if the deleted row existed)* |
| `water_get_today` | `{}` | `StoredHydrationDay` (`{ "dateKey", "totalMl", "goalMl", "hourly": { "h", "ml" }[], "updatedAt" }`) |
| `water_add` | `{ "amountMl": number, "hourSlot"?: string \| null, "goalMl"?: number \| null }` | `StoredHydrationDay` *(automatic > 90-day pruning in `hydration_daily`)* |
| `water_reset` | `{ "goalMl"?: number \| null }` | `StoredHydrationDay` |
| `notifications_list` | `{ "limit"?: number }` *(default `MAX_NOTIFICATIONS_ROWS`)* | `StoredNotification[]` (`{ "id", "source", "title", "message", "level", "copyText", "openTarget", "createdAtMs" }`) |
| `notifications_delete` | `{ "id": string }` | `{ "saved": true }` |
| `notifications_clear` | `{}` | `{ "saved": true }` |
| `notifications_open_target` | `{ "target": string }` | `{ "opened": boolean, "kind": "url" \| "file" \| "directory", "target": string }` (`OpenTargetData`, validated by `classify_and_validate_open_target`) |

### 7.3 Hardware, Audio, Clipboard, and Dictation (`hw_*`, `dictation_inject_text`)

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `hw_get_telemetry` | `{}` | `{ "cpuPercent": number, "ramUsedGb": number, "ramTotalGb": number, "ramPercent": number }` (`WindowsTelemetrySnapshot`) |
| `hw_set_stay_awake` | `{ "enabled": boolean, "durationMinutes"?: number \| null }` | `boolean` *(resulting active state; broadcasts `stay_awake` to Android)* |
| `hw_list_audio_sessions` | `{}` | `WasapiSessionDto[]` (`{ "id", "pid", "name", "channel", "volume", "muted", "accent", "glyph" }`) |
| `hw_set_audio_session` | `{ "sessionId": string, "volume"?: number \| null, "muted"?: boolean \| null }` | `{ "saved": true }` |
| `hw_get_now_playing` | `{}` | `GsmtcNowPlayingDto` (`{ "active", "title", "artist", "album", "sourceApp", "isPlaying", "positionSec", "durationSec", "artworkDataUrl"?, "artworkHash"?, "dominantColorHex"?, "volume", "isMuted", "lyrics", "lyricsStatus", "activeLyricIndex"? }`) |
| `hw_media_command` | `{ "command": "toggle_play" \| "next" \| "previous" \| "seek", "seekSeconds"?: number \| null }` | `boolean` |
| `hw_list_clipboard` | `{ "limit"?: number }` *(default `40`)* | `StoredClipboardEntry[]` (`{ "entryId", "kind", "preview", "pinned", "capturedAtMs" }`) |
| `hw_clipboard_set_pinned` | `{ "entryId": string, "pinned": boolean }` | `{ "saved": boolean }` |
| `hw_clipboard_delete` | `{ "entryId": string }` | `{ "saved": boolean }` |
| `hw_list_brightness_monitors` | `{ "forceRefresh"?: boolean }` | `BrightnessMonitorDto[]` (`{ "id", "name", "deviceName", "isPrimary", "supported", "backend", "percent" }`) |
| `hw_get_brightness` | `{}` | `{ "percent": number, "supported": boolean, "backend": "wmi" \| "ddc_ci" \| "unsupported" }` (`DisplayBrightnessDto`) |
| `hw_set_brightness` | `{ "percent": number, "targetIds"?: string[] \| null }` | `DisplayBrightnessDto` *(emits `brightness:updated`)* |
| `hw_get_windows_wallpaper` | `{}` | `{ "path": string, "exists": boolean, "dataUrl": string \| null }` (`WindowsWallpaperDto`) |
| `hw_set_windows_wallpaper` | `{ "dataUrl": string, "name": string }` | `WindowsWallpaperDto` |
| `hw_get_autostart` | `{}` | `{ "enabled": boolean, "executablePath": string }` (`AutostartStatusDto`, `HKCU\...\Run`) |
| `hw_set_autostart` | `{ "enabled": boolean }` | `AutostartStatusDto` |
| `dictation_inject_text` | `{ "text": string, "keepClipboardBackup"?: boolean }` | `{ "injected": boolean, "method": "unicode" \| "paste_restore" \| "clipboard_only", "copiedToClipboard": boolean, "targetLabel": string \| null, "reason": string }` (`DictationInjectResult`) |

**Push Events (`Rust → UI`):**
- `audio:updated` → `WasapiSessionDto[]`
- `brightness:updated` → `DisplayBrightnessDto`
- `media:updated` → `GsmtcNowPlayingDto`
- `media:position` → `{ "positionSec": number, "durationSec": number, "activeLyricIndex"?: number }` (`MediaPositionTickDto`, lightweight ticker consumed in `src/hooks/useMediaRuntime.ts`)
- `clipboard:entry_added` → `{ "entryId": string, "kind": "text" \| "link" \| "color" \| "code", "title": string, "preview": string, "sourceApp": "Windows", "capturedAtMs": number }` *(omits plaintext preview while `protectClipboard` is locked)*

### 7.4 Native Gemini AI in Rust (`ai_*`)

> Runs SMART Dictation and Ask AI from `ai_service.rs` by reading the DPAPI key `luixiang/gemini_api` (`Zeroizing<String>`, `x-goog-api-key` header) and redacting `AIza...` in errors.

| Command | Input (`payload`) | Output (`data`) |
| :--- | :--- | :--- |
| `ai_transcribe_audio` | `{ "base64Audio": string, "mimeType": string, "fileName"?: string \| null, "agentMode": string, "durationSec": number }` | `{ "text": string, "agentMode": string, "durationSec": number, "model": string }` (`AiTranscribeData`) |
| `ai_ask` | `{ "prompt": string, "agentMode": string, "profile"?: "fast" \| "balanced" \| null }` | `{ "answer": string, "model": string, "profile": "fast" \| "balanced", "latencyMs": number }` (`AiAskData`) |

---

## 8. Local Agent Verification Checklist

- [ ] All commands return `{ ok, data | error }` with typed error codes (no ad-hoc strings or panics).
- [ ] No command or event serializes API keys, Bearer tokens, password-manager clipboard content, or MCP tool payloads.
- [ ] `agent_resolve_prompt` and `agent_reply` (from Android) pass through the same mutex/state in `command_bus.rs` to ensure idempotent resolution (first responder wins).
- [ ] `mcp_toggle_permission` validates the `delete_clear_items` dependency in Rust even if the frontend has been modified.
