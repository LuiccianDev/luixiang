# PERSISTENCE_AND_STORAGE.md — Local Persistence Schemas, SQLite, and Exclusions

Exact specification of where every piece of data lives on **Windows 10/11**, how it is safely serialized, what `.bak` backup rules apply when editing external files, and which data is **strictly prohibited** from being stored in plaintext.

---

## 1. Windows Storage Map

| Store | Exact Location on Windows | Allowed Content | Encryption / Protection |
| :--- | :--- | :--- | :--- |
| **User configuration** | `%APPDATA%\Luixiang\config.json` | Visual preferences, shortcuts, opt-in Android Bridge settings, the 13 MCP permissions, and paired device metadata (no secrets). | Atomic write (`config.json.tmp` → rename) + Windows user ACL. |
| **Local database** | `%LOCALAPPDATA%\Luixiang\luixiang.db` (SQLite · WAL mode) | Quick notes, tasks (`Todo`), Shelf items (`Shelf`), filtered clipboard history, and zero-payload audit ring buffer. | Current-user NTFS permissions + WAL (`PRAGMA journal_mode = WAL`). |
| **LAN TLS certificate** | `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.pem` | Self-signed certificate for Wi-Fi LAN (`wss://`) + `SHA-256` fingerprint. | Private key protected with DPAPI (`lan-bridge.key.dpapi`). |
| **Secret Vault** | Windows Credential Manager (`CRED_TYPE_GENERIC`) | `luixiang/gemini_api` and `luixiang/deskdeck_bridge_token`. | **Windows DPAPI** (`CryptProtectData`) + opt-in **Windows Hello**. |
| **MCP backups** | Next to the original client file (`*.bak`) | Unmodified copy taken before any `Connect` button injection. | Preserves the original client file permissions. |

---

## 2. Canonical Schema of `%APPDATA%\Luixiang\config.json`

Always includes `schemaVersion` for clean migrations across versions without losing preferences:

```json
{
  "schemaVersion": 2,
  "language": null,
  "shell": {
    "style": "notch",
    "theme": "oled",
    "scaleTier": 100,
    "sideNotchEdge": "right",
    "sideNotchEnabled": true,
    "sideDictationScale": 100,
    "highFrequencyMode": false,
    "musicBeatSync": true,
    "hiddenCarouselModules": ["camera"],
    "displayIndex": -1,
    "autoOpenOnAlert": true
  },
  "shortcuts": {
    "camera_voice": "Ctrl+K",
    "open_camera": "Alt+F",
    "toggle_expand": "Alt+N",
    "play_pause": "Alt+P",
    "start_dictation": "Alt+D",
    "toggle_clipboard": "Ctrl+Shift+V"
  },
  "vaultPolicy": {
    "requireWindowsHello": true,
    "askAiProfile": "fast"
  },
  "androidBridge": {
    "enabled": false,
    "autoStartWithNotch": false,
    "transport": "usb_adb",
    "port": 8765,
    "requireNotchConfirmForPowerAndKill": true,
    "capabilities": {
      "system_stats": true,
      "media_lyrics": true,
      "audio_mixer": true,
      "notes_sync": true,
      "stay_awake_pomodoro": true,
      "notch_controls": true,
      "agents_mirror": true
    },
    "pairedDevices": []
  },
  "mcpServer": {
    "enabled": false,
    "autoLaunchHelper": true,
    "requireApprovalOnSensitive": true,
    "mirrorApprovalsToAndroid": true,
    "autoDenyOnSessionLock": true,
    "approvalTimeoutSec": 120,
    "permissions": {
      "read_clipboard": false,
      "read_files_shelf": false,
      "read_calendar_todo_notes": false,
      "control_timers_awake": false,
      "show_notch_alerts": false,
      "control_media_audio": false,
      "change_notch_settings": false,
      "manage_plugins": false,
      "capture_ocr": false,
      "dev_ports_telemetry": false,
      "run_quick_actions": false,
      "create_items": false,
      "delete_clear_items": false
    },
    "connectedClients": {
      "claude_desktop": false,
      "claude_code": false,
      "cursor": false,
      "codex": false,
      "antigravity": false
    }
  },
  "ringConfig": {
    "ringCount": 2,
    "holdToRun": true
  },
  "audioInputDsp": {
    "echoCancellation": true,
    "noiseSuppression": true,
    "autoGainControl": true
  },
  "faceIdHelloConfig": {
    "protectClipboard": true,
    "confirmCriticalActions": true,
    "autoLockMinutes": 5
  }
}
```

> **Invariant on `config.json` load:** On startup and save, Rust calls `enforce_invariants()` to validate `language` (sanitized `'en'` | `'es'`), guarantee `delete_clear_items` is never active without a reading permission, and normalize `autoLockMinutes` (`0 | 2 | 5 | 15`) and `askAiProfile` (`'fast' | 'balanced'`). Legacy fields `ringConfig` and `shortcuts.open_ring` remain accepted during deserialization for backward compatibility even though the Action Ring UI was retired.

---

## 3. SQLite Schema (`%LOCALAPPDATA%\Luixiang\luixiang.db`)

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS notes (
  note_id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  body TEXT NOT NULL,
  pinned INTEGER NOT NULL DEFAULT 0,
  updated_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS todos (
  todo_id TEXT PRIMARY KEY,
  text TEXT NOT NULL,
  done INTEGER NOT NULL DEFAULT 0,
  created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS shelf_items (
  item_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,            -- 'file' | 'link' | 'text'
  title TEXT NOT NULL,
  ref_value TEXT NOT NULL,       -- local path or URL
  added_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS clipboard_history (
  entry_id TEXT PRIMARY KEY,
  kind TEXT NOT NULL,            -- 'text' | 'link' | 'hex' | 'code' | 'image_ref'
  preview TEXT NOT NULL,
  pinned INTEGER NOT NULL DEFAULT 0,
  captured_at_ms INTEGER NOT NULL
);

-- Strictly zero-payload audit log (0 bytes of arguments or responses)
CREATE TABLE IF NOT EXISTS connection_audit (
  id TEXT PRIMARY KEY,
  timestamp_utc_ms INTEGER NOT NULL,
  channel TEXT NOT NULL CHECK (channel IN ('mcp', 'android')),
  client_id TEXT NOT NULL,
  action_name TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('ok', 'denied', 'expired', 'blocked'))
);

CREATE TABLE IF NOT EXISTS notifications (
  id TEXT PRIMARY KEY,
  source TEXT NOT NULL,
  title TEXT NOT NULL,
  message TEXT NOT NULL,
  level TEXT NOT NULL,
  copy_text TEXT,
  open_target TEXT,
  created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS hydration_daily (
  date_key TEXT PRIMARY KEY,
  total_ml INTEGER NOT NULL DEFAULT 0,
  goal_ml INTEGER NOT NULL DEFAULT 1500,
  hourly_json TEXT NOT NULL DEFAULT '[]',
  updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_audit_time ON connection_audit(timestamp_utc_ms DESC);
```

### Retention Policy and Limits
- **`connection_audit`:** Max `500` most recent entries (automatic FIFO rotation on insert) plus a **Clear** button in the UI (`audit_clear`).
- **`clipboard_history`:** Max `100` unpinned entries. Before inserting, **always** check `is_clipboard_concealed(...)` and drop any password-manager item without touching disk.
- **`notifications`:** Max `50` recent alerts in the queue.
- **`hydration_daily`:** Keeps a local daily log (`YYYY-MM-DD`, base goal `1500 ml`) with automatic pruning of entries older than **90 days**.

For full security and encryption rules, see [`SECURITY_AND_VAULT.md`](./SECURITY_AND_VAULT.md).

---

## 4. `.bak` Backup Policy for External MCP Clients

When the user clicks **Connect** in **MCP & Agents**, `rust-windows` follows this atomic algorithm:

1. Locate the target file (`claude_desktop_config.json`, `mcp.json`, `config.toml`, or `mcp_config.json`).
2. If it exists, copy it verbatim to `<path>.bak` (or `<path>.<timestamp>.bak` if a `.bak` already exists) **before** modifying it.
3. Parse the existing JSON/TOML preserving all other user keys and MCP servers.
4. Inject or update only the `luixiang` entry (with `startup_timeout_sec = 30` and `tool_timeout_sec = 180` for Codex).
5. Write to `<path>.tmp` and atomically rename over `<path>`.
6. On disconnect (`connect: false`), remove only the `luixiang` entry without altering the rest of the file.

---

## 5. Red List — Data Prohibited in Plaintext or `localStorage`

- [ ] **Never** persist `GEMINI_API_KEY` or the DeskDeck Bearer token in `config.json`, SQLite, logs, or `localStorage`.
- [ ] **Never** store MCP call arguments or responses in `connection_audit` or log files.
- [ ] **Never** store clipboard items flagged with `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory`, or `org.nspasteboard.ConcealedType`.
- [ ] **Never** include the Bearer token inside the ephemeral 60 s QR code JSON.
