use super::*;

/// Synchronizes Tao window focusability and Win32 `WS_EX_NOACTIVATE` while preserving `WS_EX_TOOLWINDOW`.
pub fn apply_window_focusable(
    app: &AppHandle,
    window: &WebviewWindow,
    hwnd_raw: isize,
    focusable: bool,
) {
    let win_clone = window.clone();
    let _ = app.run_on_main_thread(move || {
        set_hwnd_focusable(hwnd_raw, focusable);
        let _ = win_clone.set_focusable(focusable);
        if focusable {
            let _ = win_clone.set_focus();
        }
        ensure_toolwindow_ex_style(hwnd_raw);
    });
}

// ============================================================================
// Domain 5 — Zero-Payload Audit (`audit_*`), Settings (`notch_*`) & Window Click-Through (`window_*`)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditListData {
    pub entries: Vec<StoredAuditEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClearedData {
    pub cleared: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedData {
    pub saved: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncHotkeysData {
    pub registered: Vec<String>,
    pub failed: Vec<String>,
}

pub(super) fn audit_list_in_db(
    db: &Mutex<LocalDatabase>,
    channel: Option<&str>,
    outcome: Option<&str>,
    limit: Option<usize>,
) -> IpcEnvelope<AuditListData> {
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.list_audit(
        channel.unwrap_or("all"),
        outcome.unwrap_or("all"),
        limit.unwrap_or(200),
    ) {
        Ok(entries) => IpcEnvelope::ok(AuditListData { entries }),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn audit_clear_in_db(db: &Mutex<LocalDatabase>) -> IpcEnvelope<ClearedData> {
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.clear_audit() {
        Ok(()) => IpcEnvelope::ok(ClearedData { cleared: true }),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn audit_record_in_db(
    db: &Mutex<LocalDatabase>,
    channel: &str,
    client: &str,
    action: &str,
    outcome: &str,
) -> IpcEnvelope<StoredAuditEntry> {
    let parsed_channel = match channel {
        "mcp" => CommandChannel::Mcp,
        "android" => CommandChannel::Android,
        _ => return IpcEnvelope::err("INVALID_PAYLOAD", "Canal de auditoría inválido", true),
    };
    let parsed_outcome = match outcome {
        "ok" => AuditOutcome::Ok,
        "denied" => AuditOutcome::Denied,
        "expired" => AuditOutcome::Expired,
        "blocked" => AuditOutcome::Blocked,
        _ => return IpcEnvelope::err("INVALID_PAYLOAD", "Outcome de auditoría inválido", true),
    };

    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.append_audit(parsed_channel, client, action, parsed_outcome) {
        Ok(entry) => IpcEnvelope::ok(entry),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn validate_settings_relay(
    target: &str,
    event_name: &str,
) -> Result<(), IpcEnvelope<SavedData>> {
    if !matches!(target, "main" | "settings") {
        return Err(IpcEnvelope::err(
            "INVALID_TARGET",
            "Unsupported relay target",
            true,
        ));
    }
    if !event_name.starts_with("settings:") {
        return Err(IpcEnvelope::err(
            "INVALID_EVENT",
            "Unsupported relay event",
            true,
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn audit_list(
    state: State<'_, AppRuntimeState>,
    channel: Option<String>,
    outcome: Option<String>,
    limit: Option<usize>,
) -> Result<IpcEnvelope<AuditListData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        audit_list_in_db(&db, channel.as_deref(), outcome.as_deref(), limit)
    })
    .await
}

#[tauri::command]
pub async fn audit_clear(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<ClearedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || audit_clear_in_db(&db)).await
}

#[tauri::command]
pub async fn audit_record(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    channel: String,
    client: String,
    action: String,
    outcome: String,
) -> Result<IpcEnvelope<StoredAuditEntry>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let env = audit_record_in_db(&db, &channel, &client, &action, &outcome);
        if let Some(ref entry) = env.data {
            let _ = app.emit("audit:entry_appended", serde_json::json!({ "entry": entry }));
        }
        env
    })
    .await
}

#[tauri::command]
pub async fn notch_get_settings(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<AppPersistedSettings>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        let Ok(cfg) = settings.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
        };
        IpcEnvelope::ok(cfg.clone())
    })
    .await
}

pub(super) fn apply_settings_patch_with_hello_gate<F>(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    patch: serde_json::Value,
    hello_verifier: F,
) -> IpcEnvelope<SavedData>
where
    F: FnOnce(&str) -> Result<HelloVerifyData, VaultError>,
{
    let needs_hello_verification = {
        let Ok(cfg) = settings.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
        };
        let Ok(mut current_val) = serde_json::to_value(&*cfg) else {
            return IpcEnvelope::err("INVALID_PAYLOAD", "Failed to serialize settings", true);
        };
        merge_json_object(&mut current_val, patch.clone());
        let Ok(mut preview_next) = serde_json::from_value::<AppPersistedSettings>(current_val) else {
            return IpcEnvelope::err("INVALID_PAYLOAD", "Invalid AppPersistedSettings patch", true);
        };
        preview_next.enforce_invariants();
        cfg.vault_policy.require_windows_hello && !preview_next.vault_policy.require_windows_hello
    };

    if needs_hello_verification {
        match hello_verifier("Desactivar protección Windows Hello para la bóveda DPAPI") {
            Ok(res) if res.verified => {}
            Ok(_) => {
                return IpcEnvelope::err(
                    "VAULT_HELLO_CANCELLED",
                    "Se requiere verificación de Windows Hello para desactivar esta protección.",
                    true,
                );
            }
            Err(err) => {
                return IpcEnvelope::err(err.code, err.message, err.recoverable);
            }
        }
    }

    let Ok(mut cfg) = settings.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
    };
    let Ok(mut current_val) = serde_json::to_value(&*cfg) else {
        return IpcEnvelope::err("INVALID_PAYLOAD", "Failed to serialize settings", true);
    };
    merge_json_object(&mut current_val, patch);
    let Ok(mut next) = serde_json::from_value::<AppPersistedSettings>(current_val) else {
        return IpcEnvelope::err("INVALID_PAYLOAD", "Invalid AppPersistedSettings patch", true);
    };
    next.enforce_invariants();
    if let Err(e) = save_settings_to(paths, &next) {
        return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
    }
    *cfg = next;
    IpcEnvelope::ok(SavedData { saved: true })
}

#[tauri::command]
pub async fn notch_patch_settings(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    patch: serde_json::Value,
) -> Result<IpcEnvelope<SavedData>, String> {
    let should_refresh_tray = patch.get("language").is_some();
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let envelope = run_blocking_ipc(move || {
        apply_settings_patch_with_hello_gate(
            &settings,
            &paths,
            patch,
            vault::request_windows_hello_verification,
        )
    })
    .await?;

    if envelope.ok && should_refresh_tray {
        let active_language = state
            .settings
            .lock()
            .ok()
            .and_then(|cfg| cfg.language.clone());
        let app_for_tray = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(runtime_state) = app_for_tray.try_state::<AppRuntimeState>() {
                if let Ok(guard) = runtime_state.tray_menu_handles.lock() {
                    if let Some(handles) = guard.as_ref() {
                        apply_tray_menu_language(handles, active_language.as_deref());
                    }
                }
            }
        });
    }

    Ok(envelope)
}

#[tauri::command]
pub async fn notch_sync_hotkeys(
    state: State<'_, AppRuntimeState>,
    shortcuts: QuickActionShortcutMap,
) -> Result<IpcEnvelope<SyncHotkeysData>, String> {
    let hotkeys = state.hotkeys.clone();
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    run_blocking_ipc(move || {
        let (registered, failed) = hotkeys.sync_hotkeys(shortcuts.clone());
        if let Ok(mut cfg) = settings.lock() {
            cfg.shortcuts = shortcuts;
            let _ = save_settings_to(&paths, &cfg);
        }
        IpcEnvelope::ok(SyncHotkeysData { registered, failed })
    })
    .await
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitRegionsPayload {
    pub rects: Vec<HitRect>,
    pub full_capture: bool,
    #[serde(default)]
    pub top_rects: Option<Vec<HitRect>>,
}

#[tauri::command]
pub fn window_set_hit_regions(
    state: State<'_, AppRuntimeState>,
    payload: HitRegionsPayload,
) -> IpcEnvelope<SavedData> {
    match payload.top_rects {
        Some(top) => state
            .click_through
            .update_regions_with_top(payload.rects, top, payload.full_capture),
        None => state
            .click_through
            .update_regions(payload.rects, payload.full_capture),
    }
    IpcEnvelope::ok(SavedData { saved: true })
}

#[tauri::command]
pub fn window_set_focusable(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppRuntimeState>,
    focusable: bool,
) -> IpcEnvelope<SavedData> {
    let hwnd = state.hwnd_raw.load(Ordering::Acquire);
    apply_window_focusable(&app, &window, hwnd, focusable);
    IpcEnvelope::ok(SavedData { saved: true })
}

#[tauri::command]
pub fn window_get_cursor_pos(
    state: State<'_, AppRuntimeState>,
) -> IpcEnvelope<WindowCursorPos> {
    let hwnd = state.hwnd_raw.load(Ordering::Acquire);
    match get_cursor_pos_in_window(hwnd) {
        Some(pos) => IpcEnvelope::ok(pos),
        None => IpcEnvelope::err(
            "CURSOR_POS_UNAVAILABLE",
            "No se pudo leer la posición global del cursor en Windows.",
            true,
        ),
    }
}

#[tauri::command]
pub fn window_set_compact_idle_strip(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    compact: bool,
) -> IpcEnvelope<SavedData> {
    state.click_through.set_compact_idle_strip(compact);
    let hwnd = state.hwnd_raw.load(Ordering::Acquire);
    let target = state.click_through.active_monitor().unwrap_or_else(|| {
        let monitors = enumerate_windows_monitors();
        resolve_target_monitor(&monitors, -1)
    });
    let _ = app.run_on_main_thread(move || {
        apply_notch_compact_top_strip(hwnd, &target, compact);
    });
    IpcEnvelope::ok(SavedData { saved: true })
}

#[tauri::command]
pub fn window_reveal_main(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
) -> IpcEnvelope<SavedData> {
    let hwnd = state.hwnd_raw.load(Ordering::Acquire);
    reveal_main_overlay_window(&app, hwnd, &state.click_through, "ipc");
    IpcEnvelope::ok(SavedData { saved: true })
}

#[tauri::command]
pub fn window_set_cursor_gaze_enabled(
    state: State<'_, AppRuntimeState>,
    enabled: bool,
) -> IpcEnvelope<SavedData> {
    state.click_through.set_cursor_gaze_enabled(enabled);
    IpcEnvelope::ok(SavedData { saved: true })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorChangedPayload {
    pub display_index: i32,
    pub active_monitor: NativeMonitorInfo,
    pub monitors: Vec<NativeMonitorInfo>,
}

pub fn switch_active_monitor(
    app: &AppHandle,
    state: &AppRuntimeState,
    display_index: i32,
) -> Result<MonitorChangedPayload, String> {
    let monitors = enumerate_windows_monitors();
    let target = resolve_target_monitor(&monitors, display_index);
    let normalized_index = if display_index < 0 {
        -1
    } else if (display_index as usize) < monitors.len() {
        display_index
    } else {
        target.index as i32
    };

    state.click_through.set_active_monitor(target.clone());
    let compact = state.click_through.is_compact_idle_strip();
    let hwnd = state.hwnd_raw.load(Ordering::Acquire);
    let target_for_ui = target.clone();
    let _ = app.run_on_main_thread(move || {
        if compact {
            apply_notch_compact_top_strip(hwnd, &target_for_ui, true);
        } else {
            apply_notch_monitor_placement(hwnd, &target_for_ui);
        }
    });

    {
        let Ok(mut cfg) = state.settings.lock() else {
            return Err("Settings lock poisoned".to_string());
        };
        cfg.shell.display_index = normalized_index;
        save_settings_to(&state.paths, &cfg)?;
    }

    if let Ok(items) = state.display_menu_items.lock() {
        for (item_idx, item) in items.iter() {
            let _ = item.set_checked(*item_idx == normalized_index);
        }
    }

    let payload = MonitorChangedPayload {
        display_index: normalized_index,
        active_monitor: target,
        monitors,
    };
    let _ = app.emit("notch:monitor_changed", &payload);
    Ok(payload)
}

#[tauri::command]
pub async fn window_list_monitors() -> Result<IpcEnvelope<Vec<NativeMonitorInfo>>, String> {
    run_blocking_ipc(move || IpcEnvelope::ok(enumerate_windows_monitors())).await
}

#[tauri::command]
pub async fn window_set_monitor(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    display_index: i32,
) -> Result<IpcEnvelope<MonitorChangedPayload>, String> {
    match switch_active_monitor(&app, &state, display_index) {
        Ok(payload) => Ok(IpcEnvelope::ok(payload)),
        Err(e) => Ok(IpcEnvelope::err("STORAGE_IO_ERROR", e, true)),
    }
}

pub fn build_settings_window_url(
    initial_tab: Option<&str>,
    trigger_calibration: bool,
    visible_on_create: bool,
) -> String {
    let mut url = "index.html?window=settings".to_string();
    if let Some(tab) = initial_tab {
        let sanitized: String = tab
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if !sanitized.is_empty() {
            url.push_str("&tab=");
            url.push_str(&sanitized);
        }
    }
    if trigger_calibration {
        url.push_str("&calibrate=1");
    }
    if !visible_on_create {
        url.push_str("&hidden=1");
    }
    url
}

pub fn ensure_settings_window(
    app: &AppHandle,
    initial_tab: Option<String>,
    trigger_calibration: bool,
    visible_on_create: bool,
) -> Result<(), String> {
    use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

    if let Some(existing) = app.get_webview_window("settings") {
        if visible_on_create {
            let _ = existing.unminimize();
            let _ = existing.show();
            let _ = existing.set_focus();
            let _ = app.emit_to(
                "settings",
                "settings:visibility",
                serde_json::json!({ "visible": true }),
            );
            let _ = app.emit_to(
                "main",
                "notch:settings_window_opened",
                serde_json::json!({ "initialTab": initial_tab }),
            );
            if initial_tab.is_some() || trigger_calibration {
                let _ = app.emit_to(
                    "settings",
                    "settings:focus_tab",
                    serde_json::json!({
                        "initialTab": initial_tab,
                        "triggerCalibration": trigger_calibration,
                    }),
                );
            }
        }
        return Ok(());
    }

    let url = build_settings_window_url(
        initial_tab.as_deref(),
        trigger_calibration,
        visible_on_create,
    );

    let mut builder = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title("Configuración de Luixiang")
        .inner_size(960.0, 680.0)
        .min_inner_size(740.0, 520.0)
        .decorations(false)
        .resizable(true)
        .transparent(false)
        .background_color(tauri::window::Color(6, 7, 10, 255))
        .shadow(true)
        .always_on_top(false)
        .skip_taskbar(false)
        .visible(visible_on_create)
        .center();

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder
            .icon(icon)
            .map_err(|e| format!("Failed to set settings icon: {e}"))?;
    }

    let win = builder
        .build()
        .map_err(|e| format!("Failed to create settings window: {e}"))?;

    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        apply_settings_window_styles(hwnd.0 as isize);
    }
    crate::desktop_window::configure_webview2_media_permissions(&win);

    let app_for_events = app.clone();
    win.on_window_event(move |event| match event {
        WindowEvent::Destroyed => {
            let _ = app_for_events.emit_to(
                "main",
                "notch:settings_window_closed",
                serde_json::json!({}),
            );
        }
        _ => {}
    });

    if visible_on_create {
        let _ = app.emit_to(
            "settings",
            "settings:visibility",
            serde_json::json!({ "visible": true }),
        );
        let _ = app.emit_to(
            "main",
            "notch:settings_window_opened",
            serde_json::json!({ "initialTab": initial_tab }),
        );
    }

    Ok(())
}

pub fn open_or_focus_settings_window(
    app: &AppHandle,
    initial_tab: Option<String>,
    trigger_calibration: bool,
) -> Result<(), String> {
    ensure_settings_window(app, initial_tab, trigger_calibration, true)
}

pub fn close_settings_window(app: &AppHandle) {
    use tauri::Manager;
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.destroy();
    }
    let _ = app.emit_to(
        "main",
        "notch:settings_window_closed",
        serde_json::json!({}),
    );
}

#[tauri::command]
pub async fn window_open_settings(
    app: AppHandle,
    initial_tab: Option<String>,
    trigger_calibration: Option<bool>,
) -> Result<IpcEnvelope<SavedData>, String> {
    let app_clone = app.clone();
    let cal = trigger_calibration.unwrap_or(false);
    let _ = app.run_on_main_thread(move || {
        let _ = open_or_focus_settings_window(&app_clone, initial_tab, cal);
    });
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}

#[tauri::command]
pub async fn window_close_settings(app: AppHandle) -> Result<IpcEnvelope<SavedData>, String> {
    let app_clone = app.clone();
    let _ = app.run_on_main_thread(move || {
        close_settings_window(&app_clone);
    });
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}

#[tauri::command]
pub async fn window_settings_control(
    app: AppHandle,
    action: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    use tauri::Manager;
    let app_clone = app.clone();
    let _ = app.run_on_main_thread(move || {
        if action == "close" {
            close_settings_window(&app_clone);
            return;
        }
        let Some(win) = app_clone.get_webview_window("settings") else {
            return;
        };
        match action.as_str() {
            "start_dragging" => {
                let _ = win.start_dragging();
            }
            "minimize" => {
                let _ = win.minimize();
            }
            "toggle_maximize" => {
                if win.is_maximized().unwrap_or(false) {
                    let _ = win.unmaximize();
                } else {
                    let _ = win.maximize();
                }
            }
            _ => {}
        }
    });
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}

#[tauri::command]
pub async fn window_settings_relay(
    app: AppHandle,
    target: String,
    event_name: String,
    payload: serde_json::Value,
) -> Result<IpcEnvelope<SavedData>, String> {
    use tauri::Manager;
    if let Err(env) = validate_settings_relay(&target, &event_name) {
        return Ok(env);
    }
    if target == "settings" && app.get_webview_window("settings").is_none() {
        return Ok(IpcEnvelope::ok(SavedData { saved: false }));
    }
    let _ = app.emit_to(target.as_str(), &event_name, payload);
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_helpers_validate_channel_and_outcome_and_roundtrip_db() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-win-audit-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let db = Mutex::new(LocalDatabase::open(&dir.join("audit.db")).expect("open db"));

        let bad_channel = audit_record_in_db(&db, "unknown", "client", "act", "ok");
        assert!(!bad_channel.ok);
        assert_eq!(
            bad_channel.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let bad_outcome = audit_record_in_db(&db, "mcp", "client", "act", "weird");
        assert!(!bad_outcome.ok);
        assert_eq!(
            bad_outcome.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let rec = audit_record_in_db(&db, "mcp", "Claude", "shelf_list", "ok");
        assert!(rec.ok);
        assert_eq!(rec.data.as_ref().map(|e| e.action.as_str()), Some("shelf_list"));

        let listed = audit_list_in_db(&db, Some("mcp"), Some("ok"), Some(10));
        assert!(listed.ok);
        assert_eq!(listed.data.as_ref().map(|d| d.entries.len()), Some(1));

        let cleared = audit_clear_in_db(&db);
        assert!(cleared.ok);
        assert_eq!(cleared.data.as_ref().map(|d| d.cleared), Some(true));

        let empty = audit_list_in_db(&db, None, None, None);
        assert!(empty.ok);
        assert_eq!(empty.data.as_ref().map(|d| d.entries.len()), Some(0));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validate_settings_relay_accepts_main_and_settings_and_rejects_invalid() {
        assert!(validate_settings_relay("main", "settings:updated").is_ok());
        assert!(validate_settings_relay("settings", "settings:tab").is_ok());

        let bad_target = validate_settings_relay("popup", "settings:updated").unwrap_err();
        assert!(!bad_target.ok);
        assert_eq!(
            bad_target.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_TARGET")
        );

        let bad_event = validate_settings_relay("main", "evil:event").unwrap_err();
        assert!(!bad_event.ok);
        assert_eq!(
            bad_event.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_EVENT")
        );
    }
}

// ============================================================================
// Domain 6 — Live Windows Hardware (Telemetry, Stay Awake, WASAPI, GSMTC, Clipboard)
// ============================================================================

