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

> **Invariante Zero-Secrets:** Ningún comando `vault_*` acepta ni devuelve una clave API cruda hacia el WebView.

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `vault_status` | `{ "target": "luixiang/gemini_api" }` | `{ "target": "luixiang/gemini_api", "state": "linked" \| "pending" \| "revoked", "storage": "windows_dpapi", "helloProtected": true, "updatedAtIso": "2026-12-13T13:00:00Z" }` |
| `vault_prompt_store` | `{ "target": "luixiang/gemini_api", "requireWindowsHello": true }` | Abre `CredUIPromptForWindowsCredentialsW` fuera del WebView y devuelve `{ "state": "linked", "updatedAtIso": "..." }` |
| `vault_verify_gemini` | `{ "target": "luixiang/gemini_api", "model": "gemini-3.5-transcribe" }` | `{ "reachable": true, "latencyMs": 142, "model": "gemini-3.5-transcribe", "message": "OK" }` |
| `vault_revoke` | `{ "target": "luixiang/gemini_api", "requireWindowsHello": true }` | `{ "state": "revoked" }` |
| `vault_hello_availability` | `{}` | `{ "available": boolean, "status": string }` |
| `vault_hello_verify` | `{ "reason": string }` | `{ "verified": boolean, "status": string }` (fail-closed) |

---

## 3. Dominio 2 — Android Companion Bridge (`bridge_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `bridge_get_state` | `{}` | `{ "config": AndroidBridgeConfig, "listening": false, "activeClients": 0, "qrSession": QrPairingSession \| null, "bluetooth"?: BluetoothAdapterStatusDto }` |
| `bridge_update_config` | `{ "patch": Partial<AndroidBridgeConfig> }` | `{ "config": AndroidBridgeConfig, "listening": true }` |
| `bridge_toggle_capability` | `{ "capabilityId": AndroidSyncCapabilityId, "enabled": true }` | `{ "capabilities": Record<AndroidSyncCapabilityId, boolean> }` |
| `bridge_rotate_qr` | `{}` | `{ "sessionId": "pair-1042", "hostHint": "192.168.1.42", "port": 8765, "fingerprintSha256": "9E:4A:...", "vaultSlot": "luixiang/deskdeck_bridge_token", "remainingSec": 60, "expired": false }` |
| `bridge_firewall_status` | `{}` | `{ "ruleFound": boolean, "privateOnly": boolean, "port": number, "commandPreview": string }` |
| `bridge_revoke_device` | `{ "deviceId": "dev-pixel-9" }` | `{ "pairedDevices": PairedAndroidDevice[] }` |
| `bridge_sync_pomodoro_state` | `{ "isRunning": boolean, "remainingSeconds": number, "totalSeconds": number, "modeLabel": string }` | Emite estado de Pomodoro hacia DeskDeck conectado |

**Eventos Push (`Rust → UI`):**
- `bridge:status_changed` → `{ "listening": boolean, "transport": "usb_adb" \| "wifi_wss" \| "bluetooth_rfcomm", "activeClients": number }`
- `bridge:device_paired` → `{ "device": PairedAndroidDevice }`
- `bridge:device_presence` → `{ "deviceId": string, "connected": boolean, "batteryPercent"?: number, "isCharging"?: boolean }`
- `bridge:shelf_push` → `{ "itemId": string, "kind": string, "title": string, "content": string, "addedAtMs": number }`

---

## 4. Dominio 3 — Servidor MCP Local y 13 Permisos (`mcp_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `mcp_get_state` | `{}` | `{ "config": McpServerConfig, "pipePath": "\\\\.\\pipe\\luixiang-mcp-S-1-5-21-...", "visibleTools": string[] }` |
| `mcp_update_config` | `{ "patch": Partial<McpServerConfig> }` | `{ "config": McpServerConfig, "visibleTools": string[] }` |
| `mcp_toggle_permission` | `{ "permissionId": McpPermissionId }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[], "blockedReason": string \| null, "autoDisabled": McpPermissionId[] }` |
| `mcp_apply_preset` | `{ "presetId": "read_only" \| "productivity" \| "revoke_all" }` | `{ "permissions": Record<McpPermissionId, boolean>, "visibleTools": string[] }` |
| `mcp_connect_client` | `{ "clientId": "claude_desktop" \| "claude_code" \| "cursor" \| "codex" \| "antigravity", "connect": true }` | `{ "clientId": "...", "connected": true, "configPath": "...", "backupPath": "...bak" }` |

> **Efecto colateral obligatorio:** `mcp_toggle_permission`, `mcp_apply_preset` y `mcp_update_config` deben emitir `notifications/tools/list_changed` sobre el Named Pipe hacia todos los procesos `luixiang-mcp.exe` activos.

---

## 5. Dominio 4 — Puerta de Aprobación del Notch (`agent_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `agent_get_pending` | `{}` | `{ "prompt": AgentPromptRequest \| null }` |
| `agent_resolve_prompt` | `{ "requestId": "claude-1a2b", "decision": "allow" \| "always_allow" \| "deny" \| "choice", "choiceLabel": string \| null }` | `{ "requestId": "claude-1a2b", "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" }` |

**Eventos Push (`Rust → UI`):**
- `agent:prompt_opened` → `{ "prompt": AgentPromptRequest }` (expande el Notch a la vista `agents` y suena feedback SFX)
- `agent:prompt_tick` → `{ "requestId": string, "remainingSec": number }` (cuenta regresiva `120 → 0`)
- `agent:prompt_resolved` → `{ "requestId": string, "resolution": "allowed" \| "always_allowed" \| "denied" \| "choice_selected" \| "expired" \| "locked_out", "resolvedBy": "notch" \| "android" \| "system" }`

---

## 6. Dominio 5 — Auditoría Zero-Payload (`audit_*`) y Estado del Notch (`notch_*`)

| Comando | Entrada (`payload`) | Salida (`data`) |
| :--- | :--- | :--- |
| `audit_list` | `{ "channel": "all" \| "mcp" \| "android", "outcome": "all" \| "ok" \| "denied" \| "expired" \| "blocked", "limit": 200 }` | `{ "entries": ConnectionAuditEntry[] }` (siempre `payloadStored: false`) |
| `audit_record` | `{ "channel": "mcp" \| "android", "client": string, "action": string, "outcome": AuditOutcome }` | Registra entrada de metadatos (0 bytes de payload) |
| `audit_clear` | `{}` | `{ "cleared": true }` |
| `notch_get_settings` | `{}` | Objeto `AppPersistedSettings` completo (sin secretos, `schemaVersion: 2`, `language?: 'en' \| 'es'`) |
| `notch_patch_settings` | `{ "patch": Partial<AppPersistedSettings> }` | `{ "saved": true }` (exige Windows Hello al desactivar `vaultPolicy.requireWindowsHello` y actualiza menú del System Tray si cambia `language`) |
| `notch_sync_hotkeys` | `{ "shortcuts": Record<NotchQuickActionId, string> }` | `{ "registered": string[], "failed": string[] }` |

**Eventos Push (`Rust → UI`):**
- `audit:entry_appended` → `{ "entry": ConnectionAuditEntry }`
- `notch:hotkey_triggered` → `{ "actionId": NotchQuickActionId }`
- `notch:session_locked` → `{ "locked": true }` (refleja `WTS_SESSION_LOCK`)

---

## 7. Dominios 6, 7 y 8 — Ventana (`window_*`), Datos (`data_cmds`), Hardware (`hw_*`) e IA (`ai_*`)

| Dominio | Comandos | Propósito principal |
| :--- | :--- | :--- |
| **Ventana Overlay y Settings** | `window_set_hit_regions`, `window_set_focusable`, `window_get_cursor_pos`, `window_set_compact_idle_strip`, `window_reveal_main`, `window_set_cursor_gaze_enabled`, `window_list_monitors`, `window_set_monitor`, `window_open_settings`, `window_close_settings`, `window_settings_control`, `window_settings_relay` | Click-through 60 Hz, foco condicional (`camera`/`ai`/`todo`/portapapeles), compactación en reposo, selección de monitor y ciclo bajo demanda de `settings` (`960×680`). |
| **Datos SQLite y Notificaciones** | `notes_*`, `shelf_*`, `todos_*`, `water_get_today`, `water_add`, `water_reset`, `notifications_list`, `notifications_delete`, `notifications_clear`, `notifications_open_target` | CRUD en `luixiang.db`, hidratación diaria (`hydration_daily` con poda > 90 días) y apertura segura validada por `classify_and_validate_open_target`. |
| **Hardware, Audio y Portapapeles** | `hw_get_telemetry`, `hw_set_stay_awake`, `hw_list_audio_sessions`, `hw_set_audio_session`, `hw_get_now_playing`, `hw_media_command`, `hw_list_clipboard`, `hw_clipboard_set_pinned`, `hw_clipboard_delete`, `hw_list_brightness_monitors`, `hw_get_brightness`, `hw_set_brightness`, `hw_get_windows_wallpaper`, `hw_set_windows_wallpaper`, `hw_get_autostart`, `hw_set_autostart`, `dictation_inject_text` | Telemetría Win32, Stay Awake, sesiones WASAPI, GSMTC Now Playing, portapapeles filtrado, brillo WMI, fondo de pantalla, inicio en `HKCU\...\Run` e inyección de dictado. |
| **Gemini IA Nativa en Rust** | `ai_transcribe_audio`, `ai_ask` | Ejecuta Dictado SMART y Ask AI desde `ai_service.rs` leyendo la clave DPAPI `luixiang/gemini_api` (`Zeroizing<String>`, header `x-goog-api-key`) y redactando `AIza...` en errores. |

---

## 8. Checklist de Verificación para el Agente Local

- [ ] Todos los comandos devuelven `{ ok, data | error }` con códigos de error tipados (sin strings ad-hoc ni panics).
- [ ] Ningún comando ni evento serializa claves API, Bearer tokens, contenido de portapapeles de gestores de contraseñas ni payloads de herramientas MCP.
- [ ] `agent_resolve_prompt` y `agent_reply` (desde Android) pasan por el mismo mutex/estado en `command_bus.rs` para garantizar resolución idempotente ("el primero que responde gana").
- [ ] `mcp_toggle_permission` valida en Rust la dependencia de `delete_clear_items` aunque el frontend haya sido modificado.
