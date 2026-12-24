# MCP_AND_AGENTS.md — 100% Local MCP Server, 13 Permissions, and Agent Cards

Complete specification of the local **Model Context Protocol (MCP)** server in **Luixiang Desktop Notch Studio**, its granular permission catalog, the 5 supported clients, and the interactive approval flow across the Notch and DeskDeck Android.

---

## 1. Local Transport Architecture (Zero Network Ports)

```text
AI Client (Claude Code / Codex / Cursor / Claude Desktop / Antigravity)
   │  JSON-RPC 2.0 over stdio (stdin / stdout)
   ▼
luixiang-mcp.exe  (lightweight helper, recommended timeouts: 30 s startup / 180 s tool)
   │  Private Windows Named Pipe with per-user DACL:
   │  \\.\pipe\luixiang-mcp-<USER_SID>
   ▼
luixiang.exe      (evaluates 13 permissions → Notch gate 120 s → executes → 0 B audit)
```

- **Off by default (`enabled: false`):** the Named Pipe is not created until the user enables **Enable local MCP server** in **Settings › Connections › MCP & Agents**.
- **Bounded concurrency and per-session cancellation:** the Named Pipe server (`pipe_transport.rs`) caps concurrent connections via `Semaphore(16)` and propagates immediate per-session cancellation (`disconnect_tx`/`disconnect_rx`).
- **Dynamic discovery (`tools/list`):** only tools whose toggles are enabled are exposed to the AI client. Every toggle change emits `notifications/tools/list_changed` without requiring a client restart. Disabling a permission also clears the `AlwaysAllow` cache (`clear_always_allowed()`).

---

## 2. Full Catalog: 13 Granular Permissions (4 Categories · 28 Tools)

All toggles start disabled (`OFF`) under least privilege.

### Category 1 — Reading & Inspection (4 permissions)
| Permission ID | UI Title | Exposed MCP Tools | 120 s Notch Gate |
| :--- | :--- | :--- | :--- |
| `read_clipboard` | Read clipboard history | `clipboard_search`, `clipboard_recent` | No (excludes passwords; requires `HelloUnlockLease` and unlocked session) |
| `read_files_shelf` | Read files in Shelf | `shelf_list`, `shelf_inspect` | **Yes** |
| `read_calendar_todo_notes` | Read agenda, todos, and notes | `agenda_list`, `todo_list`, `notes_read` | No |
| `dev_ports_telemetry` | Query system telemetry | `telemetry_snapshot`, `ai_quotas_read` | No |

### Category 2 — Environment Control (4 permissions)
| Permission ID | UI Title | Exposed MCP Tools | 120 s Notch Gate |
| :--- | :--- | :--- | :--- |
| `control_timers_awake` | Control Pomodoro, hydration, and Stay Awake | `pomodoro_control`, `stay_awake_set`, `water_log` | No |
| `show_notch_alerts` | Show alerts in the Notch | `notch_notify`, `notch_status_banner` | No |
| `control_media_audio` | Control media and WASAPI mixer | `media_control`, `audio_mixer_set` | No |
| `change_notch_settings` | Read and adjust Notch preferences | `settings_get`, `settings_patch` | No (no vault access) |

### Category 3 — Automation & Capture (3 permissions)
| Permission ID | UI Title | Exposed MCP Tools | 120 s Notch Gate |
| :--- | :--- | :--- | :--- |
| `manage_plugins` | Browse and manage plugins | `plugins_list`, `plugins_toggle` | **Yes** |
| `capture_ocr` | Capture screen and extract text (OCR) | `screen_capture_ocr` | **Yes** |
| `run_quick_actions` | Run Notch quick actions | `quick_action_run`, `ring_preset_trigger` *(legacy)* | **Yes** |

### Category 4 — Writing & Critical Actions (2 permissions)
| Permission ID | UI Title | Exposed MCP Tools | Special Rule |
| :--- | :--- | :--- | :--- |
| `create_items` | Create notes, todos, and add to File Tray | `todo_create`, `notes_upsert`, `shelf_add` | Non-destructive |
| `delete_clear_items` | Delete items or clear File Tray | `items_delete`, `shelf_clear` | **Yes (always)** + requires at least 1 **Reading** permission enabled |

---

## 3. Quick Presets Available in UI

| Preset | Enabled Permissions | Recommended Use |
| :--- | :--- | :--- |
| **Read only** (`read_only`) | All 4 *Reading & Inspection* permissions (`read_clipboard`, `read_files_shelf`, `read_calendar_todo_notes`, `dev_ports_telemetry`) | Query desktop context without allowing changes. |
| **Productivity** (`productivity`) | All 4 *Reading* permissions + `control_timers_awake`, `show_notch_alerts`, `control_media_audio`, and `create_items` (8 permissions) | Assisted daily workflow with alerts, Pomodoro, notes, and safe reads. |
| **Revoke all** (`revoke_all`) | 0 active permissions (`0` visible tools) | Immediate closure of the MCP surface. |

---

## 4. Supported Clients and Quick Connect (`Connect`)

The **Quick client connect (Connect)** section writes the exact configuration with an automatic `.bak` backup and recommended timeouts (`startup_timeout_sec = 30`, `tool_timeout_sec = 180`):

| Client | Windows Path / Registration Command | Hooks Support |
| :--- | :--- | :--- |
| **Claude Desktop** | `%APPDATA%\Claude\claude_desktop_config.json` | No |
| **Claude Code** | `%USERPROFILE%\.claude.json` (CLI: `claude mcp add --scope user luixiang -- "<path>\luixiang-mcp.exe" --stdio`) | **Yes** |
| **Cursor** | `%USERPROFILE%\.cursor\mcp.json` | **Yes** |
| **Codex** | `%USERPROFILE%\.codex\config.toml` (`startup_timeout_sec = 30`, `tool_timeout_sec = 180`) | **Yes** |
| **Antigravity** | `%USERPROFILE%\.gemini\antigravity\mcp_config.json` | **Yes** |

---

## 5. Interactive Notch Cards and Android Mirror (`AgentApprovalCard.tsx`)

When an agent requests a sensitive action or asks a multiple-choice question:

1. **Permission Mode (`kind: "permission"`):** displays the client, Authenticode signature status (or an amber warning if the parent is a *script runner* — detects interpreters such as `node`, `python3.*`, `java`, `sh`, `zsh`, `pwsh`, `powershell_ise`, `ruby`, `perl`, `php`, `uvx`, `npx`, `wt`, `conhost`, etc.), command preview, tabular **120 s** countdown, and **Deny** / **Allow** / **Always allow** actions. After the approval wait completes, the runtime re-verifies that the permission is still active before executing the tool.
2. **Multiple-Choice Mode (`kind: "choice"`):** renders direct selection buttons (Codex style) that return `choiceLabel` to the agent.
3. **DeskDeck Android Mirror:** when both **Mirror approvals to DeskDeck Android** and **Android Bridge** are enabled, the card appears on both devices. Replying on either one automatically closes the other via `agent_prompt_resolved`.
4. **Automatic lock-out:** on `WTS_SESSION_LOCK`, all pending requests transition to `locked_out` and are logged in the **Activity (Zero-payload audit)** table, filterable by channel (`All`, `MCP`, `Android`) and outcome (`Allowed`, `Denied`, `Expired`, `Blocked`).
5. **UI and settings tool validations:** `notch_notify` rejects disallowed schemes other than drive paths (`has_explicit_non_drive_scheme`), and `settings_patch` validates closed allowlists for `shell.style`, `theme`, and `side_notch_edge`.
