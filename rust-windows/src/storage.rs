//! Local Windows Persistence: Atomic `%APPDATA%\Luixiang\config.json` & SQLite WAL (`luixiang.db`)
//!
//! Security & privacy guarantees:
//! - Zero secrets in `config.json` or SQLite (API keys & Bearer tokens live exclusively in DPAPI vault).
//! - Atomic replacement via temporary file + `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`.
//! - Enforces `McpPermissionSet::enforce_invariants()` on every load and save.
//! - Rejects password-manager clipboard formats (`CONCEALED_CLIPBOARD_FORMATS`) before touching SQLite.
//! - Zero-payload `connection_audit` table (0 bytes of arguments/responses), FIFO capped at 500 rows.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::android_bridge::{AndroidTransportMode, DESKDECK_DEFAULT_PORT};
use crate::command_bus::{is_clipboard_concealed, AuditOutcome, CommandChannel, APPROVAL_TIMEOUT_SECS};
use crate::hotkeys::QuickActionShortcutMap;
use crate::mcp_server::McpPermissionSet;

pub const CONFIG_SCHEMA_VERSION: u32 = 2;
pub const MAX_AUDIT_ROWS: usize = 500;
pub const MAX_UNPINNED_CLIPBOARD_ROWS: usize = 100;
pub const MAX_NOTIFICATIONS_ROWS: usize = 50;

#[derive(Debug, Clone)]
pub struct StoragePaths {
    pub config_file: PathBuf,
    pub sqlite_file: PathBuf,
    pub certs_dir: PathBuf,
}

impl StoragePaths {
    pub fn resolve_default() -> Result<Self, String> {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| "APPDATA environment variable is not available".to_string())?;
        let local_appdata = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| appdata.clone());

        Ok(Self {
            config_file: appdata.join("Luixiang").join("config.json"),
            sqlite_file: local_appdata.join("Luixiang").join("luixiang.db"),
            certs_dir: local_appdata.join("Luixiang").join("certs"),
        })
    }

    pub fn in_directory(base: &Path) -> Self {
        Self {
            config_file: base.join("config.json"),
            sqlite_file: base.join("luixiang.db"),
            certs_dir: base.join("certs"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedShellConfig {
    pub style: String,
    pub theme: String,
    pub scale_tier: u32,
    pub side_notch_edge: String,
    #[serde(default = "default_side_notch_enabled")]
    pub side_notch_enabled: bool,
    pub side_dictation_scale: u32,
    pub high_frequency_mode: bool,
    pub music_beat_sync: bool,
    #[serde(default)]
    pub brightness_target_ids: Option<Vec<String>>,
    #[serde(default = "default_hidden_carousel_modules")]
    pub hidden_carousel_modules: Vec<String>,
    #[serde(default = "default_display_index")]
    pub display_index: i32,
    #[serde(default = "default_auto_open_on_alert")]
    pub auto_open_on_alert: bool,
}

fn default_side_notch_enabled() -> bool {
    true
}

fn default_hidden_carousel_modules() -> Vec<String> {
    vec!["camera".to_string()]
}

fn default_display_index() -> i32 {
    -1
}

fn default_auto_open_on_alert() -> bool {
    true
}

impl Default for PersistedShellConfig {
    fn default() -> Self {
        Self {
            style: "notch".to_string(),
            theme: "oled".to_string(),
            scale_tier: 100,
            side_notch_edge: "right".to_string(),
            side_notch_enabled: default_side_notch_enabled(),
            side_dictation_scale: 100,
            high_frequency_mode: false,
            music_beat_sync: true,
            brightness_target_ids: None,
            hidden_carousel_modules: default_hidden_carousel_modules(),
            display_index: default_display_index(),
            auto_open_on_alert: default_auto_open_on_alert(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct VaultPolicyConfig {
    pub require_windows_hello: bool,
    pub ask_ai_profile: String,
}

impl Default for VaultPolicyConfig {
    fn default() -> Self {
        Self {
            require_windows_hello: true,
            ask_ai_profile: "fast".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedAndroidDeviceRecord {
    pub id: String,
    pub name: String,
    pub model: String,
    pub transport: AndroidTransportMode,
    pub protocol_version: String,
    pub last_seen_iso: String,
    pub fingerprint_prefix: Option<String>,
    /// Keyed HMAC-SHA256 hex digest of the device's unique Bearer token.
    /// Never stores a plaintext token and is stripped before crossing WebView IPC.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_created_at_iso: Option<String>,
}

impl PairedAndroidDeviceRecord {
    /// Returns a copy safe to expose to the WebView over IPC or Tauri events.
    pub fn without_token_hash(&self) -> Self {
        let mut copy = self.clone();
        copy.token_hash = None;
        copy
    }
}

fn default_lan_host_hint() -> String {
    "192.168.1.42".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedAndroidBridgeConfig {
    pub enabled: bool,
    pub auto_start_with_notch: bool,
    pub transport: AndroidTransportMode,
    pub port: u16,
    #[serde(default = "default_lan_host_hint")]
    pub lan_host_hint: String,
    pub require_notch_confirm_for_power_and_kill: bool,
    pub capabilities: BTreeMap<String, bool>,
    pub paired_devices: Vec<PairedAndroidDeviceRecord>,
}

impl PersistedAndroidBridgeConfig {
    /// Returns a copy of the bridge configuration with per-device token hashes removed
    /// so credential verifiers never cross into the WebView IPC layer.
    pub fn sanitized_for_ipc(&self) -> Self {
        let mut copy = self.clone();
        copy.paired_devices = copy
            .paired_devices
            .iter()
            .map(PairedAndroidDeviceRecord::without_token_hash)
            .collect();
        copy
    }
}

impl Default for PersistedAndroidBridgeConfig {
    fn default() -> Self {
        let mut capabilities = BTreeMap::new();
        for cap in [
            "system_stats",
            "media_lyrics",
            "audio_mixer",
            "notes_sync",
            "stay_awake_pomodoro",
            "notch_controls",
            "agents_mirror",
        ] {
            capabilities.insert(cap.to_string(), true);
        }

        Self {
            enabled: false,
            auto_start_with_notch: false,
            transport: AndroidTransportMode::UsbAdbLoopback,
            port: DESKDECK_DEFAULT_PORT,
            lan_host_hint: default_lan_host_hint(),
            require_notch_confirm_for_power_and_kill: true,
            capabilities,
            paired_devices: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedMcpServerConfig {
    pub enabled: bool,
    pub auto_launch_helper: bool,
    pub require_approval_on_sensitive: bool,
    pub mirror_approvals_to_android: bool,
    pub auto_deny_on_session_lock: bool,
    pub approval_timeout_sec: u32,
    pub permissions: McpPermissionSet,
    pub connected_clients: BTreeMap<String, bool>,
}

impl Default for PersistedMcpServerConfig {
    fn default() -> Self {
        let mut connected_clients = BTreeMap::new();
        for client in [
            "claude_desktop",
            "claude_code",
            "cursor",
            "codex",
            "antigravity",
        ] {
            connected_clients.insert(client.to_string(), false);
        }

        Self {
            enabled: false,
            auto_launch_helper: true,
            require_approval_on_sensitive: true,
            mirror_approvals_to_android: true,
            auto_deny_on_session_lock: true,
            approval_timeout_sec: APPROVAL_TIMEOUT_SECS,
            permissions: McpPermissionSet::default(),
            connected_clients,
        }
    }
}

/// Canonical `%APPDATA%\Luixiang\config.json` document (strictly zero secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedActionRingConfig {
    pub ring_count: u8,
    pub hold_to_run: bool,
    pub open_under_pointer: bool,
    pub ring2_actions: Vec<String>,
    pub ring3_actions: Vec<String>,
}

impl Default for PersistedActionRingConfig {
    fn default() -> Self {
        Self {
            ring_count: 2,
            hold_to_run: true,
            open_under_pointer: true,
            ring2_actions: vec![
                "element_capture".to_string(),
                "window_snap".to_string(),
                "voice_transcribe".to_string(),
                "face_camera".to_string(),
                "stay_awake".to_string(),
                "color_picker".to_string(),
            ],
            ring3_actions: vec![
                "upload_file".to_string(),
                "full_capture".to_string(),
                "clipboard_history".to_string(),
                "ask_ai".to_string(),
                "open_tray".to_string(),
                "low_power".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedAudioInputDspConfig {
    pub echo_cancellation: bool,
    pub noise_suppression: bool,
    pub auto_gain_control: bool,
}

impl Default for PersistedAudioInputDspConfig {
    fn default() -> Self {
        Self {
            echo_cancellation: true,
            noise_suppression: true,
            auto_gain_control: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedFaceIdHelloConfig {
    pub protect_clipboard: bool,
    pub confirm_critical_actions: bool,
    pub auto_lock_minutes: u32,
}

impl Default for PersistedFaceIdHelloConfig {
    fn default() -> Self {
        Self {
            protect_clipboard: true,
            confirm_critical_actions: true,
            auto_lock_minutes: 5,
        }
    }
}

/// Canonical `%APPDATA%\Luixiang\config.json` document (strictly zero secrets).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppPersistedSettings {
    pub schema_version: u32,
    #[serde(default)]
    pub language: Option<String>,
    pub shell: PersistedShellConfig,
    pub shortcuts: QuickActionShortcutMap,
    pub vault_policy: VaultPolicyConfig,
    pub android_bridge: PersistedAndroidBridgeConfig,
    pub mcp_server: PersistedMcpServerConfig,
    pub ring_config: PersistedActionRingConfig,
    pub audio_input_dsp: PersistedAudioInputDspConfig,
    pub face_id_hello_config: PersistedFaceIdHelloConfig,
}

impl Default for AppPersistedSettings {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            language: None,
            shell: PersistedShellConfig::default(),
            shortcuts: QuickActionShortcutMap::default(),
            vault_policy: VaultPolicyConfig::default(),
            android_bridge: PersistedAndroidBridgeConfig::default(),
            mcp_server: PersistedMcpServerConfig::default(),
            ring_config: PersistedActionRingConfig::default(),
            audio_input_dsp: PersistedAudioInputDspConfig::default(),
            face_id_hello_config: PersistedFaceIdHelloConfig::default(),
        }
    }
}

/// Rejects plaintext secrets inside `config.json` while allowing schema-owned
/// non-secret HMAC-SHA256 device token verifier digests and timestamps.
fn is_allowed_paired_device_verifier_key(path: &str, key: &str) -> bool {
    if !matches!(key, "tokenHash" | "tokenCreatedAtIso") {
        return false;
    }
    let Some(rest) = path.strip_prefix("androidBridge.pairedDevices[") else {
        return false;
    };
    let Some((idx_str, suffix)) = rest.split_once("].") else {
        return false;
    };
    !idx_str.is_empty() && idx_str.bytes().all(|b| b.is_ascii_digit()) && suffix == key
}

fn is_valid_token_hash_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn is_valid_token_timestamp(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 40 {
        return false;
    }
    if trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':' | b'.' | b'+'))
        && trimmed.contains('-')
}

fn is_paired_device_name_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix("androidBridge.pairedDevices[") else {
        return false;
    };
    let Some((idx_str, suffix)) = rest.split_once("].") else {
        return false;
    };
    !idx_str.is_empty() && idx_str.bytes().all(|b| b.is_ascii_digit()) && suffix == "name"
}

fn is_forbidden_secret_key(key: &str) -> bool {
    if key.contains("AIza") {
        return true;
    }
    let lower = key.to_ascii_lowercase();
    lower.contains("apikey")
        || lower.contains("api_key")
        || lower.contains("api-key")
        || lower.contains("token")
        || lower.contains("secret")
        || lower.contains("password")
        || lower.contains("bearer")
}

fn is_forbidden_secret_value(value: &str) -> bool {
    if value.contains("AIza") || value.contains("lxdev_") {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    lower.contains("bearer ")
        || lower.contains("?token=")
        || lower.contains("api_key")
        || lower.contains("apikey")
        || lower.contains("api-key")
        || lower.contains("secret")
        || lower.contains("password")
}

fn is_forbidden_display_label_value(value: &str) -> bool {
    if value.contains("AIza") || value.contains("lxdev_") {
        return true;
    }
    let lower = value.to_ascii_lowercase();
    lower.contains("bearer ") || lower.contains("?token=") || lower.contains("api_key=")
}

fn reject_secret_json_value(value: &serde_json::Value, path: &str) -> Result<(), String> {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                if is_allowed_paired_device_verifier_key(&child_path, key) {
                    match (key.as_str(), child) {
                        ("tokenHash", serde_json::Value::Null)
                        | ("tokenCreatedAtIso", serde_json::Value::Null) => continue,
                        ("tokenHash", serde_json::Value::String(s))
                            if is_valid_token_hash_digest(s) =>
                        {
                            continue
                        }
                        ("tokenCreatedAtIso", serde_json::Value::String(s))
                            if is_valid_token_timestamp(s) =>
                        {
                            continue
                        }
                        _ => {
                            return Err(format!(
                                "Refusing to load config.json: invalid verifier field format at '{child_path}'"
                            ));
                        }
                    }
                }
                if is_forbidden_secret_key(key) {
                    return Err(format!(
                        "Refusing to load config.json: forbidden secret key detected at '{child_path}'"
                    ));
                }
                reject_secret_json_value(child, &child_path)?;
            }
            Ok(())
        }
        serde_json::Value::Array(items) => {
            for (idx, item) in items.iter().enumerate() {
                let child_path = format!("{path}[{idx}]");
                reject_secret_json_value(item, &child_path)?;
            }
            Ok(())
        }
        serde_json::Value::String(s) => {
            let forbidden = if is_paired_device_name_path(path) {
                is_forbidden_display_label_value(s)
            } else {
                is_forbidden_secret_value(s)
            };
            if forbidden {
                let location = if path.is_empty() { "<root>" } else { path };
                return Err(format!(
                    "Refusing to load config.json: forbidden secret credential pattern detected at '{location}'"
                ));
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

impl AppPersistedSettings {
    /// Returns a copy safe to expose to the WebView over IPC (strips server-owned token hashes).
    pub fn sanitized_for_ipc(&self) -> Self {
        let mut copy = self.clone();
        copy.android_bridge = self.android_bridge.sanitized_for_ipc();
        copy
    }

    pub fn enforce_invariants(&mut self) {
        self.schema_version = CONFIG_SCHEMA_VERSION;
        self.language = self
            .language
            .as_deref()
            .map(|raw| raw.trim().to_ascii_lowercase())
            .and_then(|norm| {
                if norm == "en" || norm.starts_with("en-") || norm.starts_with("en_") {
                    Some("en".to_string())
                } else if norm == "es" || norm.starts_with("es-") || norm.starts_with("es_") {
                    Some("es".to_string())
                } else {
                    None
                }
            });
        if !matches!(self.shell.style.as_str(), "notch" | "island") {
            self.shell.style = "notch".to_string();
        }
        if !matches!(self.shell.theme.as_str(), "oled" | "liquid_glass") {
            self.shell.theme = "oled".to_string();
        }
        if !matches!(self.shell.side_notch_edge.as_str(), "left" | "right") {
            self.shell.side_notch_edge = "right".to_string();
        }
        self.mcp_server.permissions.enforce_invariants();
        self.ring_config.ring_count = self.ring_config.ring_count.clamp(1, 3);
        if !matches!(self.face_id_hello_config.auto_lock_minutes, 0 | 2 | 5 | 15) {
            self.face_id_hello_config.auto_lock_minutes = 5;
        }
        if !matches!(self.vault_policy.ask_ai_profile.as_str(), "fast" | "balanced") {
            self.vault_policy.ask_ai_profile = "fast".to_string();
        }
    }

    pub fn load_or_default(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            let mut defaults = Self::default();
            defaults.enforce_invariants();
            defaults.save_atomic(path)?;
            return Ok(defaults);
        }

        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config.json: {e}"))?;
        let raw_value: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse config.json: {e}"))?;
        reject_secret_json_value(&raw_value, "")?;
        let mut parsed: Self = serde_json::from_value(raw_value)
            .map_err(|e| format!("Failed to parse config.json: {e}"))?;
        parsed.enforce_invariants();
        Ok(parsed)
    }

    pub fn save_atomic(&self, path: &Path) -> Result<(), String> {
        let mut sanitized = self.clone();
        sanitized.enforce_invariants();

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {e}"))?;
        }

        let tmp_path = path.with_extension("json.tmp");
        let serialized = serde_json::to_string_pretty(&sanitized)
            .map_err(|e| format!("Failed to serialize config.json: {e}"))?;

        {
            let mut file = fs::File::create(&tmp_path)
                .map_err(|e| format!("Failed to create config.json.tmp: {e}"))?;
            file.write_all(serialized.as_bytes())
                .map_err(|e| format!("Failed to write config.json.tmp: {e}"))?;
            file.sync_all()
                .map_err(|e| format!("Failed to flush config.json.tmp: {e}"))?;
        }

        replace_file_atomically(&tmp_path, path)
    }
}

pub(crate) fn replace_file_atomically(src: &Path, dst: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{
            MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
        };

        let src_wide: Vec<u16> = src.as_os_str().encode_wide().chain(Some(0)).collect();
        let dst_wide: Vec<u16> = dst.as_os_str().encode_wide().chain(Some(0)).collect();

        // SAFETY: Both pointers are valid null-terminated UTF-16 buffers alive for the duration of the call.
        unsafe {
            MoveFileExW(
                PCWSTR(src_wide.as_ptr()),
                PCWSTR(dst_wide.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
            .map_err(|e| format!("MoveFileExW failed while saving config.json: {e}"))?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    {
        fs::rename(src, dst).map_err(|e| format!("Failed to rename config.json.tmp: {e}"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredAuditEntry {
    pub id: String,
    pub timestamp_utc_ms: i64,
    pub channel: String,
    pub client: String,
    pub action: String,
    pub outcome: String,
    pub payload_stored: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredNote {
    pub note_id: String,
    pub title: String,
    pub body: String,
    pub pinned: bool,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredTodo {
    pub todo_id: String,
    pub text: String,
    pub done: bool,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredShelfItem {
    pub item_id: String,
    pub kind: String,
    pub title: String,
    pub ref_value: String,
    pub added_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredClipboardEntry {
    pub entry_id: String,
    pub kind: String,
    pub preview: String,
    pub pinned: bool,
    pub captured_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StoredNotification {
    pub id: String,
    pub source: String,
    pub title: String,
    pub message: String,
    pub level: String,
    pub copy_text: Option<String>,
    pub open_target: Option<String>,
    pub created_at_ms: i64,
}

pub const DEFAULT_HYDRATION_GOAL_ML: u32 = 1500;
pub const HYDRATION_RETENTION_DAYS: i64 = 90;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StoredHydrationBucket {
    pub h: String,
    pub ml: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StoredHydrationDay {
    pub date_key: String,
    pub total_ml: u32,
    pub goal_ml: u32,
    pub hourly: Vec<StoredHydrationBucket>,
    pub updated_at: String,
}

pub fn default_hydration_hourly() -> Vec<StoredHydrationBucket> {
    ["09", "10", "11", "12", "13", "14", "15", "16"]
        .iter()
        .map(|h| StoredHydrationBucket {
            h: (*h).to_string(),
            ml: 0,
        })
        .collect()
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let y = (year as i64) - if month <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + (doe as i64) - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

pub fn shift_date_key_days(date_key: &str, delta_days: i64) -> Option<String> {
    let mut parts = date_key.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let shifted = days_from_civil(y, m, d) + delta_days;
    let (ny, nm, nd) = civil_from_days(shifted);
    Some(format!("{ny:04}-{nm:02}-{nd:02}"))
}

#[cfg(windows)]
fn local_ymd_hms() -> (i32, u32, u32, u32, u32, u32) {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let st = unsafe { GetLocalTime() };
    (
        st.wYear as i32,
        st.wMonth as u32,
        st.wDay as u32,
        st.wHour as u32,
        st.wMinute as u32,
        st.wSecond as u32,
    )
}

#[cfg(not(windows))]
fn local_ymd_hms() -> (i32, u32, u32, u32, u32, u32) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400) as u32;
    let (y, m, d) = civil_from_days(days);
    (y, m, d, rem / 3600, (rem % 3600) / 60, rem % 60)
}

pub fn local_date_key_today() -> String {
    let (y, m, d, _, _, _) = local_ymd_hms();
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn local_date_key_days_ago(days: i64) -> String {
    let today = local_date_key_today();
    shift_date_key_days(&today, -days.abs()).unwrap_or(today)
}

pub fn local_hour_slot_now() -> String {
    let (_, _, _, h, _, _) = local_ymd_hms();
    format!("{h:02}")
}

pub fn local_iso_timestamp_now() -> String {
    let (y, m, d, h, min, sec) = local_ymd_hms();
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}")
}

static AUDIT_SEQ: AtomicU64 = AtomicU64::new(1);

pub struct LocalDatabase {
    conn: Connection,
}

impl LocalDatabase {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create SQLite directory: {e}"))?;
        }

        let conn = Connection::open(path)
            .map_err(|e| format!("Failed to open luixiang.db: {e}"))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), String> {
        self.conn
            .execute_batch(
                "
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
                  kind TEXT NOT NULL,
                  title TEXT NOT NULL,
                  ref_value TEXT NOT NULL,
                  added_at_ms INTEGER NOT NULL
                );

                CREATE TABLE IF NOT EXISTS clipboard_history (
                  entry_id TEXT PRIMARY KEY,
                  kind TEXT NOT NULL,
                  preview TEXT NOT NULL,
                  pinned INTEGER NOT NULL DEFAULT 0,
                  captured_at_ms INTEGER NOT NULL
                );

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
                CREATE INDEX IF NOT EXISTS idx_todos_order ON todos(done ASC, created_at_ms DESC);
                CREATE INDEX IF NOT EXISTS idx_clipboard_order ON clipboard_history(pinned DESC, captured_at_ms DESC);
                CREATE INDEX IF NOT EXISTS idx_shelf_order ON shelf_items(added_at_ms DESC);
                CREATE INDEX IF NOT EXISTS idx_notifications_time ON notifications(created_at_ms DESC);
                ",
            )
            .map_err(|e| format!("Failed to initialize SQLite schema: {e}"))
    }

    /// Appends a strictly zero-payload audit row and rotates FIFO to `MAX_AUDIT_ROWS` (500).
    pub fn append_audit(
        &self,
        channel: CommandChannel,
        client_id: &str,
        action_name: &str,
        outcome: AuditOutcome,
    ) -> Result<StoredAuditEntry, String> {
        let channel_str = match channel {
            CommandChannel::Mcp => "mcp",
            CommandChannel::Android => "android",
            CommandChannel::LocalNotch => return Err("LocalNotch events are not stored in connection_audit".to_string()),
        };
        let outcome_str = match outcome {
            AuditOutcome::Ok => "ok",
            AuditOutcome::Denied => "denied",
            AuditOutcome::Expired => "expired",
            AuditOutcome::Blocked => "blocked",
        };
        let now_ms = unix_timestamp_ms();
        let seq = AUDIT_SEQ.fetch_add(1, Ordering::Relaxed);
        let id = format!("aud-{now_ms}-{seq}");

        self.conn
            .execute(
                "INSERT INTO connection_audit (id, timestamp_utc_ms, channel, client_id, action_name, outcome)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, now_ms, channel_str, client_id, action_name, outcome_str],
            )
            .map_err(|e| format!("Failed to insert connection_audit row: {e}"))?;

        self.conn
            .execute(
                "DELETE FROM connection_audit
                 WHERE id NOT IN (
                   SELECT id FROM connection_audit ORDER BY timestamp_utc_ms DESC, rowid DESC LIMIT ?1
                 )",
                params![MAX_AUDIT_ROWS as i64],
            )
            .map_err(|e| format!("Failed to rotate connection_audit rows: {e}"))?;

        Ok(StoredAuditEntry {
            id,
            timestamp_utc_ms: now_ms,
            channel: channel_str.to_string(),
            client: client_id.to_string(),
            action: action_name.to_string(),
            outcome: outcome_str.to_string(),
            payload_stored: false,
        })
    }

    pub fn list_audit(
        &self,
        channel: &str,
        outcome: &str,
        limit: usize,
    ) -> Result<Vec<StoredAuditEntry>, String> {
        let capped_limit = limit.clamp(1, MAX_AUDIT_ROWS) as i64;
        let channel_filter = if channel == "all" || channel.is_empty() {
            None
        } else {
            Some(channel)
        };
        let outcome_filter = if outcome == "all" || outcome.is_empty() {
            None
        } else {
            Some(outcome)
        };

        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, timestamp_utc_ms, channel, client_id, action_name, outcome
                 FROM connection_audit
                 WHERE (?1 IS NULL OR channel = ?1)
                   AND (?2 IS NULL OR outcome = ?2)
                 ORDER BY timestamp_utc_ms DESC, rowid DESC
                 LIMIT ?3",
            )
            .map_err(|e| format!("Failed to prepare audit query: {e}"))?;

        let rows = stmt
            .query_map(params![channel_filter, outcome_filter, capped_limit], |row| {
                Ok(StoredAuditEntry {
                    id: row.get(0)?,
                    timestamp_utc_ms: row.get(1)?,
                    channel: row.get(2)?,
                    client: row.get(3)?,
                    action: row.get(4)?,
                    outcome: row.get(5)?,
                    payload_stored: false,
                })
            })
            .map_err(|e| format!("Failed to query connection_audit: {e}"))?;

        let mut entries = Vec::new();
        for item in rows {
            entries.push(item.map_err(|e| format!("Failed to decode audit row: {e}"))?);
        }
        Ok(entries)
    }

    pub fn clear_audit(&self) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM connection_audit", [])
            .map_err(|e| format!("Failed to clear connection_audit: {e}"))?;
        Ok(())
    }

    pub fn insert_notification(&self, item: &StoredNotification) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO notifications (id, source, title, message, level, copy_text, open_target, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET
                   source = excluded.source,
                   title = excluded.title,
                   message = excluded.message,
                   level = excluded.level,
                   copy_text = excluded.copy_text,
                   open_target = excluded.open_target,
                   created_at_ms = excluded.created_at_ms",
                params![
                    item.id,
                    item.source,
                    item.title,
                    item.message,
                    item.level,
                    item.copy_text,
                    item.open_target,
                    item.created_at_ms
                ],
            )
            .map_err(|e| format!("Failed to insert notification: {e}"))?;

        self.conn
            .execute(
                "DELETE FROM notifications
                 WHERE id NOT IN (
                   SELECT id FROM notifications ORDER BY created_at_ms DESC, rowid DESC LIMIT ?1
                 )",
                params![MAX_NOTIFICATIONS_ROWS as i64],
            )
            .map_err(|e| format!("Failed to rotate notifications rows: {e}"))?;

        Ok(())
    }

    pub fn list_notifications(&self, limit: usize) -> Result<Vec<StoredNotification>, String> {
        let capped_limit = limit.clamp(1, MAX_NOTIFICATIONS_ROWS) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, source, title, message, level, copy_text, open_target, created_at_ms
                 FROM notifications
                 ORDER BY created_at_ms DESC, rowid DESC
                 LIMIT ?1",
            )
            .map_err(|e| format!("Failed to prepare notifications query: {e}"))?;

        let rows = stmt
            .query_map(params![capped_limit], |row| {
                Ok(StoredNotification {
                    id: row.get(0)?,
                    source: row.get(1)?,
                    title: row.get(2)?,
                    message: row.get(3)?,
                    level: row.get(4)?,
                    copy_text: row.get(5)?,
                    open_target: row.get(6)?,
                    created_at_ms: row.get(7)?,
                })
            })
            .map_err(|e| format!("Failed to query notifications: {e}"))?;

        let mut items = Vec::new();
        for row in rows {
            items.push(row.map_err(|e| format!("Failed to read notification row: {e}"))?);
        }
        Ok(items)
    }

    pub fn delete_notification(&self, id: &str) -> Result<bool, String> {
        let affected = self
            .conn
            .execute("DELETE FROM notifications WHERE id = ?1", params![id])
            .map_err(|e| format!("Failed to delete notification: {e}"))?;
        Ok(affected > 0)
    }

    pub fn clear_notifications(&self) -> Result<usize, String> {
        self.conn
            .execute("DELETE FROM notifications", [])
            .map_err(|e| format!("Failed to clear notifications: {e}"))
    }

    /// Inserts a clipboard entry ONLY if none of its formats match password-manager concealed formats.
    /// Returns `Ok(false)` when excluded without writing to disk.
    pub fn insert_clipboard_if_allowed(
        &self,
        entry_id: &str,
        kind: &str,
        preview: &str,
        pinned: bool,
        clipboard_format_names: &[&str],
    ) -> Result<bool, String> {
        if is_clipboard_concealed(clipboard_format_names) {
            return Ok(false);
        }

        let now_ms = unix_timestamp_ms();
        self.conn
            .execute(
                "INSERT OR REPLACE INTO clipboard_history (entry_id, kind, preview, pinned, captured_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![entry_id, kind, preview, if pinned { 1 } else { 0 }, now_ms],
            )
            .map_err(|e| format!("Failed to insert clipboard_history row: {e}"))?;

        self.conn
            .execute(
                "DELETE FROM clipboard_history
                 WHERE pinned = 0 AND entry_id NOT IN (
                   SELECT entry_id FROM clipboard_history
                   WHERE pinned = 0
                   ORDER BY captured_at_ms DESC
                   LIMIT ?1
                 )",
                params![MAX_UNPINNED_CLIPBOARD_ROWS as i64],
            )
            .map_err(|e| format!("Failed to enforce clipboard_history cap: {e}"))?;

        Ok(true)
    }

    pub fn list_clipboard(&self, limit: usize) -> Result<Vec<StoredClipboardEntry>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT entry_id, kind, preview, pinned, captured_at_ms
                 FROM clipboard_history
                 ORDER BY pinned DESC, captured_at_ms DESC
                 LIMIT ?1",
            )
            .map_err(|e| format!("Failed to prepare clipboard query: {e}"))?;

        let rows = stmt
            .query_map(params![limit.clamp(1, 200) as i64], |row| {
                Ok(StoredClipboardEntry {
                    entry_id: row.get(0)?,
                    kind: row.get(1)?,
                    preview: row.get(2)?,
                    pinned: row.get::<_, i64>(3)? != 0,
                    captured_at_ms: row.get(4)?,
                })
            })
            .map_err(|e| format!("Failed to query clipboard_history: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Failed to decode clipboard row: {e}"))?);
        }
        Ok(out)
    }

    pub fn search_clipboard(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<StoredClipboardEntry>, String> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return self.list_clipboard(limit);
        }

        let escaped = trimmed
            .to_ascii_lowercase()
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        let pattern = format!("%{escaped}%");

        let mut stmt = self
            .conn
            .prepare(
                "SELECT entry_id, kind, preview, pinned, captured_at_ms
                 FROM clipboard_history
                 WHERE lower(preview) LIKE ?1 ESCAPE '\\'
                 ORDER BY pinned DESC, captured_at_ms DESC
                 LIMIT ?2",
            )
            .map_err(|e| format!("Failed to prepare clipboard search query: {e}"))?;

        let rows = stmt
            .query_map(params![pattern, limit.clamp(1, 200) as i64], |row| {
                Ok(StoredClipboardEntry {
                    entry_id: row.get(0)?,
                    kind: row.get(1)?,
                    preview: row.get(2)?,
                    pinned: row.get::<_, i64>(3)? != 0,
                    captured_at_ms: row.get(4)?,
                })
            })
            .map_err(|e| format!("Failed to search clipboard_history: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Failed to decode clipboard search row: {e}"))?);
        }
        Ok(out)
    }

    pub fn set_clipboard_pinned(&self, entry_id: &str, pinned: bool) -> Result<bool, String> {
        let changed = self
            .conn
            .execute(
                "UPDATE clipboard_history SET pinned = ?2 WHERE entry_id = ?1",
                params![entry_id, if pinned { 1 } else { 0 }],
            )
            .map_err(|e| format!("Failed to update clipboard_history pinned state: {e}"))?;
        Ok(changed > 0)
    }

    pub fn delete_clipboard_entry(&self, entry_id: &str) -> Result<bool, String> {
        let changed = self
            .conn
            .execute("DELETE FROM clipboard_history WHERE entry_id = ?1", params![entry_id])
            .map_err(|e| format!("Failed to delete clipboard_history row: {e}"))?;
        Ok(changed > 0)
    }

    pub fn upsert_note(&self, note: &StoredNote) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO notes (note_id, title, body, pinned, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    note.note_id,
                    note.title,
                    note.body,
                    if note.pinned { 1 } else { 0 },
                    note.updated_at_ms
                ],
            )
            .map_err(|e| format!("Failed to upsert note: {e}"))?;
        Ok(())
    }

    pub fn list_notes(&self) -> Result<Vec<StoredNote>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT note_id, title, body, pinned, updated_at_ms
                 FROM notes
                 ORDER BY pinned DESC, updated_at_ms DESC",
            )
            .map_err(|e| format!("Failed to prepare notes query: {e}"))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(StoredNote {
                    note_id: row.get(0)?,
                    title: row.get(1)?,
                    body: row.get(2)?,
                    pinned: row.get::<_, i64>(3)? != 0,
                    updated_at_ms: row.get(4)?,
                })
            })
            .map_err(|e| format!("Failed to query notes: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Failed to decode note row: {e}"))?);
        }
        Ok(out)
    }

    pub fn delete_note(&self, note_id: &str) -> Result<bool, String> {
        let changed = self
            .conn
            .execute("DELETE FROM notes WHERE note_id = ?1", params![note_id])
            .map_err(|e| format!("Failed to delete note: {e}"))?;
        Ok(changed > 0)
    }

    pub fn upsert_todo(&self, todo: &StoredTodo) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT INTO todos (todo_id, text, done, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(todo_id) DO UPDATE SET
                   text = excluded.text,
                   done = excluded.done",
                params![
                    todo.todo_id,
                    todo.text,
                    if todo.done { 1 } else { 0 },
                    todo.created_at_ms
                ],
            )
            .map_err(|e| format!("Failed to upsert todo: {e}"))?;
        Ok(())
    }

    pub fn get_todo(&self, todo_id: &str) -> Result<Option<StoredTodo>, String> {
        let mut stmt = self
            .conn
            .prepare("SELECT todo_id, text, done, created_at_ms FROM todos WHERE todo_id = ?1")
            .map_err(|e| format!("Failed to prepare get_todo query: {e}"))?;
        let mut rows = stmt
            .query_map(params![todo_id], |row| {
                Ok(StoredTodo {
                    todo_id: row.get(0)?,
                    text: row.get(1)?,
                    done: row.get::<_, i64>(2)? != 0,
                    created_at_ms: row.get(3)?,
                })
            })
            .map_err(|e| format!("Failed to query get_todo: {e}"))?;
        match rows.next() {
            Some(row) => row.map(Some).map_err(|e| format!("Failed to decode todo row: {e}")),
            None => Ok(None),
        }
    }

    pub fn list_todos(&self) -> Result<Vec<StoredTodo>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT todo_id, text, done, created_at_ms
                 FROM todos
                 ORDER BY done ASC, created_at_ms DESC",
            )
            .map_err(|e| format!("Failed to prepare todos query: {e}"))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(StoredTodo {
                    todo_id: row.get(0)?,
                    text: row.get(1)?,
                    done: row.get::<_, i64>(2)? != 0,
                    created_at_ms: row.get(3)?,
                })
            })
            .map_err(|e| format!("Failed to query todos: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Failed to decode todo row: {e}"))?);
        }
        Ok(out)
    }

    pub fn delete_todo(&self, todo_id: &str) -> Result<bool, String> {
        let changed = self
            .conn
            .execute("DELETE FROM todos WHERE todo_id = ?1", params![todo_id])
            .map_err(|e| format!("Failed to delete todo: {e}"))?;
        Ok(changed > 0)
    }

    pub fn upsert_shelf_item(&self, item: &StoredShelfItem) -> Result<(), String> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO shelf_items (item_id, kind, title, ref_value, added_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    item.item_id,
                    item.kind,
                    item.title,
                    item.ref_value,
                    item.added_at_ms
                ],
            )
            .map_err(|e| format!("Failed to upsert shelf_item: {e}"))?;
        Ok(())
    }

    pub fn list_shelf_items(&self) -> Result<Vec<StoredShelfItem>, String> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT item_id, kind, title, ref_value, added_at_ms
                 FROM shelf_items
                 ORDER BY added_at_ms DESC",
            )
            .map_err(|e| format!("Failed to prepare shelf_items query: {e}"))?;

        let rows = stmt
            .query_map([], |row| {
                Ok(StoredShelfItem {
                    item_id: row.get(0)?,
                    kind: row.get(1)?,
                    title: row.get(2)?,
                    ref_value: row.get(3)?,
                    added_at_ms: row.get(4)?,
                })
            })
            .map_err(|e| format!("Failed to query shelf_items: {e}"))?;

        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| format!("Failed to decode shelf_item row: {e}"))?);
        }
        Ok(out)
    }

    pub fn delete_shelf_item(&self, item_id: &str) -> Result<bool, String> {
        let changed = self
            .conn
            .execute("DELETE FROM shelf_items WHERE item_id = ?1", params![item_id])
            .map_err(|e| format!("Failed to delete shelf_item: {e}"))?;
        Ok(changed > 0)
    }

    pub fn clear_shelf_items(&self) -> Result<usize, String> {
        let changed = self
            .conn
            .execute("DELETE FROM shelf_items", [])
            .map_err(|e| format!("Failed to clear shelf_items: {e}"))?;
        Ok(changed)
    }

    pub fn prune_hydration_older_than(&self, cutoff_date_key: &str) -> Result<usize, String> {
        let deleted = self
            .conn
            .execute(
                "DELETE FROM hydration_daily WHERE date_key < ?1",
                params![cutoff_date_key],
            )
            .map_err(|e| format!("Failed to prune hydration_daily: {e}"))?;
        Ok(deleted)
    }

    pub fn get_hydration_day(&self, date_key: &str) -> Result<StoredHydrationDay, String> {
        if let Some(cutoff) = shift_date_key_days(date_key, -HYDRATION_RETENTION_DAYS) {
            let _ = self.prune_hydration_older_than(&cutoff);
        }
        let mut stmt = self
            .conn
            .prepare(
                "SELECT date_key, total_ml, goal_ml, hourly_json, updated_at
                 FROM hydration_daily
                 WHERE date_key = ?1",
            )
            .map_err(|e| format!("Failed to prepare get_hydration_day: {e}"))?;

        let mut rows = stmt
            .query(params![date_key])
            .map_err(|e| format!("Failed to query get_hydration_day: {e}"))?;

        if let Some(row) = rows
            .next()
            .map_err(|e| format!("Failed to read hydration_daily row: {e}"))?
        {
            let key: String = row.get(0).map_err(|e| e.to_string())?;
            let total_ml: i64 = row.get(1).map_err(|e| e.to_string())?;
            let goal_ml: i64 = row.get(2).map_err(|e| e.to_string())?;
            let hourly_json: String = row.get(3).map_err(|e| e.to_string())?;
            let updated_at: String = row.get(4).map_err(|e| e.to_string())?;
            let parsed_hourly = serde_json::from_str::<Vec<StoredHydrationBucket>>(&hourly_json)
                .ok()
                .filter(|v| !v.is_empty())
                .unwrap_or_else(default_hydration_hourly);
            return Ok(StoredHydrationDay {
                date_key: key,
                total_ml: total_ml.clamp(0, 10_000) as u32,
                goal_ml: goal_ml.clamp(250, 10_000) as u32,
                hourly: parsed_hourly,
                updated_at,
            });
        }

        Ok(StoredHydrationDay {
            date_key: date_key.to_string(),
            total_ml: 0,
            goal_ml: DEFAULT_HYDRATION_GOAL_ML,
            hourly: default_hydration_hourly(),
            updated_at: local_iso_timestamp_now(),
        })
    }

    pub fn add_hydration(
        &self,
        date_key: &str,
        hour_slot: &str,
        amount_ml: u32,
        goal_ml: Option<u32>,
    ) -> Result<StoredHydrationDay, String> {
        let mut day = self.get_hydration_day(date_key)?;
        if let Some(goal) = goal_ml {
            day.goal_ml = goal.clamp(250, 10_000);
        }
        let delta = amount_ml.min(4000);
        day.total_ml = day.total_ml.saturating_add(delta).min(10_000);

        let normalized_hour: String = hour_slot
            .trim()
            .chars()
            .filter(|c| c.is_ascii_digit())
            .take(2)
            .collect();
        let target_hour = if normalized_hour.len() == 2 {
            normalized_hour
        } else {
            local_hour_slot_now()
        };

        if let Some(existing) = day.hourly.iter_mut().find(|b| b.h == target_hour) {
            existing.ml = existing.ml.saturating_add(delta).min(4000);
        } else if let Some(slot) = day.hourly.iter_mut().find(|b| b.ml == 0) {
            slot.h = target_hour;
            slot.ml = delta.min(4000);
        } else if let Some(last) = day.hourly.last_mut() {
            last.ml = last.ml.saturating_add(delta).min(4000);
        }

        day.updated_at = local_iso_timestamp_now();
        let hourly_json = serde_json::to_string(&day.hourly)
            .map_err(|e| format!("Failed to serialize hydration hourly_json: {e}"))?;

        self.conn
            .execute(
                "INSERT INTO hydration_daily (date_key, total_ml, goal_ml, hourly_json, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(date_key) DO UPDATE SET
                   total_ml = excluded.total_ml,
                   goal_ml = excluded.goal_ml,
                   hourly_json = excluded.hourly_json,
                   updated_at = excluded.updated_at",
                params![
                    day.date_key,
                    day.total_ml as i64,
                    day.goal_ml as i64,
                    hourly_json,
                    day.updated_at
                ],
            )
            .map_err(|e| format!("Failed to upsert hydration_daily: {e}"))?;

        if let Some(cutoff) = shift_date_key_days(date_key, -HYDRATION_RETENTION_DAYS) {
            let _ = self.prune_hydration_older_than(&cutoff);
        }
        Ok(day)
    }

    pub fn reset_hydration_day(
        &self,
        date_key: &str,
        goal_ml: Option<u32>,
    ) -> Result<StoredHydrationDay, String> {
        let existing = self.get_hydration_day(date_key)?;
        let resolved_goal = goal_ml
            .unwrap_or(existing.goal_ml)
            .clamp(250, 10_000);
        let day = StoredHydrationDay {
            date_key: date_key.to_string(),
            total_ml: 0,
            goal_ml: resolved_goal,
            hourly: default_hydration_hourly(),
            updated_at: local_iso_timestamp_now(),
        };
        let hourly_json = serde_json::to_string(&day.hourly)
            .map_err(|e| format!("Failed to serialize hydration hourly_json: {e}"))?;

        self.conn
            .execute(
                "INSERT INTO hydration_daily (date_key, total_ml, goal_ml, hourly_json, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(date_key) DO UPDATE SET
                   total_ml = excluded.total_ml,
                   goal_ml = excluded.goal_ml,
                   hourly_json = excluded.hourly_json,
                   updated_at = excluded.updated_at",
                params![
                    day.date_key,
                    0i64,
                    day.goal_ml as i64,
                    hourly_json,
                    day.updated_at
                ],
            )
            .map_err(|e| format!("Failed to reset hydration_daily: {e}"))?;

        Ok(day)
    }
}

pub fn unix_timestamp_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_test_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-storage-test-{}-{}",
            tag,
            unix_timestamp_ms()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn config_atomic_save_and_delete_invariant_enforced_on_load() {
        let dir = temp_test_dir("config");
        let paths = StoragePaths::in_directory(&dir);

        let mut cfg = AppPersistedSettings::default();
        cfg.shell.style = "island".to_string();
        cfg.mcp_server.permissions.delete_clear_items = true; // invalid without read perm
        cfg.save_atomic(&paths.config_file).expect("save_atomic");

        // Reload must enforce delete_clear_items == false
        let loaded = AppPersistedSettings::load_or_default(&paths.config_file).expect("load");
        assert_eq!(loaded.shell.style, "island");
        assert!(!loaded.mcp_server.permissions.delete_clear_items);
        assert_eq!(loaded.schema_version, CONFIG_SCHEMA_VERSION);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sqlite_excludes_password_manager_clipboard_and_tracks_zero_payload_audit() {
        let dir = temp_test_dir("sqlite");
        let paths = StoragePaths::in_directory(&dir);
        let db = LocalDatabase::open(&paths.sqlite_file).expect("open sqlite");

        let stored_secret = db
            .insert_clipboard_if_allowed(
                "clip-1",
                "text",
                "super-secret-password",
                false,
                &["CF_UNICODETEXT", "ExcludeClipboardContentFromMonitorProcessing"],
            )
            .expect("filter concealed");
        assert!(!stored_secret);
        assert!(db.list_clipboard(10).expect("list").is_empty());

        let stored_normal = db
            .insert_clipboard_if_allowed("clip-2", "text", "hello notch", false, &["CF_UNICODETEXT"])
            .expect("insert normal");
        assert!(stored_normal);
        assert_eq!(db.list_clipboard(10).expect("list").len(), 1);

        let audit = db
            .append_audit(CommandChannel::Mcp, "claude_code", "shelf_list", AuditOutcome::Ok)
            .expect("append audit");
        assert!(!audit.payload_stored);
        let rows = db.list_audit("mcp", "ok", 50).expect("list audit");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].action, "shelf_list");

        db.clear_audit().expect("clear");
        assert!(db.list_audit("all", "all", 50).expect("list empty").is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sqlite_crud_todos_notes_shelf_search_and_rapid_audit_ids() {
        let dir = temp_test_dir("crud");
        let paths = StoragePaths::in_directory(&dir);
        let db = LocalDatabase::open(&paths.sqlite_file).expect("open sqlite");

        // Rapid-fire audits within same millisecond must never collide on PRIMARY KEY
        for i in 0..10 {
            db.append_audit(CommandChannel::Mcp, "codex", &format!("act_{i}"), AuditOutcome::Ok)
                .expect("append rapid audit");
        }
        assert_eq!(db.list_audit("mcp", "ok", 50).expect("list").len(), 10);

        // Todos CRUD
        db.upsert_todo(&StoredTodo {
            todo_id: "t1".into(),
            text: "Ship Phase 4".into(),
            done: false,
            created_at_ms: 100,
        })
        .expect("upsert todo");
        assert_eq!(db.list_todos().expect("list todos").len(), 1);
        assert!(db.delete_todo("t1").expect("delete todo"));
        assert!(!db.delete_todo("t1").expect("delete missing todo"));

        // Notes delete
        db.upsert_note(&StoredNote {
            note_id: "n1".into(),
            title: "Plan".into(),
            body: "Details".into(),
            pinned: true,
            updated_at_ms: 200,
        })
        .expect("upsert note");
        assert!(db.delete_note("n1").expect("delete note"));
        assert!(db.list_notes().expect("list notes").is_empty());

        // Shelf CRUD
        db.upsert_shelf_item(&StoredShelfItem {
            item_id: "s1".into(),
            kind: "file".into(),
            title: "report.pdf".into(),
            ref_value: "C:\\tmp\\report.pdf".into(),
            added_at_ms: 300,
        })
        .expect("upsert shelf 1");
        db.upsert_shelf_item(&StoredShelfItem {
            item_id: "s2".into(),
            kind: "link".into(),
            title: "Docs".into(),
            ref_value: "https://example.com".into(),
            added_at_ms: 400,
        })
        .expect("upsert shelf 2");
        assert_eq!(db.list_shelf_items().expect("list shelf").len(), 2);
        assert!(db.delete_shelf_item("s1").expect("delete shelf item"));
        assert_eq!(db.clear_shelf_items().expect("clear shelf"), 1);
        assert!(db.list_shelf_items().expect("empty shelf").is_empty());

        // Clipboard search with LIKE wildcard escaping
        db.insert_clipboard_if_allowed("c1", "text", "100% pass_rate", false, &["CF_UNICODETEXT"])
            .expect("insert clip 1");
        db.insert_clipboard_if_allowed("c2", "text", "other snippet", false, &["CF_UNICODETEXT"])
            .expect("insert clip 2");
        let hits = db.search_clipboard("100% pass_", 10).expect("search");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].entry_id, "c1");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persisted_shell_config_defaults_hide_camera_and_enable_side_notch() {
        let cfg = PersistedShellConfig::default();
        assert!(cfg.side_notch_enabled);
        assert_eq!(cfg.hidden_carousel_modules, vec!["camera".to_string()]);

        let legacy: AppPersistedSettings =
            serde_json::from_str(r#"{"schemaVersion":1,"shell":{"style":"island"}}"#)
                .expect("deserialize legacy config");
        assert!(legacy.shell.side_notch_enabled);
        assert_eq!(legacy.shell.hidden_carousel_modules, vec!["camera".to_string()]);
        assert_eq!(legacy.shell.display_index, -1);
        assert_eq!(legacy.ring_config.ring_count, 2);
        assert!(legacy.ring_config.hold_to_run);
        assert!(legacy.audio_input_dsp.echo_cancellation);
        assert_eq!(legacy.face_id_hello_config.auto_lock_minutes, 5);
        assert_eq!(legacy.vault_policy.ask_ai_profile, "fast");
    }

    #[test]
    fn sqlite_clipboard_pin_delete_and_config_v2_roundtrip() {
        let dir = temp_test_dir("phase3");
        let paths = StoragePaths::in_directory(&dir);

        let mut cfg = AppPersistedSettings::default();
        cfg.ring_config.ring_count = 3;
        cfg.ring_config.hold_to_run = false;
        cfg.audio_input_dsp.noise_suppression = false;
        cfg.face_id_hello_config.auto_lock_minutes = 15;
        cfg.vault_policy.ask_ai_profile = "balanced".to_string();
        cfg.save_atomic(&paths.config_file).expect("save v2 config");

        let serialized_val = serde_json::to_value(&cfg).expect("serialize");
        assert!(serialized_val.get("ringConfig").is_some());
        assert!(serialized_val.get("audioInputDsp").is_some());
        assert!(serialized_val.get("faceIdHelloConfig").is_some());

        let reloaded = AppPersistedSettings::load_or_default(&paths.config_file).expect("reload");
        assert_eq!(reloaded.schema_version, 2);
        assert_eq!(reloaded.ring_config.ring_count, 3);
        assert!(!reloaded.ring_config.hold_to_run);
        assert!(!reloaded.audio_input_dsp.noise_suppression);
        assert_eq!(reloaded.face_id_hello_config.auto_lock_minutes, 15);
        assert_eq!(reloaded.vault_policy.ask_ai_profile, "balanced");

        let db = LocalDatabase::open(&paths.sqlite_file).expect("open sqlite");
        db.insert_clipboard_if_allowed("c-pin", "text", "pin me", false, &["CF_UNICODETEXT"])
            .expect("insert");
        assert!(db.set_clipboard_pinned("c-pin", true).expect("pin"));
        let list = db.list_clipboard(10).expect("list");
        assert_eq!(list.len(), 1);
        assert!(list[0].pinned);
        assert!(db.delete_clipboard_entry("c-pin").expect("delete"));
        assert!(db.list_clipboard(10).expect("list empty").is_empty());

        db.upsert_todo(&StoredTodo {
            todo_id: "t-keep-ts".into(),
            text: "Original".into(),
            done: false,
            created_at_ms: 12_345,
        })
        .expect("insert todo");
        db.upsert_todo(&StoredTodo {
            todo_id: "t-keep-ts".into(),
            text: "Original".into(),
            done: true,
            created_at_ms: 99_999,
        })
        .expect("toggle todo");
        let saved = db.get_todo("t-keep-ts").expect("get").expect("present");
        assert!(saved.done);
        assert_eq!(saved.created_at_ms, 12_345);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn notifications_crud_and_fifo_rotation_capped_at_50() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-notifs-test-{}",
            unix_timestamp_ms()
        ));
        let paths = StoragePaths::in_directory(&dir);
        let db = LocalDatabase::open(&paths.sqlite_file).expect("open sqlite");

        for i in 0..55i64 {
            db.insert_notification(&StoredNotification {
                id: format!("n-{i:03}"),
                source: "MCP".to_string(),
                title: format!("Alert {i}"),
                message: format!("Body {i}"),
                level: if i % 2 == 0 { "info".into() } else { "success".into() },
                copy_text: if i % 3 == 0 { Some(format!("code-{i}")) } else { None },
                open_target: if i % 2 == 0 {
                    Some(format!("https://example.com/{i}"))
                } else {
                    None
                },
                created_at_ms: 1_700_000_000_000 + i * 1000,
            })
            .expect("insert notification");
        }

        let listed = db.list_notifications(100).expect("list notifications");
        assert_eq!(listed.len(), MAX_NOTIFICATIONS_ROWS);
        assert_eq!(listed[0].id, "n-054");
        assert_eq!(listed[49].id, "n-005");
        assert_eq!(
            listed[0].open_target.as_deref(),
            Some("https://example.com/54")
        );

        assert!(db.delete_notification("n-054").expect("delete one"));
        assert!(!db.delete_notification("n-054").expect("delete missing"));
        let after_delete = db.list_notifications(100).expect("list after delete");
        assert_eq!(after_delete.len(), 49);
        assert_eq!(after_delete[0].id, "n-053");

        let cleared = db.clear_notifications().expect("clear all");
        assert_eq!(cleared, 49);
        assert!(db.list_notifications(50).expect("empty").is_empty());

        let legacy_shell: PersistedShellConfig =
            serde_json::from_str(r#"{"style":"notch","theme":"oled"}"#).expect("parse legacy");
        assert!(legacy_shell.auto_open_on_alert);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hydration_daily_persists_resets_on_new_day_and_prunes_older_than_90_days() {
        let dir = temp_test_dir("hydration");
        let paths = StoragePaths::in_directory(&dir);
        let db = LocalDatabase::open(&paths.sqlite_file).expect("open sqlite");

        // Exact Gregorian calendar arithmetic (leap & non-leap boundaries)
        assert_eq!(shift_date_key_days("2026-03-01", -1).as_deref(), Some("2026-02-28"));
        assert_eq!(shift_date_key_days("2024-03-01", -1).as_deref(), Some("2024-02-29"));
        assert_eq!(shift_date_key_days("2026-03-31", -90).as_deref(), Some("2025-12-31"));

        // Seed an old row (> 90 days ago) and a retained row (<= 90 days ago)
        let old_day = db
            .add_hydration("2025-12-30", "10", 500, None)
            .expect("insert old hydration day");
        assert_eq!(old_day.total_ml, 500);
        let kept_day = db
            .add_hydration("2026-01-01", "11", 300, None)
            .expect("insert retained hydration day");
        assert_eq!(kept_day.total_ml, 300);

        // Current day starts at 0 ml and prunes > 90 days old automatically
        let today = db.get_hydration_day("2026-03-31").expect("get today");
        assert_eq!(today.total_ml, 0);
        assert_eq!(today.goal_ml, DEFAULT_HYDRATION_GOAL_ML);

        let added = db
            .add_hydration("2026-03-31", "14", 250, None)
            .expect("add 250 ml");
        assert_eq!(added.total_ml, 250);
        assert!(added.hourly.iter().any(|b| b.h == "14" && b.ml == 250));

        let added2 = db
            .add_hydration("2026-03-31", "14", 150, None)
            .expect("add 150 ml");
        assert_eq!(added2.total_ml, 400);
        assert!(added2.hourly.iter().any(|b| b.h == "14" && b.ml == 400));

        // Verify old row was pruned while retained row remains in SQLite
        let old_reloaded = db.get_hydration_day("2025-12-30").expect("old gone");
        assert_eq!(old_reloaded.total_ml, 0);
        let kept_reloaded = db.get_hydration_day("2026-01-01").expect("kept intact");
        assert_eq!(kept_reloaded.total_ml, 300);

        // New day starts fresh at 0 ml
        let next_day = db.get_hydration_day("2026-04-01").expect("next day");
        assert_eq!(next_day.total_ml, 0);

        // Explicit reset clears today to 0 ml
        let reset = db.reset_hydration_day("2026-03-31", None).expect("reset today");
        assert_eq!(reset.total_ml, 0);
        assert!(reset.hourly.iter().all(|b| b.ml == 0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persisted_language_is_backwards_compatible_and_sanitized() {
        let dir = temp_test_dir("lang");
        let paths = StoragePaths::in_directory(&dir);

        // Legacy config without `language` deserializes to None without errors
        let legacy: AppPersistedSettings =
            serde_json::from_str(r#"{"schemaVersion":2,"shell":{"style":"notch"}}"#)
                .expect("deserialize config without language");
        assert_eq!(legacy.language, None);

        // Roundtrip explicit `en` and `es` plus normalization/sanitization
        let mut cfg = AppPersistedSettings::default();
        cfg.language = Some("ES-es".to_string());
        cfg.save_atomic(&paths.config_file).expect("save es config");
        let loaded_es = AppPersistedSettings::load_or_default(&paths.config_file).expect("reload es");
        assert_eq!(loaded_es.language.as_deref(), Some("es"));

        let mut cfg_en = AppPersistedSettings::default();
        cfg_en.language = Some("en".to_string());
        cfg_en.save_atomic(&paths.config_file).expect("save en config");
        let loaded_en = AppPersistedSettings::load_or_default(&paths.config_file).expect("reload en");
        assert_eq!(loaded_en.language.as_deref(), Some("en"));

        let mut cfg_invalid = AppPersistedSettings::default();
        cfg_invalid.language = Some("fr-FR".to_string());
        cfg_invalid.enforce_invariants();
        assert_eq!(cfg_invalid.language, None);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_json_save_atomic_serializes_zero_secrets() {
        let dir = temp_test_dir("zero-secrets-save");
        let paths = StoragePaths::in_directory(&dir);

        let mut cfg = AppPersistedSettings::default();
        cfg.language = Some("en".to_string());
        cfg.shell.style = "island".to_string();
        cfg.vault_policy.require_windows_hello = true;
        cfg.vault_policy.ask_ai_profile = "balanced".to_string();
        cfg.android_bridge.paired_devices.push(PairedAndroidDeviceRecord {
            id: "dev-pixel-9".to_string(),
            name: "Pixel 9".to_string(),
            model: "Pixel 9 Pro".to_string(),
            transport: AndroidTransportMode::WifiLanWss,
            protocol_version: "1.2".to_string(),
            last_seen_iso: "2026-12-21T18:00:00Z".to_string(),
            fingerprint_prefix: Some("ab12cd34".to_string()),
            token_hash: None,
            token_created_at_iso: None,
        });
        cfg.save_atomic(&paths.config_file).expect("save_atomic");

        let raw_bytes = fs::read(&paths.config_file).expect("read raw config.json bytes");
        let raw_text = String::from_utf8(raw_bytes).expect("config.json must be valid UTF-8");
        let raw_lower = raw_text.to_ascii_lowercase();

        // Legitimate vault metadata is present and allowed
        assert!(raw_text.contains("\"vaultPolicy\""));

        // Zero secrets invariant: no API keys, Bearer tokens, or secret field names
        assert!(!raw_text.contains("AIza"), "config.json must never contain AIza... API keys");
        assert!(!raw_lower.contains("bearer "), "config.json must never contain Bearer tokens");
        assert!(!raw_lower.contains("?token="), "config.json must never contain query tokens");
        assert!(!raw_lower.contains("apikey"), "config.json must never contain apiKey fields");
        assert!(!raw_lower.contains("api_key"), "config.json must never contain api_key fields");
        assert!(!raw_lower.contains("secret"), "config.json must never contain secret fields");
        assert!(!raw_lower.contains("password"), "config.json must never contain password fields");
        assert!(!raw_lower.contains("\"token\""), "config.json must never contain token fields");

        let parsed_val: serde_json::Value =
            serde_json::from_str(&raw_text).expect("parse saved config.json");
        reject_secret_json_value(&parsed_val, "").expect("saved config.json passes zero-secrets guard");

        let reloaded = AppPersistedSettings::load_or_default(&paths.config_file)
            .expect("reload clean config.json");
        assert_eq!(reloaded.vault_policy.ask_ai_profile, "balanced");
        assert_eq!(reloaded.android_bridge.paired_devices.len(), 1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn config_json_load_rejects_injected_secrets_but_ignores_benign_unknown_fields() {
        let dir = temp_test_dir("zero-secrets-load");
        let paths = StoragePaths::in_directory(&dir);

        let forbidden_payloads = [
            r#"{"schemaVersion":2,"apiKey":"AIzaSyDummyKey1234567890"}"#,
            r#"{"schemaVersion":2,"api_key":"plain-key"}"#,
            r#"{"schemaVersion":2,"token":"bridge-raw-token"}"#,
            r#"{"schemaVersion":2,"secret":"shared-secret"}"#,
            r#"{"schemaVersion":2,"password":"super-password"}"#,
            r#"{"schemaVersion":2,"vaultPolicy":{"requireWindowsHello":true,"geminiApiKey":"abc"}}"#,
            r#"{"schemaVersion":2,"shell":{"style":"notch","customHeader":"Bearer live-token-123"}}"#,
            r#"{"schemaVersion":2,"androidBridge":{"lanHostHint":"AIzaSyLeakedInValue987654"}}"#,
            r#"{"schemaVersion":2,"shell":{"theme":"oled","bridgeUrl":"wss://127.0.0.1:8765/ws?token=abc"}}"#,
        ];

        for (idx, payload) in forbidden_payloads.iter().enumerate() {
            fs::write(&paths.config_file, payload).expect("write injected config");
            let err = AppPersistedSettings::load_or_default(&paths.config_file)
                .expect_err(&format!("payload #{idx} must be rejected"));
            assert!(
                err.contains("forbidden secret"),
                "unexpected error for payload #{idx}: {err}"
            );
            assert!(
                !err.contains("AIzaSy") && !err.contains("live-token-123"),
                "error message must not echo raw secret values: {err}"
            );
        }

        // Benign unknown future fields (and legitimate vaultPolicy) must remain accepted
        let future_payload = r#"{
            "schemaVersion": 3,
            "futureUiFlag": true,
            "vaultPolicy": { "requireWindowsHello": true, "askAiProfile": "balanced" },
            "shell": { "style": "island", "futureExperimentalMode": "aurora-v2" }
        }"#;
        fs::write(&paths.config_file, future_payload).expect("write future config");
        let loaded = AppPersistedSettings::load_or_default(&paths.config_file)
            .expect("benign unknown fields must be ignored");
        assert_eq!(loaded.shell.style, "island");
        assert_eq!(loaded.vault_policy.ask_ai_profile, "balanced");
        assert_eq!(loaded.schema_version, CONFIG_SCHEMA_VERSION);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn persisted_settings_and_android_bridge_serialize_expected_camel_case_dto_shapes() {
        let cfg = AppPersistedSettings::default();
        let val = serde_json::to_value(&cfg).expect("serialize AppPersistedSettings");
        let obj = val.as_object().expect("AppPersistedSettings JSON object");

        for key in [
            "schemaVersion",
            "language",
            "shell",
            "shortcuts",
            "vaultPolicy",
            "androidBridge",
            "mcpServer",
            "ringConfig",
            "audioInputDsp",
            "faceIdHelloConfig",
        ] {
            assert!(
                obj.contains_key(key),
                "Missing expected key `{key}` in AppPersistedSettings"
            );
        }

        let ring = obj["ringConfig"].as_object().expect("ringConfig object");
        for key in [
            "ringCount",
            "holdToRun",
            "openUnderPointer",
            "ring2Actions",
            "ring3Actions",
        ] {
            assert!(
                ring.contains_key(key),
                "Missing expected camelCase key `{key}` in ringConfig"
            );
        }

        let shortcuts = obj["shortcuts"].as_object().expect("shortcuts object");
        assert_eq!(shortcuts.len(), 6);
        assert!(!shortcuts.contains_key("open_ring"));

        // PersistedAndroidBridgeConfig JSON shape matches TypeScript AndroidBridgeConfig
        let bridge_val = serde_json::to_value(&cfg.android_bridge)
            .expect("serialize PersistedAndroidBridgeConfig");
        let bridge = bridge_val
            .as_object()
            .expect("PersistedAndroidBridgeConfig JSON object");
        for key in [
            "enabled",
            "autoStartWithNotch",
            "transport",
            "port",
            "lanHostHint",
            "requireNotchConfirmForPowerAndKill",
            "capabilities",
            "pairedDevices",
        ] {
            assert!(
                bridge.contains_key(key),
                "Missing expected camelCase key `{key}` in PersistedAndroidBridgeConfig"
            );
        }

        // Legacy config.json with `open_ring` still deserializes cleanly
        let legacy: AppPersistedSettings = serde_json::from_str(
            r#"{
                "schemaVersion": 2,
                "shortcuts": { "camera_voice": "Ctrl+K", "open_ring": "Alt+R" },
                "ringConfig": { "ringCount": 3, "holdToRun": false }
            }"#,
        )
        .expect("deserialize legacy AppPersistedSettings with open_ring and ringConfig");
        assert_eq!(legacy.shortcuts.camera_voice, "Ctrl+K");
        assert_eq!(legacy.ring_config.ring_count, 3);
        assert!(!legacy.ring_config.hold_to_run);
    }

    #[test]
    fn paired_device_token_hash_roundtrips_and_sanitizes_for_ipc() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-storage-sec-m1-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let cfg_path = dir.join("config.json");

        let mut cfg = AppPersistedSettings::default();
        cfg.android_bridge
            .paired_devices
            .push(PairedAndroidDeviceRecord {
                id: "dev-pixel".to_string(),
                name: "Pixel Secret Label".to_string(),
                model: "Android".to_string(),
                transport: AndroidTransportMode::WifiLanWss,
                protocol_version: "1.2".to_string(),
                last_seen_iso: "1765000000000".to_string(),
                fingerprint_prefix: Some("9E4A".to_string()),
                token_hash: Some("a".repeat(64)),
                token_created_at_iso: Some("2026-12-23T00:00:00Z".to_string()),
            });
        cfg.save_atomic(&cfg_path).expect("save config with tokenHash");

        let reloaded = AppPersistedSettings::load_or_default(&cfg_path)
            .expect("reload config with valid tokenHash");
        assert_eq!(reloaded.android_bridge.paired_devices.len(), 1);
        assert_eq!(
            reloaded.android_bridge.paired_devices[0]
                .token_hash
                .as_deref(),
            Some("a".repeat(64).as_str())
        );

        let sanitized = reloaded.sanitized_for_ipc();
        assert!(sanitized.android_bridge.paired_devices[0]
            .token_hash
            .is_none());

        // Raw lxdev_ token inside tokenHash must still fail closed.
        let bad_json = serde_json::json!({
            "schemaVersion": 2,
            "androidBridge": {
                "pairedDevices": [{
                    "id": "dev-bad",
                    "name": "Bad",
                    "model": "Android",
                    "transport": "wifi_wss",
                    "protocolVersion": "1.2",
                    "lastSeenIso": "1",
                    "tokenHash": "lxdev_not_a_digest"
                }]
            }
        });
        fs::write(&cfg_path, bad_json.to_string()).expect("write bad config");
        assert!(AppPersistedSettings::load_or_default(&cfg_path).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
