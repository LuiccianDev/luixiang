use super::*;

pub(super) fn resolve_gemini_verify_model(model: Option<&str>) -> &str {
    model
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("gemini-2.5-flash")
}

pub(super) fn run_vault_op_with_policy<T, F>(
    settings: &Mutex<AppPersistedSettings>,
    op: F,
) -> IpcEnvelope<T>
where
    T: Serialize,
    F: FnOnce(bool) -> Result<T, VaultError>,
{
    let require_hello = read_require_windows_hello(settings);
    IpcEnvelope::from_vault(op(require_hello))
}

#[tauri::command]
pub async fn vault_status(
    state: State<'_, AppRuntimeState>,
    target: String,
) -> Result<IpcEnvelope<VaultStatusData>, String> {
    let settings = Arc::clone(&state.settings);
    run_blocking_ipc(move || {
        run_vault_op_with_policy(&settings, |hello_protected| {
            vault::vault_status(&target, hello_protected)
        })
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
        run_vault_op_with_policy(&settings, |require_hello| {
            vault::vault_prompt_store(&target, require_hello)
        })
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
        run_vault_op_with_policy(&settings, |require_hello| {
            vault::vault_verify_gemini(
                &target,
                resolve_gemini_verify_model(model.as_deref()),
                require_hello,
            )
        })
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
        run_vault_op_with_policy(&settings, |require_hello| {
            vault::vault_revoke(&target, require_hello)
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_gemini_verify_model_falls_back_to_default_on_none_or_blank() {
        assert_eq!(resolve_gemini_verify_model(None), "gemini-2.5-flash");
        assert_eq!(resolve_gemini_verify_model(Some("   ")), "gemini-2.5-flash");
        assert_eq!(
            resolve_gemini_verify_model(Some(" gemini-2.5-pro ")),
            "gemini-2.5-pro"
        );
    }

    #[test]
    fn run_vault_op_with_policy_maps_success_error_and_fail_closed_mutex() {
        let mut cfg = AppPersistedSettings::default();
        cfg.vault_policy.require_windows_hello = false;
        let settings = Arc::new(Mutex::new(cfg));

        let ok_env = run_vault_op_with_policy(&settings, |require_hello| {
            assert!(!require_hello);
            Ok(HelloVerifyData {
                verified: true,
                message: "verified".to_string(),
            })
        });
        assert!(ok_env.ok);
        assert!(ok_env.error.is_none());
        assert_eq!(ok_env.data.as_ref().map(|d| d.verified), Some(true));

        let err_env: IpcEnvelope<VaultStatusData> =
            run_vault_op_with_policy(&settings, |_| {
                Err(VaultError::hello_cancelled("Cancelled by user"))
            });
        assert!(!err_env.ok);
        assert!(err_env.data.is_none());
        assert_eq!(
            err_env.error.as_ref().map(|e| e.code.as_str()),
            Some("VAULT_HELLO_CANCELLED")
        );

        // Poisoned mutex must fail closed to require_windows_hello = true
        let poisoned = Arc::clone(&settings);
        let _ = std::thread::spawn(move || {
            let _guard = poisoned.lock().unwrap();
            panic!("intentional poison");
        })
        .join();

        let fail_closed = run_vault_op_with_policy(&settings, |require_hello| {
            assert!(require_hello);
            Ok(HelloVerifyData {
                verified: true,
                message: "ok".to_string(),
            })
        });
        assert!(fail_closed.ok);
    }
}

