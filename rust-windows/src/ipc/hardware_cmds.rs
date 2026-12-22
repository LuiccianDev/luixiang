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

pub(super) fn map_stay_awake_envelope(
    res: Result<crate::hardware_audio::StayAwakeStateSnapshot, String>,
    outbound_tx: &tokio::sync::broadcast::Sender<String>,
) -> IpcEnvelope<bool> {
    match res {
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
    }
}

pub(super) fn map_audio_session_envelope(res: Result<(), String>) -> IpcEnvelope<SavedData> {
    match res {
        Ok(()) => IpcEnvelope::ok(SavedData { saved: true }),
        Err(e) => IpcEnvelope::err("INVALID_PAYLOAD", e, true),
    }
}

pub(super) fn map_media_command_envelope(res: Result<bool, String>) -> IpcEnvelope<bool> {
    match res {
        Ok(ok) => IpcEnvelope::ok(ok),
        Err(e) => IpcEnvelope::err("INVALID_PAYLOAD", e, true),
    }
}

pub(super) fn clipboard_list_envelope(
    db: &Mutex<LocalDatabase>,
    limit: Option<usize>,
) -> IpcEnvelope<Vec<StoredClipboardEntry>> {
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.list_clipboard(limit.unwrap_or(40)) {
        Ok(items) => IpcEnvelope::ok(items),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn clipboard_set_pinned_envelope(
    db: &Mutex<LocalDatabase>,
    entry_id: &str,
    pinned: bool,
) -> IpcEnvelope<SavedData> {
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
}

pub(super) fn clipboard_delete_envelope(
    db: &Mutex<LocalDatabase>,
    entry_id: &str,
) -> IpcEnvelope<SavedData> {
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
}

#[tauri::command]
pub async fn hw_set_stay_awake(
    state: State<'_, AppRuntimeState>,
    enabled: bool,
    duration_minutes: Option<u32>,
) -> Result<IpcEnvelope<bool>, String> {
    let stay_awake_manager = state.stay_awake_manager.clone();
    let outbound_tx = state.android_outbound_tx.clone();
    run_blocking_ipc(move || {
        map_stay_awake_envelope(stay_awake_manager.set(enabled, duration_minutes), &outbound_tx)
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
    run_blocking_ipc(move || {
        map_audio_session_envelope(media_svc.set_audio_session(&session_id, volume, muted))
    })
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
    run_blocking_ipc(move || {
        map_media_command_envelope(media_svc.send_media_command(&command, seek_seconds))
    })
    .await
}

#[tauri::command]
pub async fn hw_list_clipboard(
    state: State<'_, AppRuntimeState>,
    limit: Option<usize>,
) -> Result<IpcEnvelope<Vec<StoredClipboardEntry>>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || clipboard_list_envelope(&db, limit)).await
}

#[tauri::command]
pub async fn hw_clipboard_set_pinned(
    state: State<'_, AppRuntimeState>,
    entry_id: String,
    pinned: bool,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || clipboard_set_pinned_envelope(&db, &entry_id, pinned)).await
}

#[tauri::command]
pub async fn hw_clipboard_delete(
    state: State<'_, AppRuntimeState>,
    entry_id: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || clipboard_delete_envelope(&db, &entry_id)).await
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
    percent: u8,
    target_ids: Option<Vec<String>>,
) -> Result<IpcEnvelope<DisplayBrightnessDto>, String> {
    run_blocking_ipc(
        move || match set_display_brightness_targets(percent, target_ids.as_deref()) {
            Ok(dto) => {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stay_awake_audio_and_media_helpers_map_success_and_error_envelopes() {
        let (tx, mut rx) = tokio::sync::broadcast::channel(8);
        let snap = crate::hardware_audio::StayAwakeStateSnapshot {
            enabled: true,
            duration_minutes: 45,
            remaining_seconds: 2700,
        };
        let ok_awake = map_stay_awake_envelope(Ok(snap), &tx);
        assert!(ok_awake.ok);
        assert_eq!(ok_awake.data, Some(true));
        let ws_msg = rx.try_recv().expect("stay_awake broadcast");
        assert!(ws_msg.contains("\"type\":\"stay_awake\""));
        assert!(ws_msg.contains("\"durationMinutes\":45"));

        let err_awake = map_stay_awake_envelope(Err("driver error".to_string()), &tx);
        assert!(!err_awake.ok);
        assert_eq!(
            err_awake.error.as_ref().map(|e| e.code.as_str()),
            Some("STORAGE_IO_ERROR")
        );

        let ok_audio = map_audio_session_envelope(Ok(()));
        assert!(ok_audio.ok);
        assert_eq!(ok_audio.data.as_ref().map(|d| d.saved), Some(true));

        let err_audio = map_audio_session_envelope(Err("unknown session".to_string()));
        assert!(!err_audio.ok);
        assert_eq!(
            err_audio.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let ok_media = map_media_command_envelope(Ok(true));
        assert!(ok_media.ok);
        assert_eq!(ok_media.data, Some(true));

        let err_media = map_media_command_envelope(Err("bad command".to_string()));
        assert!(!err_media.ok);
        assert_eq!(
            err_media.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );
    }

    #[test]
    fn clipboard_helpers_validate_ids_and_persist_pin_and_delete() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-hw-clip-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let db = Mutex::new(LocalDatabase::open(&dir.join("hw_clip.db")).expect("open db"));

        let blank_pin = clipboard_set_pinned_envelope(&db, "   ", true);
        assert!(!blank_pin.ok);
        assert_eq!(
            blank_pin.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let blank_del = clipboard_delete_envelope(&db, "");
        assert!(!blank_del.ok);
        assert_eq!(
            blank_del.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let inserted = db
            .lock()
            .unwrap()
            .insert_clipboard_if_allowed("clip-1", "text", "hello world", false, &["CF_UNICODETEXT"])
            .expect("insert");
        assert!(inserted);

        let listed = clipboard_list_envelope(&db, Some(10));
        assert!(listed.ok);
        assert_eq!(listed.data.as_ref().map(|v| v.len()), Some(1));

        let pinned = clipboard_set_pinned_envelope(&db, " clip-1 ", true);
        assert!(pinned.ok);
        assert_eq!(pinned.data.as_ref().map(|d| d.saved), Some(true));

        let deleted = clipboard_delete_envelope(&db, "clip-1");
        assert!(deleted.ok);
        assert_eq!(deleted.data.as_ref().map(|d| d.saved), Some(true));

        let listed_after = clipboard_list_envelope(&db, None);
        assert!(listed_after.ok);
        assert_eq!(listed_after.data.as_ref().map(|v| v.len()), Some(0));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

// ============================================================================
// Domain 7 — Bidirectional Notes, Shelf & Pomodoro Sync (`notes_*`, `shelf_*`, `bridge_sync_pomodoro_state`)
// ============================================================================

