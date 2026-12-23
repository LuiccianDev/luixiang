# IPC_CONTRACTS.md — Contrato IPC Agnóstico (Frontend React ↔ Runtime Rust Windows)

Especificación exacta de comandos (`invoke`) y eventos push (`emit`) entre la interfaz web React (`src/engine/nativeIpc.ts`) y los submódulos de `rust-windows/src/ipc/` (`vault_cmds.rs`, `bridge_cmds.rs`, `mcp_cmds.rs`, `data_cmds.rs`, `hardware_cmds.rs`, `window_cmds.rs`, `tray_i18n.rs`).

---

## 1. Sobre Estándar de Mensajes y Adaptación de Host

### 1.1 Formato de Respuesta y Error Tipado
Todo comando IPC responde con un resultado uniforme:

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
    "message": "El usuario canceló la verificación de Windows Hello.",
    "recoverable": true
  }
}
```

**Códigos de error estándar (`error.code`):**
- `VAULT_NOT_FOUND` | `VAULT_CREDENTIAL_REVOKED` | `VAULT_HELLO_CANCELLED` | `VAULT_DPAPI_ERROR`
- `BRIDGE_PORT_IN_USE` | `BRIDGE_TLS_CERT_ERROR` | `BRIDGE_DEVICE_NOT_FOUND`
- `MCP_PIPE_ERROR` | `MCP_PERMISSION_DEPENDENCY_BLOCKED` | `MCP_CLIENT_CONFIG_WRITE_FAILED`
- `APPROVAL_NOT_FOUND` | `APPROVAL_EXPIRED` | `APPROVAL_LOCKED_OUT`
- `STORAGE_IO_ERROR` | `INVALID_PAYLOAD`

### 1.2 Tabla de Mapeo entre Hosts (Tauri v2 vs. WebView2 Directo)

| Dirección | Tauri v2 | WebView2 Directo (`windows` crate) |
| :--- | :--- | :--- |
| **UI → Rust (Comando)** | `invoke<T>(command, payload)` → `#[tauri::command]` | `window.chrome.webview.postMessage({ id, command, payload })` → `WebMessageReceived` responde con `{ id, ok, data \| error }` |
| **Rust → UI (Evento push)** | `app.emit(event, payload)` → `listen(event, cb)` | `ICoreWebView2::PostWebMessageAsJson({ event, payload })` → listener global en `window.chrome.webview` |

> **Regla de implementación en `src/`:** Centraliza todas las llamadas en un único adaptador cliente (por ejemplo `src/engine/nativeIpc.ts`) que detecte `window.__TAURI_INTERNALS__` o `window.chrome?.webview` y degrade limpiamente en modo navegador web sin acoplar componentes React al host.

---

## 2. Dominio 1 — Bóveda Nativa IA (`vault_*`)

> **Invariante Zero-Secrets:** Ningún comando `vault_*` acepta ni devuelve una clave API cruda hacia el WebView. La política `vaultPolicy.requireWindowsHello` se lee directamente en Rust desde `config.json`.

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `vault_status` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | `{ "target": string, "state": "linked" \| "pending" \| "revoked", "storage": "windows_dpapi", "helloProtected": boolean, "updatedAtIso": string \| null }` (`VaultStatusData`) |
| `vault_prompt_store` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | Abre `CredUIPromptForWindowsCredentialsW` fuera del WebView y devuelve `{ "state": "linked", "updatedAtIso": string }` (`VaultPromptStoreData`) |
| `vault_verify_gemini` | `{ "target": "luixiang/gemini_api", "model"?: string \| null }` *(por defecto `"gemini-2.5-flash"`)* | `{ "reachable": boolean, "latencyMs": number, "model": string, "message": string }` (`VaultVerifyGeminiData`) |
| `vault_revoke` | `{ "target": "luixiang/gemini_api" \| "luixiang/deskdeck_bridge_token" }` | `{ "state": "revoked" }` (`VaultRevokeData`) |
| `vault_hello_availability` | `{}` | `{ "available": boolean, "status": string, "message": string }` (`HelloAvailabilityData`) |
| `vault_hello_verify` | `{ "reason": string }` | `{ "verified": boolean, "message": string }` (`HelloVerifyData`, fail-closed) |

---

## 3. Dominio 2 — Android Companion Bridge (`bridge_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `bridge_get_state` | `{}` | `{ "config": PersistedAndroidBridgeConfig, "listening": boolean, "activeClients": number, "qrSession": QrPairingSessionDto \| null, "bluetooth": BluetoothAdapterStatusDto, "error": string \| null }` (`BridgeStateData`) |
| `bridge_update_config` | `{ "patch": Partial<PersistedAndroidBridgeConfig> }` | `{ "config": PersistedAndroidBridgeConfig, "listening": boolean, "activeClients": number, "qrSession": QrPairingSessionDto \| null, "bluetooth": BluetoothAdapterStatusDto, "error": string \| null }` (`BridgeStateData`) |
| `bridge_toggle_capability` | `{ "capabilityId": AndroidSyncCapabilityId, "enabled": boolean }` | `Record<string, boolean>` *(mapa directo `BTreeMap<String, bool>` de capacidades actualizadas)* |
| `bridge_rotate_qr` | `{}` | `{ "sessionId": string, "hostHint": string, "port": number, "fingerprintSha256": string, "vaultSlot": "luixiang/deskdeck_bridge_token", "remainingSec": number, "expired": boolean }` (`QrPairingSessionDto`) |
| `bridge_firewall_status` | `{ "port"?: number \| null }` *(por defecto `8765`)* | `{ "rulePresent": boolean, "profilePrivateOnly": boolean, "commandPreview": string }` (`BridgeFirewallStatusData`) |
| `bridge_revoke_device` | `{ "deviceId": string }` | `PersistedAndroidBridgeConfig` *(configuración completa actualizada tras eliminar el dispositivo de `pairedDevices`)* |
| `bridge_sync_pomodoro_state` | `{ "isRunning": boolean, "remainingSeconds": number, "totalSeconds": number, "modeLabel": string }` | `{ "saved": true }` *(emite estado de Pomodoro hacia DeskDeck conectado)* |

**Eventos Push (`Rust → UI`):**
- `bridge:status_changed` → `{ "listening": boolean, "transport": "usb_adb" \| "wifi_wss" \| "bluetooth_rfcomm", "activeClients": number, "port": number, "error": string \| null }`
- `bridge:device_paired` → `{ "device": PairedAndroidDeviceRecord }`
- `bridge:device_presence` → `{ "deviceId": string, "connected": boolean, "batteryPercent"?: number, "isCharging"?: boolean }`
- `bridge:shelf_push` → `{ "itemId": string, "kind": string, "title": string, "content": string, "addedAtMs": number }`
- `bridge:notch_control` → `{ "action": "open_view" \| "collapse" \| "toggle_shell_style" \| "start_dictation", "viewId": string \| null }`
- `bridge:note_upsert` → `{ "noteId": string, "title": string, "body": string, "pinned": boolean, "updatedAtMs"?: number }` *(emitido desde DeskDeck y desde la herramienta MCP `notes_upsert`)*
- `bridge:note_deleted` → `{ "noteId": string }`
- `bridge:stay_awake_set` → `{ "enabled": boolean, "durationMinutes"?: number, "remainingSeconds"?: number }` *(emitido desde DeskDeck, temporizador de expiración en Rust y MCP `stay_awake_set`)*
- `bridge:pomodoro_control` → `{ "command": "start" \| "pause" \| "resume" \| "reset" \| "stop", "durationMinutes": number \| null }` *(emitido desde DeskDeck y MCP `pomodoro_control`)*
- `bridge:audio_output_selected` → `{ "outputDevice": string }`
- `bridge:macro_action` → `{ "id": string, "label": string, "actionType": string, "payload": string }`
- `bridge:obs_toggled` → `{ "onAir": boolean }`
- `bridge:rule_toggled` → `{ "ruleId": string, "active": boolean }`
- `bridge:power_profile_set` → `{ "profile": "gaming" \| "silent" \| "performance" }`

**Eventos Push internos / reservados (`Rust → UI`, sin listener activo en TypeScript):**
- `bridge:system_power` → `{ "action": "lock" \| "display_off" \| "sleep" \| "restart" \| "shutdown" }` *(interno/reservado; requiere `notch_controls`, verifica `WTS_SESSION_LOCK` y usa puerta de confirmación de 120 s con cola `MAX_PENDING_ANDROID_GATES = 1`)*
- `bridge:process_kill` → `{ "pid": number, "name": string }` *(interno/reservado; requiere `notch_controls`, verifica `WTS_SESSION_LOCK` y usa puerta de confirmación de 120 s con cola `MAX_PENDING_ANDROID_GATES = 1`)*

---

## 4. Dominio 3 — Servidor MCP Local y 13 Permisos (`mcp_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `mcp_get_state` | `{}` | `{ "config": PersistedMcpServerConfig, "pipePath": "\\\\.\\pipe\\luixiang-mcp-<USER_SID>", "visibleTools": string[] }` (`McpStateData`) |
| `mcp_update_config` | `{ "patch": Partial<PersistedMcpServerConfig> }` | `{ "config": PersistedMcpServerConfig, "pipePath": "\\\\.\\pipe\\luixiang-mcp-<USER_SID>", "visibleTools": string[] }` (`McpStateData`) |
| `mcp_toggle_permission` | `{ "permissionId": McpPermissionId }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[], "blockedReason": string \| null, "autoDisabled": McpPermissionId[] }` (`McpTogglePermissionData`) |
| `mcp_apply_preset` | `{ "presetId": "read_only" \| "productivity" \| "revoke_all" }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[], "blockedReason": null, "autoDisabled": [] }` (`McpTogglePermissionData`) |
| `mcp_connect_client` | `{ "clientId": "claude_desktop" \| "claude_code" \| "cursor" \| "codex" \| "antigravity", "connect": boolean }` | `{ "clientId": string, "connected": boolean, "configPath": string, "backupPath": string \| null, "cliCommandPreview"?: string }` (`McpConnectClientData`; `cliCommandPreview` solo se incluye para `claude_code`) |

> **Efecto colateral obligatorio:** `mcp_toggle_permission`, `mcp_apply_preset` y `mcp_update_config` deben emitir `notifications/tools/list_changed` sobre el Named Pipe hacia todos los procesos `luixiang-mcp.exe` activos.

**Eventos Push (`Rust → UI`):**
- `mcp:todo_created` → `{ "todo": StoredTodo }`
- `mcp:shelf_updated` → `{ "action": "add", "item": StoredShelfItem } \| { "action": "delete", "itemId": string } \| { "action": "clear", "deletedCount": number }`
- `mcp:items_deleted` → `{ "kind": "todo" \| "note" \| "shelf", "id": string, "deleted": boolean }`
- `mcp:notch_notify` → `{ "id": string, "source": string, "title": string, "message": string, "level": "info" \| "success" \| "warning" \| "error", "copyText": string \| null, "openTarget": string \| null, "createdAtMs": number }`
- `mcp:notch_status_banner` → `{ "text": string, "badge": string \| null, "durationSec": number }`
- `mcp:water_logged` → `{ "amountMl": number, "totalMl": number, "reset": boolean, "day": StoredHydrationDay \| null }`
- `mcp:settings_patched` → `{ "shell": PersistedShellConfig, "askAiProfile": "fast" \| "balanced" }`
- `mcp:plugin_toggled` → `{ "pluginId": string, "enabled": boolean }`
- `mcp:ring_preset_triggered` → `{ "presetId": string, "label": string \| null }` *(legado — consumido en `src/App.tsx`)*

---

## 5. Dominio 4 — Puerta de Aprobación del Notch (`agent_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `agent_get_pending` | `{}` | `{ "prompt": PendingApproval \| null }` (`AgentPendingData`) |
| `agent_resolve_prompt` | `{ "requestId": string, "decision": "allow" \| "always_allow" \| "deny" \| "choice" \| "lock_session", "choiceLabel"?: string \| null }` | `{ "requestId": string, "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" \| "locked_out" }` (`AgentResolvedData`) |

**Eventos Push (`Rust → UI`):**
- `agent:prompt_opened` → `{ "prompt": PendingApproval }` (expande el Notch a la vista `agents` y suena feedback SFX)
- `agent:prompt_tick` → `{ "requestId": string, "remainingSec": number }` (cuenta regresiva `120 → 0`)
- `agent:prompt_resolved` → `{ "requestId": string, "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" \| "expired" \| "locked_out", "choiceLabel": string \| null, "resolvedBy": "notch" \| "android" \| "system" }`

---

## 6. Dominio 5 — Auditoría Zero-Payload (`audit_*`) y Estado del Notch (`notch_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `audit_list` | `{ "channel"?: "all" \| "mcp" \| "android", "outcome"?: "all" \| "ok" \| "denied" \| "expired" \| "blocked", "limit"?: number }` *(por defecto `"all"`, `"all"`, `200`)* | `{ "entries": StoredAuditEntry[] }` (siempre `payloadStored: false`) |
| `audit_record` | `{ "channel": "mcp" \| "android", "client": string, "action": string, "outcome": "ok" \| "denied" \| "expired" \| "blocked" }` | `{ "id": string, "timestampUtcMs": number, "channel": string, "client": string, "action": string, "outcome": string, "payloadStored": false }` (`StoredAuditEntry`, emite `audit:entry_appended`) |
| `audit_clear` | `{}` | `{ "cleared": true }` |
| `notch_get_settings` | `{}` | Objeto `AppPersistedSettings` sanitizado vía `sanitized_for_ipc()` (sin secretos ni hashes de dispositivo, `schemaVersion: 2`, `language?: "en" \| "es" \| null`) |
| `notch_patch_settings` | `{ "patch": Partial<AppPersistedSettings> }` | `{ "saved": true }` (rechaza parches directos a `androidBridge`/`mcpServer`, exige Windows Hello al desactivar `vaultPolicy.requireWindowsHello` o `protectClipboard` y actualiza menú del System Tray si cambia `language`) |
| `notch_sync_hotkeys` | `{ "shortcuts": Record<NotchQuickActionId, string> }` | `{ "registered": string[], "failed": string[] }` (`SyncHotkeysData`) |

**Eventos Push (`Rust → UI`):**
- `audit:entry_appended` → `{ "entry": StoredAuditEntry }`
- `notch:hotkey_triggered` → `{ "actionId": NotchQuickActionId }`
- `notch:session_locked` → `{ "locked": true }` (refleja `WTS_SESSION_LOCK`)
- `notch:native_hover` → `{ "hovered": boolean }`
- `notch:native_cursor` → `{ "x": number, "y": number }` (`WindowCursorPos`)
- `notch:monitor_changed` → `{ "displayIndex": number, "activeMonitor": NativeMonitorInfo, "monitors": NativeMonitorInfo[] }` (`MonitorChangedPayload`)
- `notch:settings_window_opened` → `{ "initialTab": string \| null }` *(dirigido a ventana `main`)*
- `notch:settings_window_closed` → `{}` *(dirigido a ventana `main`)*

---

## 7. Dominios 6, 7 y 8 — Ventana (`window_*`), Datos (`data_cmds`), Hardware (`hw_*`) e IA (`ai_*`)

### 7.1 Ventana Overlay y Configuración (`window_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `window_set_hit_regions` | `{ "payload": { "rects": HitRect[], "fullCapture": boolean, "topRects"?: HitRect[] } }` | `{ "saved": true }` |
| `window_set_focusable` | `{ "focusable": boolean }` | `{ "saved": true }` |
| `window_get_cursor_pos` | `{}` | `{ "x": number, "y": number }` (`WindowCursorPos`) |
| `window_set_compact_idle_strip` | `{ "compact": boolean }` | `{ "saved": true }` |
| `window_reveal_main` | `{}` | `{ "saved": true }` |
| `window_set_cursor_gaze_enabled` | `{ "enabled": boolean }` | `{ "saved": true }` |
| `window_list_monitors` | `{}` | `NativeMonitorInfo[]` (`{ "index", "id", "name", "left", "top", "width", "height", "isPrimary", "scaleFactor" }`) |
| `window_set_monitor` | `{ "displayIndex": number }` | `{ "displayIndex": number, "activeMonitor": NativeMonitorInfo, "monitors": NativeMonitorInfo[] }` (`MonitorChangedPayload`, emite `notch:monitor_changed`) |
| `window_open_settings` | `{ "initialTab"?: string \| null, "triggerCalibration"?: boolean }` | `{ "saved": true }` *(crea o enfoca la ventana `settings` de `960×680`)* |
| `window_close_settings` | `{}` | `{ "saved": true }` *(destruye la ventana `settings` y emite `notch:settings_window_closed`)* |
| `window_settings_control` | `{ "action": "start_dragging" \| "minimize" \| "toggle_maximize" \| "close" }` | `{ "saved": true }` |
| `window_settings_relay` | `{ "target": "main" \| "settings", "eventName": "settings:*", "payload": unknown }` | `{ "saved": boolean }` *(`false` si `target === "settings"` y la ventana no existe)* |

**Eventos de Ventana Settings (`Rust → settings` y relevo entre ventanas vía `window_settings_relay`):**
- `settings:visibility` → `{ "visible": boolean }` *(Rust → `settings`)*
- `settings:focus_tab` → `{ "initialTab": string \| null, "triggerCalibration": boolean }` *(Rust → `settings`)*
- `settings:request_snapshot` → `{}` *(relevo `settings` → `main`)*
- `settings:snapshot` → `SettingsSnapshotPayload` *(relevo `main` → `settings`)*
- `settings:wallpaper_data` → `{ "customWallpaper": CustomWallpaperData \| null }` *(relevo `main` → `settings`)*
- `settings:mic_rms` → `{ "rms": number }` *(relevo `main` → `settings`)*
- `settings:action` → `SettingsBridgeAction` *(relevo `settings` → `main`)*
- `settings:action_result` → `{ "requestId": string, "value": boolean }` *(relevo `main` → `settings`)*

### 7.2 Datos SQLite y Notificaciones (`notes_*`, `shelf_*`, `todos_*`, `water_*`, `notifications_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `notes_list` | `{}` | `StoredNote[]` (`{ "noteId", "title", "body", "pinned", "updatedAtMs" }`) |
| `notes_upsert` | `{ "noteId": string, "title": string, "body": string, "pinned": boolean }` | `StoredNote[]` *(persiste en `luixiang.db` y difunde `notes_sync` a Android)* |
| `notes_delete` | `{ "noteId": string }` | `StoredNote[]` *(elimina de `luixiang.db` y difunde `notes_sync` a Android)* |
| `shelf_list` | `{}` | `StoredShelfItem[]` (`{ "itemId", "kind", "title", "refValue", "addedAtMs" }`) |
| `shelf_upsert` | `{ "itemId"?: string \| null, "kind": string, "title": string, "refValue": string }` | `StoredShelfItem` (`{ "itemId", "kind", "title", "refValue", "addedAtMs" }`) |
| `shelf_delete` | `{ "itemId": string }` | `{ "saved": true }` |
| `todos_list` | `{}` | `StoredTodo[]` (`{ "todoId", "text", "done", "createdAtMs" }`) |
| `todos_upsert` | `{ "todoId"?: string \| null, "text": string, "done": boolean }` | `StoredTodo` (`{ "todoId", "text", "done", "createdAtMs" }`) |
| `todos_delete` | `{ "todoId": string }` | `{ "saved": boolean }` *(`true` si existía la fila eliminada)* |
| `water_get_today` | `{}` | `StoredHydrationDay` (`{ "dateKey", "totalMl", "goalMl", "hourly": { "h", "ml" }[], "updatedAt" }`) |
| `water_add` | `{ "amountMl": number, "hourSlot"?: string \| null, "goalMl"?: number \| null }` | `StoredHydrationDay` *(poda automática > 90 días en `hydration_daily`)* |
| `water_reset` | `{ "goalMl"?: number \| null }` | `StoredHydrationDay` |
| `notifications_list` | `{ "limit"?: number }` *(por defecto `MAX_NOTIFICATIONS_ROWS`)* | `StoredNotification[]` (`{ "id", "source", "title", "message", "level", "copyText", "openTarget", "createdAtMs" }`) |
| `notifications_delete` | `{ "id": string }` | `{ "saved": true }` |
| `notifications_clear` | `{}` | `{ "saved": true }` |
| `notifications_open_target` | `{ "target": string }` | `{ "opened": boolean, "kind": "url" \| "file" \| "directory", "target": string }` (`OpenTargetData`, validado por `classify_and_validate_open_target`) |

### 7.3 Hardware, Audio, Portapapeles y Dictado (`hw_*`, `dictation_inject_text`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `hw_get_telemetry` | `{}` | `{ "cpuPercent": number, "ramUsedGb": number, "ramTotalGb": number, "ramPercent": number }` (`WindowsTelemetrySnapshot`) |
| `hw_set_stay_awake` | `{ "enabled": boolean, "durationMinutes"?: number \| null }` | `boolean` *(estado activo resultante; difunde `stay_awake` hacia Android)* |
| `hw_list_audio_sessions` | `{}` | `WasapiSessionDto[]` (`{ "id", "pid", "name", "channel", "volume", "muted", "accent", "glyph" }`) |
| `hw_set_audio_session` | `{ "sessionId": string, "volume"?: number \| null, "muted"?: boolean \| null }` | `{ "saved": true }` |
| `hw_get_now_playing` | `{}` | `GsmtcNowPlayingDto` (`{ "active", "title", "artist", "album", "sourceApp", "isPlaying", "positionSec", "durationSec", "artworkDataUrl"?, "artworkHash"?, "dominantColorHex"?, "volume", "isMuted", "lyrics", "lyricsStatus", "activeLyricIndex"? }`) |
| `hw_media_command` | `{ "command": "toggle_play" \| "next" \| "previous" \| "seek", "seekSeconds"?: number \| null }` | `boolean` |
| `hw_list_clipboard` | `{ "limit"?: number }` *(por defecto `40`)* | `StoredClipboardEntry[]` (`{ "entryId", "kind", "preview", "pinned", "capturedAtMs" }`) |
| `hw_clipboard_set_pinned` | `{ "entryId": string, "pinned": boolean }` | `{ "saved": boolean }` |
| `hw_clipboard_delete` | `{ "entryId": string }` | `{ "saved": boolean }` |
| `hw_list_brightness_monitors` | `{ "forceRefresh"?: boolean }` | `BrightnessMonitorDto[]` (`{ "id", "name", "deviceName", "isPrimary", "supported", "backend", "percent" }`) |
| `hw_get_brightness` | `{}` | `{ "percent": number, "supported": boolean, "backend": "wmi" \| "ddc_ci" \| "unsupported" }` (`DisplayBrightnessDto`) |
| `hw_set_brightness` | `{ "percent": number, "targetIds"?: string[] \| null }` | `DisplayBrightnessDto` *(emite `brightness:updated`)* |
| `hw_get_windows_wallpaper` | `{}` | `{ "path": string, "exists": boolean, "dataUrl": string \| null }` (`WindowsWallpaperDto`) |
| `hw_set_windows_wallpaper` | `{ "dataUrl": string, "name": string }` | `WindowsWallpaperDto` |
| `hw_get_autostart` | `{}` | `{ "enabled": boolean, "executablePath": string }` (`AutostartStatusDto`, `HKCU\...\Run`) |
| `hw_set_autostart` | `{ "enabled": boolean }` | `AutostartStatusDto` |
| `dictation_inject_text` | `{ "text": string, "keepClipboardBackup"?: boolean }` | `{ "injected": boolean, "method": "unicode" \| "paste_restore" \| "clipboard_only", "copiedToClipboard": boolean, "targetLabel": string \| null, "reason": string }` (`DictationInjectResult`) |

**Eventos Push (`Rust → UI`):**
- `audio:updated` → `WasapiSessionDto[]`
- `brightness:updated` → `DisplayBrightnessDto`
- `media:updated` → `GsmtcNowPlayingDto`
- `media:position` → `{ "positionSec": number, "durationSec": number, "activeLyricIndex"?: number }` (`MediaPositionTickDto`, ticker ligero consumido en `src/hooks/useMediaRuntime.ts`)
- `clipboard:entry_added` → `{ "entryId": string, "kind": "text" \| "link" \| "color" \| "code", "title": string, "preview": string, "sourceApp": "Windows", "capturedAtMs": number }` *(omite vista previa en texto plano mientras `protectClipboard` está bloqueado)*

### 7.4 Gemini IA Nativa en Rust (`ai_*`)

> Ejecuta Dictado SMART y Ask AI desde `ai_service.rs` leyendo la clave DPAPI `luixiang/gemini_api` (`Zeroizing<String>`, header `x-goog-api-key`) y redactando `AIza...` en errores.

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `ai_transcribe_audio` | `{ "base64Audio": string, "mimeType": string, "fileName"?: string \| null, "agentMode": string, "durationSec": number }` | `{ "text": string, "agentMode": string, "durationSec": number, "model": string }` (`AiTranscribeData`) |
| `ai_ask` | `{ "prompt": string, "agentMode": string, "profile"?: "fast" \| "balanced" \| null }` | `{ "answer": string, "model": string, "profile": "fast" \| "balanced", "latencyMs": number }` (`AiAskData`) |

---

## 8. Checklist de Verificación para el Agente Local

- [ ] Todos los comandos devuelven `{ ok, data | error }` con códigos de error tipados (sin strings ad-hoc ni panics).
- [ ] Ningún comando ni evento serializa claves API, Bearer tokens, contenido de portapapeles de gestores de contraseñas ni payloads de herramientas MCP.
- [ ] `agent_resolve_prompt` y `agent_reply` (desde Android) pasan por el mismo mutex/estado en `command_bus.rs` para garantizar resolución idempotente ("el primero que responde gana").
- [ ] `mcp_toggle_permission` valida en Rust la dependencia de `delete_clear_items` aunque el frontend haya sido modificado.
