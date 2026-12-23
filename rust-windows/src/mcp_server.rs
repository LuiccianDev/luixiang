//! Opt-in 100% Local Model Context Protocol (MCP) Server & Agent Hooks Contract
//!
//! Architecture:
//! - Zero TCP ports: `luixiang-mcp.exe` communicates via `stdio` (JSON-RPC 2.0) with AI clients
//!   and relays privately to `luixiang.exe` over a Windows Named Pipe (`\\.\pipe\luixiang-mcp-<SID>`)
//!   protected by a user-SID-only DACL.
//! - Disabled by default (`enabled: false`): no Named Pipe is created until explicitly enabled.
//! - Dynamic tool discovery: `tools/list` returns ONLY tools whose granular permission is ON.
//! - Authenticode verification: parent process executable is verified with explicit script-runner warning.

use serde::{Deserialize, Serialize};
use serde_json::json;

pub const MCP_NAMED_PIPE_PREFIX: &str = r"\\.\pipe\luixiang-mcp-";
pub const MCP_STARTUP_TIMEOUT_SECS: u32 = 30;
pub const MCP_TOOL_TIMEOUT_SECS: u32 = 180;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpPermissionId {
    ReadClipboard,
    ReadFilesShelf,
    ReadCalendarTodoNotes,
    ControlTimersAwake,
    ShowNotchAlerts,
    ControlMediaAudio,
    ChangeNotchSettings,
    ManagePlugins,
    CaptureOcr,
    DevPortsTelemetry,
    RunQuickActions,
    CreateItems,
    DeleteClearItems,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpPermissionSet {
    pub read_clipboard: bool,
    pub read_files_shelf: bool,
    pub read_calendar_todo_notes: bool,
    pub control_timers_awake: bool,
    pub show_notch_alerts: bool,
    pub control_media_audio: bool,
    pub change_notch_settings: bool,
    pub manage_plugins: bool,
    pub capture_ocr: bool,
    pub dev_ports_telemetry: bool,
    pub run_quick_actions: bool,
    pub create_items: bool,
    pub delete_clear_items: bool,
}

impl Default for McpPermissionSet {
    fn default() -> Self {
        Self {
            read_clipboard: false,
            read_files_shelf: false,
            read_calendar_todo_notes: false,
            control_timers_awake: false,
            show_notch_alerts: false,
            control_media_audio: false,
            change_notch_settings: false,
            manage_plugins: false,
            capture_ocr: false,
            dev_ports_telemetry: false,
            run_quick_actions: false,
            create_items: false,
            delete_clear_items: false,
        }
    }
}

impl McpPermissionSet {
    pub fn has_any_read_permission(&self) -> bool {
        self.read_clipboard
            || self.read_files_shelf
            || self.read_calendar_todo_notes
            || self.dev_ports_telemetry
    }

    pub fn is_permission_enabled(&self, id: McpPermissionId) -> bool {
        match id {
            McpPermissionId::ReadClipboard => self.read_clipboard,
            McpPermissionId::ReadFilesShelf => self.read_files_shelf,
            McpPermissionId::ReadCalendarTodoNotes => self.read_calendar_todo_notes,
            McpPermissionId::ControlTimersAwake => self.control_timers_awake,
            McpPermissionId::ShowNotchAlerts => self.show_notch_alerts,
            McpPermissionId::ControlMediaAudio => self.control_media_audio,
            McpPermissionId::ChangeNotchSettings => self.change_notch_settings,
            McpPermissionId::ManagePlugins => self.manage_plugins,
            McpPermissionId::CaptureOcr => self.capture_ocr,
            McpPermissionId::DevPortsTelemetry => self.dev_ports_telemetry,
            McpPermissionId::RunQuickActions => self.run_quick_actions,
            McpPermissionId::CreateItems => self.create_items,
            McpPermissionId::DeleteClearItems => {
                self.delete_clear_items && self.has_any_read_permission()
            }
        }
    }

    /// Enforces that `delete_clear_items` can never remain active without a read permission.
    pub fn enforce_invariants(&mut self) {
        if self.delete_clear_items && !self.has_any_read_permission() {
            self.delete_clear_items = false;
        }
    }

    /// Returns only the MCP tool identifiers visible in `tools/list`.
    pub fn visible_tools(&self) -> Vec<&'static str> {
        let mut tools = Vec::new();
        if self.read_clipboard {
            tools.extend(["clipboard_search", "clipboard_recent"]);
        }
        if self.read_files_shelf {
            tools.extend(["shelf_list", "shelf_inspect"]);
        }
        if self.read_calendar_todo_notes {
            tools.extend(["agenda_list", "todo_list", "notes_read"]);
        }
        if self.control_timers_awake {
            tools.extend(["pomodoro_control", "stay_awake_set", "water_log"]);
        }
        if self.show_notch_alerts {
            tools.extend(["notch_notify", "notch_status_banner"]);
        }
        if self.control_media_audio {
            tools.extend(["media_control", "audio_mixer_set"]);
        }
        if self.change_notch_settings {
            tools.extend(["settings_get", "settings_patch"]);
        }
        if self.manage_plugins {
            tools.extend(["plugins_list", "plugins_toggle"]);
        }
        if self.capture_ocr {
            tools.push("screen_capture_ocr");
        }
        if self.dev_ports_telemetry {
            tools.extend(["telemetry_snapshot", "ai_quotas_read"]);
        }
        if self.run_quick_actions {
            tools.extend(["quick_action_run", "ring_preset_trigger"]);
        }
        if self.create_items {
            tools.extend(["todo_create", "notes_upsert", "shelf_add"]);
        }
        if self.delete_clear_items && self.has_any_read_permission() {
            tools.extend(["items_delete", "shelf_clear"]);
        }
        tools
    }
}

#[derive(Debug, Clone)]
pub struct McpToolDefinition {
    pub name: &'static str,
    pub permission: McpPermissionId,
    pub description: &'static str,
    pub input_schema: serde_json::Value,
    pub requires_notch_approval: bool,
    pub always_requires_approval: bool,
}

impl McpToolDefinition {
    pub fn requires_gate(&self, require_approval_on_sensitive: bool) -> bool {
        self.always_requires_approval
            || (require_approval_on_sensitive && self.requires_notch_approval)
    }

    pub fn to_mcp_wire_json(&self) -> serde_json::Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": self.input_schema,
        })
    }
}

fn tool_def(
    name: &'static str,
    permission: McpPermissionId,
    description: &'static str,
    input_schema: serde_json::Value,
    requires_notch_approval: bool,
    always_requires_approval: bool,
) -> McpToolDefinition {
    McpToolDefinition {
        name,
        permission,
        description,
        input_schema,
        requires_notch_approval,
        always_requires_approval,
    }
}

/// Complete catalog matching `McpPermissionSet::visible_tools()` 1:1.
pub fn all_tool_definitions() -> Vec<McpToolDefinition> {
    vec![
        // 1. read_clipboard
        tool_def(
            "clipboard_search",
            McpPermissionId::ReadClipboard,
            "Search non-concealed Windows clipboard history entries by substring.",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Case-insensitive search query." },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "clipboard_recent",
            McpPermissionId::ReadClipboard,
            "List recent non-concealed clipboard history entries (excludes password-manager concealed formats).",
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 20 }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 2. read_files_shelf
        tool_def(
            "shelf_list",
            McpPermissionId::ReadFilesShelf,
            "List items currently stored in the Notch File Tray (Shelf).",
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 50 }
                },
                "additionalProperties": false
            }),
            true,
            false,
        ),
        tool_def(
            "shelf_inspect",
            McpPermissionId::ReadFilesShelf,
            "Inspect metadata for a specific item stored in the Notch File Tray (Shelf).",
            json!({
                "type": "object",
                "properties": {
                    "item_id": { "type": "string", "description": "Shelf item identifier." }
                },
                "required": ["item_id"],
                "additionalProperties": false
            }),
            true,
            false,
        ),
        // 3. read_calendar_todo_notes
        tool_def(
            "agenda_list",
            McpPermissionId::ReadCalendarTodoNotes,
            "List upcoming local agenda items, open tasks, and pinned notes.",
            json!({
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 25 }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "todo_list",
            McpPermissionId::ReadCalendarTodoNotes,
            "List tasks stored in the local Luixiang SQLite todo table.",
            json!({
                "type": "object",
                "properties": {
                    "include_done": { "type": "boolean", "default": true }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "notes_read",
            McpPermissionId::ReadCalendarTodoNotes,
            "Read synced quick notes from the local Luixiang SQLite notes table.",
            json!({
                "type": "object",
                "properties": {
                    "note_id": { "type": "string" },
                    "query": { "type": "string" }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 4. control_timers_awake
        tool_def(
            "pomodoro_control",
            McpPermissionId::ControlTimersAwake,
            "Control the Notch Pomodoro focus timer (start, pause, resume, reset, stop).",
            json!({
                "type": "object",
                "properties": {
                    "command": { "type": "string", "enum": ["start", "pause", "resume", "reset", "stop"] },
                    "duration_minutes": { "type": "integer", "minimum": 1, "maximum": 180 }
                },
                "required": ["command"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "stay_awake_set",
            McpPermissionId::ControlTimersAwake,
            "Toggle Windows Stay Awake execution state (SetThreadExecutionState).",
            json!({
                "type": "object",
                "properties": {
                    "enabled": { "type": "boolean" },
                    "duration_minutes": { "type": "integer", "minimum": 1, "maximum": 480, "default": 60 }
                },
                "required": ["enabled"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "water_log",
            McpPermissionId::ControlTimersAwake,
            "Log hydration intake or reset today's hydration counter on the Notch.",
            json!({
                "type": "object",
                "properties": {
                    "amount_ml": { "type": "integer", "minimum": 50, "maximum": 2000, "default": 250 },
                    "reset": { "type": "boolean", "default": false }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 5. show_notch_alerts
        tool_def(
            "notch_notify",
            McpPermissionId::ShowNotchAlerts,
            "Display and persist a notification card in the Luixiang Notch.",
            json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "message": { "type": "string" },
                    "level": { "type": "string", "enum": ["info", "success", "warning", "error"], "default": "info" },
                    "source": { "type": "string" },
                    "copy": { "type": "string" },
                    "open_target": { "type": "string" },
                    "url": { "type": "string" }
                },
                "required": ["title", "message"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "notch_status_banner",
            McpPermissionId::ShowNotchAlerts,
            "Display or update a status banner pill inside the Luixiang Notch.",
            json!({
                "type": "object",
                "properties": {
                    "text": { "type": "string" },
                    "badge": { "type": "string" },
                    "duration_sec": { "type": "integer", "minimum": 1, "maximum": 120, "default": 10 }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 6. control_media_audio
        tool_def(
            "media_control",
            McpPermissionId::ControlMediaAudio,
            "Query Now Playing or dispatch a GSMTC media transport command.",
            json!({
                "type": "object",
                "properties": {
                    "command": { "type": "string", "enum": ["status", "toggle_play", "next", "previous", "seek"] },
                    "seek_seconds": { "type": "integer", "minimum": 0 }
                },
                "required": ["command"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "audio_mixer_set",
            McpPermissionId::ControlMediaAudio,
            "List active Windows WASAPI audio sessions or set volume/mute for master or pid-<pid>.",
            json!({
                "type": "object",
                "properties": {
                    "list_only": { "type": "boolean", "default": false },
                    "session_id": { "type": "string", "description": "'master' or 'pid-<pid>'" },
                    "volume": { "type": "integer", "minimum": 0, "maximum": 100 },
                    "muted": { "type": "boolean" }
                },
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 7. change_notch_settings
        tool_def(
            "settings_get",
            McpPermissionId::ChangeNotchSettings,
            "Read non-secret Notch UI and shortcut settings (never returns DPAPI secrets).",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "settings_patch",
            McpPermissionId::ChangeNotchSettings,
            "Patch safe visual Notch shell preferences (shell style, theme, scale, glow). Cannot alter vault, MCP permissions, or Android Bridge security.",
            json!({
                "type": "object",
                "properties": {
                    "patch": {
                        "type": "object",
                        "description": "Partial object containing safe `shell` keys or `askAiProfile`."
                    }
                },
                "required": ["patch"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 8. manage_plugins
        tool_def(
            "plugins_list",
            McpPermissionId::ManagePlugins,
            "List installed Luixiang Notch plugins and their current enabled state.",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            true,
            false,
        ),
        tool_def(
            "plugins_toggle",
            McpPermissionId::ManagePlugins,
            "Enable or disable an installed Luixiang Notch plugin.",
            json!({
                "type": "object",
                "properties": {
                    "plugin_id": { "type": "string" },
                    "enabled": { "type": "boolean" }
                },
                "required": ["plugin_id", "enabled"],
                "additionalProperties": false
            }),
            true,
            false,
        ),
        // 9. capture_ocr
        tool_def(
            "screen_capture_ocr",
            McpPermissionId::CaptureOcr,
            "Capture the primary Windows display and extract text using Windows Media OCR.",
            json!({
                "type": "object",
                "properties": {
                    "max_chars": { "type": "integer", "minimum": 64, "maximum": 32768, "default": 4096 }
                },
                "additionalProperties": false
            }),
            true,
            false,
        ),
        // 10. dev_ports_telemetry
        tool_def(
            "telemetry_snapshot",
            McpPermissionId::DevPortsTelemetry,
            "Sample live Windows CPU usage, RAM consumption, and Stay Awake status.",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "ai_quotas_read",
            McpPermissionId::DevPortsTelemetry,
            "Read DPAPI vault slot metadata and Ask-AI profile without accessing or returning raw secrets.",
            json!({
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 11. run_quick_actions
        tool_def(
            "quick_action_run",
            McpPermissionId::RunQuickActions,
            "Trigger one of the 6 registered Notch quick actions.",
            json!({
                "type": "object",
                "properties": {
                    "action_id": {
                        "type": "string",
                        "enum": [
                            "camera_voice",
                            "open_camera",
                            "toggle_expand",
                            "play_pause",
                            "start_dictation",
                            "toggle_clipboard"
                        ]
                    }
                },
                "required": ["action_id"],
                "additionalProperties": false
            }),
            true,
            false,
        ),
        tool_def(
            "ring_preset_trigger",
            McpPermissionId::RunQuickActions,
            "Trigger an Action Ring preset in the Notch.",
            json!({
                "type": "object",
                "properties": {
                    "preset_id": { "type": "string" },
                    "label": { "type": "string" }
                },
                "required": ["preset_id"],
                "additionalProperties": false
            }),
            true,
            false,
        ),
        // 12. create_items
        tool_def(
            "todo_create",
            McpPermissionId::CreateItems,
            "Create or update a task in the local Luixiang SQLite todo list.",
            json!({
                "type": "object",
                "properties": {
                    "text": { "type": "string" },
                    "todo_id": { "type": "string" },
                    "done": { "type": "boolean", "default": false }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "notes_upsert",
            McpPermissionId::CreateItems,
            "Create or update a note in the local Luixiang SQLite notes store.",
            json!({
                "type": "object",
                "properties": {
                    "note_id": { "type": "string" },
                    "title": { "type": "string" },
                    "body": { "type": "string" },
                    "pinned": { "type": "boolean", "default": false }
                },
                "required": ["title", "body"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        tool_def(
            "shelf_add",
            McpPermissionId::CreateItems,
            "Add a file path, URL, or text snippet to the Notch File Tray (Shelf).",
            json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["file", "link", "text"] },
                    "title": { "type": "string" },
                    "ref_value": { "type": "string" },
                    "item_id": { "type": "string" }
                },
                "required": ["kind", "title", "ref_value"],
                "additionalProperties": false
            }),
            false,
            false,
        ),
        // 13. delete_clear_items (ALWAYS requires Notch approval + at least 1 read permission)
        tool_def(
            "items_delete",
            McpPermissionId::DeleteClearItems,
            "Delete a todo, note, or shelf item by ID. Always requires Notch approval.",
            json!({
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["todo", "note", "shelf"] },
                    "id": { "type": "string" }
                },
                "required": ["kind", "id"],
                "additionalProperties": false
            }),
            true,
            true,
        ),
        tool_def(
            "shelf_clear",
            McpPermissionId::DeleteClearItems,
            "Clear all items from the Notch File Tray (Shelf). Always requires Notch approval.",
            json!({
                "type": "object",
                "properties": {
                    "confirm": { "type": "boolean", "default": true }
                },
                "additionalProperties": false
            }),
            true,
            true,
        ),
    ]
}

pub fn find_tool_definition(name: &str) -> Option<McpToolDefinition> {
    all_tool_definitions().into_iter().find(|t| t.name == name)
}

pub fn visible_tool_definitions(perms: &McpPermissionSet) -> Vec<McpToolDefinition> {
    let mut sanitized = perms.clone();
    sanitized.enforce_invariants();
    all_tool_definitions()
        .into_iter()
        .filter(|def| sanitized.is_permission_enabled(def.permission))
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub enabled: bool,
    pub require_approval_on_sensitive: bool,
    pub mirror_approvals_to_android: bool,
    pub auto_deny_on_session_lock: bool,
    pub permissions: McpPermissionSet,
}

impl Default for McpServerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            require_approval_on_sensitive: true,
            mirror_approvals_to_android: true,
            auto_deny_on_session_lock: true,
            permissions: McpPermissionSet::default(),
        }
    }
}

/// Detects script runners (`node.exe`, `python.exe`, `python3.12.exe`, `java.exe`, `pwsh.exe`,
/// `sh.exe`, `wscript.exe`, etc.) so the UI warns explicitly that authorizing them grants access
/// to any script they execute and blocks `AlwaysAllow` session caching.
pub fn is_script_runner_executable(path_or_name: &str) -> bool {
    let base = path_or_name
        .trim()
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let stem = base.strip_suffix(".exe").unwrap_or(&base);
    let stem = stem.strip_suffix(".cmd").unwrap_or(stem);
    let stem = stem.strip_suffix(".bat").unwrap_or(stem);
    matches!(
        stem,
        "node"
            | "python"
            | "python3"
            | "pythonw"
            | "py"
            | "pyw"
            | "uv"
            | "uvx"
            | "npx"
            | "pwsh"
            | "powershell"
            | "powershell_ise"
            | "cmd"
            | "wscript"
            | "cscript"
            | "mshta"
            | "wsl"
            | "dotnet"
            | "bash"
            | "sh"
            | "zsh"
            | "dash"
            | "fish"
            | "git-bash"
            | "java"
            | "javaw"
            | "ruby"
            | "perl"
            | "php"
            | "bun"
            | "deno"
            | "wt"
            | "conhost"
    ) || stem.starts_with("python3.")
        || stem.starts_with("python2.")
        || stem.starts_with("pythonw3.")
        || stem.starts_with("ruby")
        || stem.starts_with("perl")
        || stem.starts_with("php")
        || stem.starts_with("powershell")
        || stem.starts_with("pwsh")
}

/// Formats the per-user Windows Named Pipe path isolated via user-SID DACL.
pub fn build_user_named_pipe_path(user_sid: &str) -> String {
    format!("{}{}", MCP_NAMED_PIPE_PREFIX, user_sid.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_definitions_match_visible_tools_one_to_one_and_enforce_approval_flags() {
        let mut all = McpPermissionSet {
            read_clipboard: true,
            read_files_shelf: true,
            read_calendar_todo_notes: true,
            control_timers_awake: true,
            show_notch_alerts: true,
            control_media_audio: true,
            change_notch_settings: true,
            manage_plugins: true,
            capture_ocr: true,
            dev_ports_telemetry: true,
            run_quick_actions: true,
            create_items: true,
            delete_clear_items: true,
        };
        all.enforce_invariants();

        let visible_names = all.visible_tools();
        let defs = visible_tool_definitions(&all);
        let def_names: Vec<&'static str> = defs.iter().map(|d| d.name).collect();
        assert_eq!(def_names, visible_names);

        // Delete tools ALWAYS require approval even when require_approval_on_sensitive == false
        for tool in ["items_delete", "shelf_clear"] {
            let def = find_tool_definition(tool).expect(tool);
            assert!(def.always_requires_approval);
            assert!(def.requires_gate(false));
            assert!(def.requires_gate(true));
        }

        // Sensitive tools respect require_approval_on_sensitive
        for tool in [
            "shelf_list",
            "shelf_inspect",
            "plugins_list",
            "plugins_toggle",
            "screen_capture_ocr",
            "quick_action_run",
            "ring_preset_trigger",
        ] {
            let def = find_tool_definition(tool).expect(tool);
            assert!(!def.always_requires_approval);
            assert!(def.requires_notch_approval);
            assert!(def.requires_gate(true));
            assert!(!def.requires_gate(false));
        }

        // Non-sensitive tools do not require gate
        for tool in ["clipboard_recent", "todo_list", "telemetry_snapshot", "todo_create"] {
            let def = find_tool_definition(tool).expect(tool);
            assert!(!def.requires_gate(true));
        }
    }

    #[test]
    fn script_runner_detection_flags_node_and_python_executables() {
        assert!(is_script_runner_executable(r"C:\Program Files\nodejs\node.exe"));
        assert!(is_script_runner_executable(r"C:\Python312\python.exe"));
        assert!(is_script_runner_executable("pwsh.exe"));
        assert!(!is_script_runner_executable(r"C:\Users\dev\AppData\Local\Programs\cursor\Cursor.exe"));
    }

    #[test]
    fn script_runner_detection_flags_windows_script_hosts_and_interpreters() {
        for exe in [
            r"C:\Windows\System32\wscript.exe",
            r"C:\Windows\System32\cscript.exe",
            r"C:\Windows\System32\mshta.exe",
            r"C:\Windows\System32\wsl.exe",
            r"C:\Python312\pythonw.exe",
            r"C:\Windows\py.exe",
            r"C:\Users\dev\.cargo\bin\uv.exe",
            r"C:\Program Files\dotnet\dotnet.exe",
            r"C:\Program Files\Git\bin\bash.exe",
            "wscript.exe",
            "cscript.exe",
            "mshta.exe",
            "wsl.exe",
            "pythonw.exe",
            "py.exe",
            "uv.exe",
            "uvx.exe",
            "npx.cmd",
            "dotnet.exe",
            "bash.exe",
            "sh.exe",
            "zsh.exe",
            "python3.12.exe",
            "java.exe",
            "javaw.exe",
            "powershell_ise.exe",
            "ruby.exe",
            "perl.exe",
            "php.exe",
        ] {
            assert!(
                is_script_runner_executable(exe),
                "Expected script runner to be flagged: {exe}"
            );
        }

        for desktop_app in [
            r"C:\Users\dev\AppData\Local\Programs\Claude\Claude.exe",
            r"C:\Program Files\Luixiang\luixiang.exe",
        ] {
            assert!(
                !is_script_runner_executable(desktop_app),
                "Expected desktop app not to be flagged as script runner: {desktop_app}"
            );
        }
    }
}
