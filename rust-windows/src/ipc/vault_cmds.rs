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

#[tauri::command]
pub async fn vault_hello_verify(reason: String) -> Result<IpcEnvelope<HelloVerifyData>, String> {
    run_blocking_ipc(move || {
        IpcEnvelope::from_vault(vault::request_windows_hello_verification(&reason))
    })
    .await
}

