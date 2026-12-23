use super::*;

#[tauri::command]
pub async fn notes_list(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<Vec<StoredNote>>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.list_notes() {
            Ok(notes) => IpcEnvelope::ok(notes),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

pub(super) fn upsert_note_in_db(
    db: &Mutex<LocalDatabase>,
    note_id: &str,
    title: &str,
    body: &str,
    pinned: bool,
) -> IpcEnvelope<Vec<StoredNote>> {
    let id = if note_id.trim().is_empty() {
        format!("note-{}", unix_timestamp_ms())
    } else {
        note_id.trim().to_string()
    };
    let note = StoredNote {
        note_id: id,
        title: title.trim().to_string(),
        body: body.trim().to_string(),
        pinned,
        updated_at_ms: unix_timestamp_ms(),
    };
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    if let Err(e) = guard.upsert_note(&note) {
        return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
    }
    match guard.list_notes() {
        Ok(notes) => IpcEnvelope::ok(notes),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn upsert_todo_in_db(
    db: &Mutex<LocalDatabase>,
    todo_id: Option<&str>,
    text: &str,
    done: bool,
) -> IpcEnvelope<StoredTodo> {
    let clean_text = text.trim().to_string();
    if clean_text.is_empty() {
        return IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "El texto de la tarea no puede estar vacío",
            true,
        );
    }
    let id = todo_id
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            let seq = TODO_SEQ.fetch_add(1, Ordering::Relaxed);
            format!("todo-{}-{seq}", unix_timestamp_ms())
        });
    let candidate = StoredTodo {
        todo_id: id.clone(),
        text: clean_text,
        done,
        created_at_ms: unix_timestamp_ms(),
    };
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    if let Err(e) = guard.upsert_todo(&candidate) {
        return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
    }
    match guard.get_todo(&id) {
        Ok(Some(saved)) => IpcEnvelope::ok(saved),
        Ok(None) => IpcEnvelope::ok(candidate),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn delete_todo_in_db(
    db: &Mutex<LocalDatabase>,
    todo_id: &str,
) -> IpcEnvelope<SavedData> {
    let trimmed = todo_id.trim();
    if trimmed.is_empty() {
        return IpcEnvelope::err("INVALID_PAYLOAD", "todoId vacío", true);
    }
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.delete_todo(trimmed) {
        Ok(deleted) => IpcEnvelope::ok(SavedData { saved: deleted }),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

pub(super) fn add_hydration_in_db(
    db: &Mutex<LocalDatabase>,
    amount_ml: u32,
    hour_slot: Option<&str>,
    goal_ml: Option<u32>,
) -> IpcEnvelope<StoredHydrationDay> {
    if amount_ml == 0 {
        return IpcEnvelope::err("INVALID_PAYLOAD", "amount_ml debe ser mayor que 0", true);
    }
    let today = local_date_key_today();
    let slot = hour_slot
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(local_hour_slot_now);
    let Ok(guard) = db.lock() else {
        return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
    };
    match guard.add_hydration(&today, &slot, amount_ml, goal_ml) {
        Ok(day) => IpcEnvelope::ok(day),
        Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
    }
}

#[tauri::command]
pub async fn notes_upsert(
    state: State<'_, AppRuntimeState>,
    note_id: String,
    title: String,
    body: String,
    pinned: bool,
) -> Result<IpcEnvelope<Vec<StoredNote>>, String> {
    let db = Arc::clone(&state.db);
    let outbound_tx = state.android_outbound_tx.clone();
    run_blocking_ipc(move || {
        let env = upsert_note_in_db(&db, &note_id, &title, &body, pinned);
        if let Some(ref notes) = env.data {
            if let Ok(sync_json) = serde_json::to_string(&serde_json::json!({
                "type": "notes_sync",
                "notes": notes,
            })) {
                let _ = outbound_tx.send(sync_json);
            }
        }
        env
    })
    .await
}

#[tauri::command]
pub async fn notes_delete(
    state: State<'_, AppRuntimeState>,
    note_id: String,
) -> Result<IpcEnvelope<Vec<StoredNote>>, String> {
    let db = Arc::clone(&state.db);
    let outbound_tx = state.android_outbound_tx.clone();
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        if let Err(e) = guard.delete_note(note_id.trim()) {
            return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
        }
        match guard.list_notes() {
            Ok(notes) => {
                if let Ok(sync_json) = serde_json::to_string(&serde_json::json!({
                    "type": "notes_sync",
                    "notes": notes,
                })) {
                    let _ = outbound_tx.send(sync_json);
                }
                IpcEnvelope::ok(notes)
            }
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn shelf_list(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<Vec<StoredShelfItem>>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.list_shelf_items() {
            Ok(items) => IpcEnvelope::ok(items),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn shelf_upsert(
    state: State<'_, AppRuntimeState>,
    item_id: Option<String>,
    kind: String,
    title: String,
    ref_value: String,
) -> Result<IpcEnvelope<StoredShelfItem>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let now_ms = unix_timestamp_ms();
        let resolved_id = item_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                let seq = SHELF_SEQ.fetch_add(1, Ordering::Relaxed);
                format!("sh-{now_ms}-{seq}")
            });
        let item = StoredShelfItem {
            item_id: resolved_id,
            kind: kind.trim().to_string(),
            title: title.trim().to_string(),
            ref_value: ref_value.trim().to_string(),
            added_at_ms: now_ms,
        };
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.upsert_shelf_item(&item) {
            Ok(()) => IpcEnvelope::ok(item),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn shelf_delete(
    state: State<'_, AppRuntimeState>,
    item_id: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.delete_shelf_item(item_id.trim()) {
            Ok(_) => IpcEnvelope::ok(SavedData { saved: true }),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn todos_list(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<Vec<StoredTodo>>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.list_todos() {
            Ok(items) => IpcEnvelope::ok(items),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn todos_upsert(
    state: State<'_, AppRuntimeState>,
    todo_id: Option<String>,
    text: String,
    done: bool,
) -> Result<IpcEnvelope<StoredTodo>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || upsert_todo_in_db(&db, todo_id.as_deref(), &text, done)).await
}

#[tauri::command]
pub async fn todos_delete(
    state: State<'_, AppRuntimeState>,
    todo_id: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || delete_todo_in_db(&db, &todo_id)).await
}

#[tauri::command]
pub async fn water_get_today(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<StoredHydrationDay>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let today = local_date_key_today();
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.get_hydration_day(&today) {
            Ok(day) => IpcEnvelope::ok(day),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn water_add(
    state: State<'_, AppRuntimeState>,
    amount_ml: u32,
    hour_slot: Option<String>,
    goal_ml: Option<u32>,
) -> Result<IpcEnvelope<StoredHydrationDay>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || add_hydration_in_db(&db, amount_ml, hour_slot.as_deref(), goal_ml))
        .await
}

#[tauri::command]
pub async fn water_reset(
    state: State<'_, AppRuntimeState>,
    goal_ml: Option<u32>,
) -> Result<IpcEnvelope<StoredHydrationDay>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let today = local_date_key_today();
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.reset_hydration_day(&today, goal_ml) {
            Ok(day) => IpcEnvelope::ok(day),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

// ============================================================================
// Domain 8 — Native Gemini AI (`ai_transcribe_audio`, `ai_ask`)
// ============================================================================

#[tauri::command]
pub async fn ai_transcribe_audio(
    base64_audio: String,
    mime_type: String,
    file_name: Option<String>,
    agent_mode: String,
    duration_sec: u32,
) -> Result<IpcEnvelope<AiTranscribeData>, String> {
    let res = transcribe_audio_native(base64_audio, mime_type, file_name, agent_mode, duration_sec)
        .await;
    Ok(IpcEnvelope::from_ai(res))
}

#[tauri::command]
pub async fn ai_ask(
    state: State<'_, AppRuntimeState>,
    prompt: String,
    agent_mode: String,
    profile: Option<String>,
) -> Result<IpcEnvelope<AiAskData>, String> {
    let effective_profile = profile.or_else(|| {
        state
            .settings
            .lock()
            .ok()
            .map(|cfg| cfg.vault_policy.ask_ai_profile.clone())
    });
    let res = ask_ai_native(prompt, agent_mode, effective_profile).await;
    Ok(IpcEnvelope::from_ai(res))
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTargetData {
    pub opened: bool,
    pub kind: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidatedOpenTarget {
    HttpUrl(String),
    LocalFile(std::path::PathBuf),
    LocalDir(std::path::PathBuf),
}

fn strip_win32_verbatim_prefix(path: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let s = path.to_string_lossy();
    let lower = s.to_ascii_lowercase();
    if lower.starts_with(r"\\?\unc\") || lower.starts_with("//?/unc/") {
        return Err("UNC network paths are forbidden".to_string());
    }
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        return Ok(std::path::PathBuf::from(stripped));
    }
    Ok(path.to_path_buf())
}

pub(crate) fn has_explicit_non_drive_scheme(raw: &str) -> bool {
    if raw.contains("://") {
        return true;
    }
    if let Some(colon_idx) = raw.find(':') {
        // Windows drive letter like `C:\...` or `D:/...` has colon at index 1.
        if colon_idx == 1 && raw.as_bytes()[0].is_ascii_alphabetic() {
            return false;
        }
        let prefix = &raw[..colon_idx];
        if !prefix.is_empty()
            && prefix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        {
            return true;
        }
    }
    false
}

pub fn classify_and_validate_open_target(raw: &str) -> Result<ValidatedOpenTarget, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("Target vacío o inválido".to_string());
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        if !is_allowed_http_url(trimmed) {
            return Err("URL http(s) inválida".to_string());
        }
        return Ok(ValidatedOpenTarget::HttpUrl(trimmed.to_string()));
    }

    if has_explicit_non_drive_scheme(trimmed) {
        return Err(
            "Esquema de URL no permitido (solo se permiten http://, https:// o rutas locales)"
                .to_string(),
        );
    }

    if is_blocked_windows_unc_or_device_path(trimmed) {
        return Err("Rutas UNC y de dispositivo de Windows bloqueadas por seguridad".to_string());
    }

    let candidate = std::path::Path::new(trimmed);
    if !candidate.exists() {
        return Err("La ruta local no existe".to_string());
    }

    let canonical = std::fs::canonicalize(candidate)
        .map_err(|e| format!("No se pudo resolver la ruta local: {e}"))?;
    let clean = strip_win32_verbatim_prefix(&canonical)?;

    if clean.is_dir() {
        Ok(ValidatedOpenTarget::LocalDir(clean))
    } else {
        Ok(ValidatedOpenTarget::LocalFile(clean))
    }
}

#[cfg(windows)]
fn to_wide_null_terminated(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
fn reveal_in_windows_explorer(path: &std::path::Path, is_dir: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems};

    let path_str = path.to_string_lossy().to_string();

    if !is_dir {
        let wide_path = to_wide_null_terminated(&path_str);
        let sh_ok = unsafe {
            let co_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let pidl = ILCreateFromPathW(PCWSTR(wide_path.as_ptr()));
            let ok = if !pidl.is_null() {
                let res = SHOpenFolderAndSelectItems(pidl, None, 0).is_ok();
                ILFree(Some(pidl));
                res
            } else {
                false
            };
            if co_hr.is_ok() {
                CoUninitialize();
            }
            ok
        };
        if sh_ok {
            return Ok(());
        }
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{path_str}"))
            .spawn()
            .map_err(|e| format!("No se pudo abrir el Explorador de Windows: {e}"))?;
        return Ok(());
    }

    std::process::Command::new("explorer.exe")
        .arg(&path_str)
        .spawn()
        .map_err(|e| format!("No se pudo abrir la carpeta en el Explorador: {e}"))?;
    Ok(())
}

#[cfg(windows)]
fn open_validated_target_native(validated: &ValidatedOpenTarget) -> Result<OpenTargetData, String> {
    match validated {
        ValidatedOpenTarget::HttpUrl(url) => {
            use windows::core::{w, PCWSTR};
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::Shell::ShellExecuteW;
            use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

            let wide_url = to_wide_null_terminated(url);
            let hinst = unsafe {
                ShellExecuteW(
                    HWND::default(),
                    w!("open"),
                    PCWSTR(wide_url.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    SW_SHOWNORMAL,
                )
            };
            if (hinst.0 as isize) <= 32 {
                return Err(format!(
                    "ShellExecuteW no pudo abrir la URL (código {})",
                    hinst.0 as isize
                ));
            }
            Ok(OpenTargetData {
                opened: true,
                kind: "url".to_string(),
                target: url.clone(),
            })
        }
        ValidatedOpenTarget::LocalFile(path) => {
            reveal_in_windows_explorer(path, false)?;
            Ok(OpenTargetData {
                opened: true,
                kind: "file".to_string(),
                target: path.to_string_lossy().to_string(),
            })
        }
        ValidatedOpenTarget::LocalDir(path) => {
            reveal_in_windows_explorer(path, true)?;
            Ok(OpenTargetData {
                opened: true,
                kind: "directory".to_string(),
                target: path.to_string_lossy().to_string(),
            })
        }
    }
}

#[cfg(not(windows))]
fn open_validated_target_native(validated: &ValidatedOpenTarget) -> Result<OpenTargetData, String> {
    match validated {
        ValidatedOpenTarget::HttpUrl(url) => Ok(OpenTargetData {
            opened: true,
            kind: "url".to_string(),
            target: url.clone(),
        }),
        ValidatedOpenTarget::LocalFile(path) => Ok(OpenTargetData {
            opened: true,
            kind: "file".to_string(),
            target: path.to_string_lossy().to_string(),
        }),
        ValidatedOpenTarget::LocalDir(path) => Ok(OpenTargetData {
            opened: true,
            kind: "directory".to_string(),
            target: path.to_string_lossy().to_string(),
        }),
    }
}

#[tauri::command]
pub async fn notifications_list(
    state: State<'_, AppRuntimeState>,
    limit: Option<usize>,
) -> Result<IpcEnvelope<Vec<StoredNotification>>, String> {
    let db = Arc::clone(&state.db);
    let capped = limit.unwrap_or(MAX_NOTIFICATIONS_ROWS);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.list_notifications(capped) {
            Ok(items) => IpcEnvelope::ok(items),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn notifications_delete(
    state: State<'_, AppRuntimeState>,
    id: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.delete_notification(&id) {
            Ok(_) => IpcEnvelope::ok(SavedData { saved: true }),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn notifications_clear(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<SavedData>, String> {
    let db = Arc::clone(&state.db);
    run_blocking_ipc(move || {
        let Ok(guard) = db.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "SQLite lock poisoned", false);
        };
        match guard.clear_notifications() {
            Ok(_) => IpcEnvelope::ok(SavedData { saved: true }),
            Err(e) => IpcEnvelope::err("STORAGE_IO_ERROR", e, true),
        }
    })
    .await
}

#[tauri::command]
pub async fn notifications_open_target(
    target: String,
) -> Result<IpcEnvelope<OpenTargetData>, String> {
    run_blocking_ipc(move || {
        let validated = match classify_and_validate_open_target(&target) {
            Ok(v) => v,
            Err(e) => return IpcEnvelope::err("INVALID_TARGET", e, true),
        };
        match open_validated_target_native(&validated) {
            Ok(data) => IpcEnvelope::ok(data),
            Err(e) => IpcEnvelope::err("OPEN_TARGET_FAILED", e, true),
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_todos_and_hydration_helpers_validate_inputs_and_persist_envelopes() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-data-cmds-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let db = Mutex::new(LocalDatabase::open(&dir.join("data_cmds.db")).expect("open db"));

        let note_env = upsert_note_in_db(&db, "  ", " Title ", " Body ", true);
        assert!(note_env.ok);
        let notes = note_env.data.expect("notes data");
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "Title");
        assert_eq!(notes[0].body, "Body");
        assert!(notes[0].pinned);

        let empty_todo = upsert_todo_in_db(&db, None, "   ", false);
        assert!(!empty_todo.ok);
        assert_eq!(
            empty_todo.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let saved_todo = upsert_todo_in_db(&db, None, " Ship tests ", false);
        assert!(saved_todo.ok);
        let todo_id = saved_todo.data.as_ref().unwrap().todo_id.clone();
        assert_eq!(saved_todo.data.as_ref().unwrap().text, "Ship tests");

        let empty_del = delete_todo_in_db(&db, " ");
        assert!(!empty_del.ok);
        assert_eq!(
            empty_del.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let ok_del = delete_todo_in_db(&db, &todo_id);
        assert!(ok_del.ok);
        assert_eq!(ok_del.data.as_ref().map(|d| d.saved), Some(true));

        let zero_water = add_hydration_in_db(&db, 0, Some("10:00"), Some(2000));
        assert!(!zero_water.ok);
        assert_eq!(
            zero_water.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let ok_water = add_hydration_in_db(&db, 350, Some("10:00"), Some(2000));
        assert!(ok_water.ok);
        assert_eq!(ok_water.data.as_ref().map(|d| d.total_ml), Some(350));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
