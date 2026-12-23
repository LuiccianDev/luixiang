use super::*;

#[tauri::command]
pub async fn vault_status(
    state: State<'_, AppRuntimeState>,
    target: String,
) -> Result<IpcEnvelope<VaultStatusData>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        let hello_protected = read_require_windows_hello(&settings);
        IpcEnvelope::from_vault(vault::vault_status(&target, hello_protected))
    })
    .await
}

#[tauri::command]
pub async fn vault_prompt_store(
    state: State<'_, AppRuntimeState>,
    target: String,
) -> Result<IpcEnvelope<VaultPromptStoreData>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        let require_hello = read_require_windows_hello(&settings);
        IpcEnvelope::from_vault(vault::vault_prompt_store(&target, require_hello))
    })
    .await
}

#[tauri::command]
pub async fn vault_verify_gemini(
    state: State<'_, AppRuntimeState>,
    target: String,
    model: Option<String>,
) -> Result<IpcEnvelope<VaultVerifyGeminiData>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        let require_hello = read_require_windows_hello(&settings);
        IpcEnvelope::from_vault(vault::vault_verify_gemini(
            &target,
            model.as_deref().unwrap_or("gemini-2.5-flash"),
            require_hello,
        ))
    })
    .await
}

#[tauri::command]
pub async fn vault_revoke(
    state: State<'_, AppRuntimeState>,
    target: String,
) -> Result<IpcEnvelope<VaultRevokeData>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        let require_hello = read_require_windows_hello(&settings);
        IpcEnvelope::from_vault(vault::vault_revoke(&target, require_hello))
    })
    .await
}

#[tauri::command]
pub async fn vault_hello_availability() -> Result<IpcEnvelope<HelloAvailabilityData>, String> {
    run_blocking_ipc(move || IpcEnvelope::ok(vault::check_windows_hello_availability())).await
}

pub(super) fn verify_windows_hello_and_grant_lease<F>(
    settings: &Mutex<AppPersistedSettings>,
    lease: &HelloUnlockLease,
    reason: &str,
    now: std::time::Instant,
    hello_verifier: F,
) -> IpcEnvelope<HelloVerifyData>
where
    F: FnOnce(&str) -> Result<HelloVerifyData, VaultError>,
{
    match hello_verifier(reason) {
        Ok(res) if res.verified => {
            let Ok(cfg) = settings.lock() else {
                return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
            };
            let auto_lock_minutes = cfg.face_id_hello_config.auto_lock_minutes;
            drop(cfg);
            lease.grant_for_minutes_at(now, auto_lock_minutes);
            IpcEnvelope::ok(res)
        }
        Ok(res) => IpcEnvelope::ok(res),
        Err(err) => IpcEnvelope::from_vault(Err(err)),
    }
}

#[tauri::command]
pub async fn vault_hello_verify(
    state: State<'_, AppRuntimeState>,
    reason: String,
) -> Result<IpcEnvelope<HelloVerifyData>, String> {
    let settings = Arc::clone(&state.settings);
    let lease = Arc::clone(&state.hello_unlock_lease);
    run_blocking_ipc(move || {
        verify_windows_hello_and_grant_lease(
            &settings,
            &lease,
            &reason,
            std::time::Instant::now(),
            vault::request_windows_hello_verification,
        )
    })
    .await
}

