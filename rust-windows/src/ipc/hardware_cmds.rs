use super::*;

#[tauri::command]
pub async fn hw_get_telemetry(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<WindowsTelemetrySnapshot>, String> {
    let prev_cpu = Arc::clone(&state.prev_cpu);
    run_blocking_ipc(move || {
        let Ok(mut prev) = prev_cpu.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "CPU sample lock poisoned", false);
        };
        match sample_windows_telemetry(&mut prev) {
            Ok(snap) => IpcEnvelope::ok(snap),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn hw_set_stay_awake(
    state: State<'_, AppRuntimeState>,
    enabled: bool,
    duration_minutes: Option<u32>,
) -> Result<IpcEnvelope<bool>, String> {
    let stay_awake_manager = state.stay_awake_manager.clone();
    let outbound_tx = state.android_outbound_tx.clone();
    run_blocking_ipc(move || match stay_awake_manager.set(enabled, duration_minutes) {
        Ok(snap) => {
            if let Ok(ws_json) = serde_json::to_string(&serde_json::json!({
                "type": "stay_awake",
                "enabled": snap.enabled,
                "durationMinutes": snap.duration_minutes,
                "remainingSeconds": snap.remaining_seconds,
            })) {
                let _ = outbound_tx.send(ws_json);
            }
            IpcEnvelope::ok(snap.enabled)
        }
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_list_audio_sessions(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<Vec<WasapiSessionDto>>, String> {
    Ok(IpcEnvelope::ok(state.media_service.audio_sessions()))
}

#[tauri::command]
pub async fn hw_set_audio_session(
    state: State<'_, AppRuntimeState>,
    session_id: String,
    volume: Option<u8>,
    muted: Option<bool>,
) -> Result<IpcEnvelope<SavedData>, String> {
    let media_svc = state.media_service.clone();
    run_blocking_ipc(
        move || match media_svc.set_audio_session(&session_id, volume, muted) {
            Ok(()) => IpcEnvelope::ok(SavedData { saved: true }),
            Err(e) => IpcEnvelope::err("INVALID_PAYLOAD", e, true),
        },
    )
    .await
}

#[tauri::command]
pub async fn hw_get_now_playing(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<GsmtcNowPlayingDto>, String> {
    let np = state.media_service.now_playing();
    *state.bridge_manager.last_now_playing_handle().write().await = Some(np.clone());
    Ok(IpcEnvelope::ok(np))
}

#[tauri::command]
pub async fn hw_media_command(
    state: State<'_, AppRuntimeState>,
    command: String,
    seek_seconds: Option<u32>,
) -> Result<IpcEnvelope<bool>, String> {
    let media_svc = state.media_service.clone();
    run_blocking_ipc(move || match media_svc.send_media_command(&command, seek_seconds) {
        Ok(ok) => IpcEnvelope::ok(ok),
        Err(e) => IpcEnvelope::err("INVALID_PAYLOAD", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_list_clipboard(
    state: State<'_, AppRuntimeState>,
    limit: Option<usize>,
) -> Result<IpcEnvelope<Vec<StoredClipboardEntry>>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.list_clipboard(limit.unwrap_or(40)) {
            Ok(items) => IpcEnvelope::ok(items),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn hw_clipboard_set_pinned(
    state: State<'_, AppRuntimeState>,
    entry_id: String,
    pinned: bool,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let trimmed = entry_id.trim();
        if trimmed.is_empty() {
            return IpcEnvelope::err("INVALID_PAYLOAD", "entryId vacío", true);
        }
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.set_clipboard_pinned(trimmed, pinned) {
            Ok(updated) => IpcEnvelope::ok(SavedData { saved: updated }),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn hw_clipboard_delete(
    state: State<'_, AppRuntimeState>,
    entry_id: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let trimmed = entry_id.trim();
        if trimmed.is_empty() {
            return IpcEnvelope::err("INVALID_PAYLOAD", "entryId vacío", true);
        }
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.delete_clipboard_entry(trimmed) {
            Ok(deleted) => IpcEnvelope::ok(SavedData { saved: deleted }),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn hw_list_brightness_monitors(
    force_refresh: Option<bool>,
) -> Result<IpcEnvelope<Vec<BrightnessMonitorDto>>, String> {
    let refresh = force_refresh.unwrap_or(false);
    run_blocking_ipc(move || match list_brightness_monitors(refresh) {
        Ok(monitors) => IpcEnvelope::ok(monitors),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_get_brightness() -> Result<IpcEnvelope<DisplayBrightnessDto>, String> {
    run_blocking_ipc(move || match get_display_brightness() {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_set_brightness(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    percent: u8,
    target_ids: Option<Vec<String>>,
) -> Result<IpcEnvelope<DisplayBrightnessDto>, String> {
    let outbound_tx = state.android_outbound_tx.clone();
    run_blocking_ipc(
        move || match set_display_brightness_targets(percent, target_ids.as_deref()) {
            Ok(dto) => {
                crate::hardware_audio::update_cached_brightness_percent(Some(dto.percent));
                if let Some(ws_json) = crate::bridge_server::build_brightness_ws_json(dto.percent) {
                    let _ = outbound_tx.send(ws_json);
                }
                TauriIpcEventSink(app).emit_json("brightness:updated", serde_json::json!(&dto));
                IpcEnvelope::ok(dto)
            }
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        },
    )
    .await
}

#[tauri::command]
pub async fn hw_get_windows_wallpaper() -> Result<IpcEnvelope<WindowsWallpaperDto>, String> {
    run_blocking_ipc(move || match get_windows_wallpaper() {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_set_windows_wallpaper(
    data_url: String,
    name: String,
) -> Result<IpcEnvelope<WindowsWallpaperDto>, String> {
    run_blocking_ipc(move || match set_windows_wallpaper_from_data_url(&data_url, &name) {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(e) => IpcEnvelope::err("INVALID_PAYLOAD", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_get_autostart() -> Result<IpcEnvelope<AutostartStatusDto>, String> {
    run_blocking_ipc(move || match get_windows_autostart() {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn hw_set_autostart(
    enabled: bool,
) -> Result<IpcEnvelope<AutostartStatusDto>, String> {
    run_blocking_ipc(move || match set_windows_autostart(enabled) {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    })
    .await
}

#[tauri::command]
pub async fn dictation_inject_text(
    text: String,
    keep_clipboard_backup: Option<bool>,
) -> Result<IpcEnvelope<crate::text_injector::DictationInjectResult>, String> {
    let keep_backup = keep_clipboard_backup.unwrap_or(false);
    run_blocking_ipc(move || {
        let res = crate::text_injector::inject_dictation_text(&text, keep_backup);
        IpcEnvelope::ok(res)
    })
    .await
}

// ============================================================================
// Domain 7 — Bidirectional Notes, Shelf & Pomodoro Sync (`notes_*`, `shelf_*`, `bridge_sync_pomodoro_state`)
// ============================================================================

