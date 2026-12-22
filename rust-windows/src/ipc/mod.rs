//! Tauri v2 IPC Commands implementing `docs/IPC_CONTRACTS.md`
//!
//! All I/O, WinRT/COM, subprocess, and SQLite commands run asynchronously off the
//! Windows STA main thread via `tauri::async_runtime::spawn_blocking` so WebView2,
//! the native System Tray, global hotkeys, and click-through never stall or deadlock.
//!
//! Uniform response envelope:
//! - Success: `{ "ok": true, "data": ... }`
//! - Failure: `{ "ok": false, "error": { "code": "...", "message": "...", "recoverable": true } }`

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tauri::menu::{CheckMenuItem, MenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::ai_service::{
    ask_ai_native, transcribe_audio_native, AiAskData, AiServiceError, AiTranscribeData,
};

use crate::android_bridge::{QrPairingSessionDto, DESKDECK_DEFAULT_PORT};
use crate::bridge_server::{BridgeServerManager, PomodoroStateSnapshot};
use crate::command_bus::{
    emit_prompt_resolved, ApprovalCoordinator, ApprovalState, AuditOutcome, CommandChannel,
    PendingApproval, ResolutionSource, ResolveError, RuntimeEventSink,
};
use crate::desktop_window::{
    apply_notch_compact_top_strip, apply_notch_monitor_placement, apply_settings_window_styles,
    ensure_toolwindow_ex_style, enumerate_windows_monitors, get_cursor_pos_in_window,
    handle_workstation_session_lock, resolve_target_monitor, reveal_main_overlay_window,
    set_hwnd_focusable, ClickThroughState, HitRect, HotkeyThreadHandle, NativeMonitorInfo,
    WindowCursorPos,
};
use crate::hardware_audio::{
    get_display_brightness, get_windows_autostart, get_windows_wallpaper,
    list_brightness_monitors, sample_windows_telemetry, set_display_brightness_targets,
    set_windows_autostart, set_windows_wallpaper_from_data_url, AutostartStatusDto,
    BrightnessMonitorDto, CpuTimesSample, DisplayBrightnessDto, GsmtcNowPlayingDto,
    StayAwakeManager, WasapiSessionDto, WindowsTelemetrySnapshot, WindowsWallpaperDto,
};
use crate::hotkeys::QuickActionShortcutMap;
use crate::mcp_client_config::{connect_client_default, McpConnectClientData};
use crate::mcp_runtime::{
    is_allowed_http_url, is_blocked_windows_unc_or_device_path, McpServerManager,
};
use crate::mcp_server::{McpPermissionId, McpPermissionSet};
use crate::media_service::MediaServiceHandle;
use crate::storage::{
    local_date_key_today, local_hour_slot_now, unix_timestamp_ms, AppPersistedSettings,
    LocalDatabase, PersistedAndroidBridgeConfig, PersistedMcpServerConfig, StoragePaths,
    StoredAuditEntry, StoredClipboardEntry, StoredHydrationDay, StoredNote, StoredNotification,
    StoredShelfItem, StoredTodo, MAX_NOTIFICATIONS_ROWS,
};
use crate::vault::{
    self, HelloAvailabilityData, HelloUnlockLease, HelloVerifyData, VaultError,
    VaultPromptStoreData, VaultRevokeData, VaultStatusData, VaultVerifyGeminiData,
};

#[derive(Debug, Clone, Serialize)]
pub struct IpcError {
    pub code: String,
    pub message: String,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct IpcEnvelope<T: Serialize> {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<IpcError>,
}

impl<T: Serialize> IpcEnvelope<T> {
    pub fn ok(data: T) -> Self {
        Self {
            ok: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(code: impl Into<String>, message: impl Into<String>, recoverable: bool) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(IpcError {
                code: code.into(),
                message: message.into(),
                recoverable,
            }),
        }
    }

    pub fn from_vault(res: Result<T, VaultError>) -> Self {
        match res {
            Ok(data) => Self::ok(data),
            Err(e) => Self::err(e.code, e.message, e.recoverable),
        }
    }

    pub fn from_ai(res: Result<T, AiServiceError>) -> Self {
        match res {
            Ok(data) => Self::ok(data),
            Err(e) => Self::err(e.code, e.message, e.recoverable),
        }
    }
}

static TODO_SEQ: AtomicU64 = AtomicU64::new(1);
static SHELF_SEQ: AtomicU64 = AtomicU64::new(1);

pub struct AppRuntimeState {
    pub paths: StoragePaths,
    pub settings: Arc<Mutex<AppPersistedSettings>>,
    pub settings_policy_write_lock: Arc<Mutex<()>>,
    pub hello_unlock_lease: Arc<HelloUnlockLease>,
    pub db: Arc<Mutex<LocalDatabase>>,
    pub approval: Arc<ApprovalCoordinator>,
    pub auto_deny_on_session_lock: Arc<AtomicBool>,
    pub android_outbound_tx: tokio::sync::broadcast::Sender<String>,
    pub click_through: Arc<ClickThroughState>,
    pub hotkeys: HotkeyThreadHandle,
    pub hwnd_raw: AtomicIsize,
    pub prev_cpu: Arc<Mutex<Option<CpuTimesSample>>>,
    pub stay_awake_active: Arc<AtomicBool>,
    pub stay_awake_manager: StayAwakeManager,
    pub media_service: MediaServiceHandle,
    pub gsmtc_in_flight: Arc<AtomicBool>,
    pub bridge_manager: Arc<BridgeServerManager>,
    pub mcp_manager: Arc<McpServerManager>,
    pub display_menu_items: Mutex<Vec<(i32, CheckMenuItem<tauri::Wry>)>>,
    pub tray_menu_handles: Mutex<Option<TrayMenuHandles>>,
    pub app_quitting: Arc<AtomicBool>,
}

fn save_settings_to(paths: &StoragePaths, cfg: &AppPersistedSettings) -> Result<(), String> {
    cfg.save_atomic(&paths.config_file)
}

async fn run_blocking_ipc<T, F>(task: F) -> Result<IpcEnvelope<T>, String>
where
    T: Serialize + Send + 'static,
    F: FnOnce() -> IpcEnvelope<T> + Send + 'static,
{
    Ok(match tauri::async_runtime::spawn_blocking(task).await {
        Ok(env) => env,
        Err(e) => IpcEnvelope::err(
            "INTERNAL_TASK_ERROR",
            format!("Background IPC task failed: {e}"),
            true,
        ),
    })
}

struct TauriIpcEventSink(AppHandle);

impl RuntimeEventSink for TauriIpcEventSink {
    fn emit_json(&self, event: &str, payload: serde_json::Value) {
        let _ = self.0.emit(event, payload);
    }
}

fn read_require_windows_hello(settings: &Mutex<AppPersistedSettings>) -> bool {
    settings
        .lock()
        .map(|s| s.vault_policy.require_windows_hello)
        .unwrap_or(true)
}

fn read_protect_clipboard(settings: &Mutex<AppPersistedSettings>) -> bool {
    settings
        .lock()
        .map(|s| s.face_id_hello_config.protect_clipboard)
        .unwrap_or(true)
}

fn merge_json_object(target: &mut serde_json::Value, patch: serde_json::Value) {
    match (target, patch) {
        (serde_json::Value::Object(t_map), serde_json::Value::Object(p_map)) => {
            for (k, v) in p_map {
                merge_json_object(t_map.entry(k).or_insert(serde_json::Value::Null), v);
            }
        }
        (t, p) => {
            *t = p;
        }
    }
}

mod bridge_cmds;
mod data_cmds;
mod hardware_cmds;
mod mcp_cmds;
mod tray_i18n;
mod vault_cmds;
mod window_cmds;

#[cfg(test)]
mod tests;

pub use bridge_cmds::*;
pub use data_cmds::*;
pub use hardware_cmds::*;
pub use mcp_cmds::*;
pub use tray_i18n::*;
pub use vault_cmds::*;
pub use window_cmds::*;

#[cfg(test)]
use window_cmds::apply_settings_patch_with_hello_gate;
