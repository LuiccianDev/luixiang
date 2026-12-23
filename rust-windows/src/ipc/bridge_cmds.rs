use super::*;

// ============================================================================
// Domain 2 — Android Bridge State (`bridge_*`)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeStateData {
    pub config: PersistedAndroidBridgeConfig,
    pub listening: bool,
    pub active_clients: u32,
    pub qr_session: Option<QrPairingSessionDto>,
    pub bluetooth: crate::android_bridge::BluetoothAdapterStatusDto,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeFirewallStatusData {
    pub rule_present: bool,
    pub profile_private_only: bool,
    pub command_preview: String,
}

pub const BRIDGE_FIREWALL_RULE_NAME: &str = "Luixiang Android Bridge (LAN Privada TLS)";
pub const BRIDGE_FIREWALL_FALLBACK_EXE_PATH: &str =
    "$env:LOCALAPPDATA\\Programs\\Luixiang Notch\\luixiang.exe";

pub fn format_bridge_firewall_command_preview_with_exe(
    port: u16,
    exe_path: Option<&str>,
) -> String {
    // SEC-L8: Single-quote concrete paths (doubling `'`) so PowerShell never evaluates `$(...)`.
    let program_arg = match exe_path.map(str::trim).filter(|s| !s.is_empty()) {
        Some(path) => format!("'{}'", path.replace('\'', "''")),
        None => "(Join-Path $env:LOCALAPPDATA 'Programs\\Luixiang Notch\\luixiang.exe')".to_string(),
    };
    format!(
        "New-NetFirewallRule -DisplayName \"{BRIDGE_FIREWALL_RULE_NAME}\" -Direction Inbound -Program {program_arg} -Protocol TCP -LocalPort {port} -Profile Private -Action Allow"
    )
}

pub fn format_bridge_firewall_command_preview(port: u16) -> String {
    let exe_path = std::env::current_exe()
        .ok()
        .map(|p| p.display().to_string());
    format_bridge_firewall_command_preview_with_exe(port, exe_path.as_deref())
}

pub fn parse_netsh_firewall_rule_output(stdout: &str, exit_ok: bool) -> (bool, bool) {
    if !exit_ok {
        return (false, false);
    }
    let lower = stdout.to_ascii_lowercase();
    if lower.contains("no rules match") || lower.contains("ninguna regla") {
        return (false, false);
    }
    let has_rule_name = lower.contains("luixiang android bridge");
    let mut profile_private_only = false;
    for line in stdout.lines() {
        let line_lower = line.trim().to_ascii_lowercase();
        if line_lower.starts_with("profiles:") || line_lower.starts_with("perfiles:") {
            let value = line_lower
                .split_once(':')
                .map(|(_, v)| v.trim())
                .unwrap_or("");
            let has_private = value.contains("private") || value.contains("privad");
            let has_non_private = value.contains("public")
                || value.contains("públic")
                || value.contains("publico")
                || value.contains("domain")
                || value.contains("dominio")
                || value.contains("any")
                || value.contains("cualquiera")
                || value.contains(',');
            profile_private_only = has_private && !has_non_private;
            break;
        }
    }
    (has_rule_name, profile_private_only)
}

#[tauri::command]
pub async fn bridge_get_state(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<BridgeStateData>, String> {
    let settings = Arc::clone(&state.settings);
    let bridge_manager = Arc::clone(&state.bridge_manager);
    run_blocking_ipc(move || {
        let Ok(cfg) = settings.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
        };
        IpcEnvelope::ok(BridgeStateData {
            config: cfg.android_bridge.sanitized_for_ipc(),
            listening: bridge_manager.is_listening(),
            active_clients: bridge_manager.active_clients(),
            qr_session: bridge_manager.current_qr_session(),
            bluetooth: bridge_manager.bluetooth_status(),
            error: None,
        })
    })
    .await
}

#[cfg(test)]
pub(super) fn apply_bridge_config_patch(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    patch: serde_json::Value,
) -> Result<(PersistedAndroidBridgeConfig, String), IpcEnvelope<BridgeStateData>> {
    let Ok(mut cfg) = settings.lock() else {
        return Err(IpcEnvelope::err(
            "STORAGE_IO_ERROR",
            "Settings lock poisoned",
            false,
        ));
    };
    let Ok(mut current_val) = serde_json::to_value(&cfg.android_bridge) else {
        return Err(IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "Failed to serialize bridge config",
            true,
        ));
    };
    merge_json_object(&mut current_val, patch);
    let Ok(next_bridge) = serde_json::from_value::<PersistedAndroidBridgeConfig>(current_val) else {
        return Err(IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "Invalid AndroidBridgeConfig patch",
            true,
        ));
    };
    cfg.android_bridge = next_bridge;
    if let Err(e) = save_settings_to(paths, &cfg) {
        return Err(IpcEnvelope::err("STORAGE_IO_ERROR", e, true));
    }
    Ok((cfg.android_bridge.clone(), cfg.shell.style.clone()))
}

#[cfg(test)]
pub(super) fn classify_bridge_reconcile_error(err: &str) -> &'static str {
    if err.starts_with("BRIDGE_TLS_CERT_ERROR") {
        "BRIDGE_TLS_CERT_ERROR"
    } else if err.starts_with("BRIDGE_BT_") {
        "BRIDGE_BT_UNAVAILABLE"
    } else {
        "BRIDGE_PORT_IN_USE"
    }
}

pub(super) fn classify_bridge_qr_error(err: &str) -> &'static str {
    if err.starts_with("BRIDGE_TLS_CERT_ERROR") {
        "BRIDGE_TLS_CERT_ERROR"
    } else {
        "INVALID_PAYLOAD"
    }
}

pub(super) fn validate_firewall_port(
    port: Option<u16>,
) -> Result<u16, IpcEnvelope<BridgeFirewallStatusData>> {
    let effective_port = port.unwrap_or(DESKDECK_DEFAULT_PORT);
    if effective_port == 0 {
        return Err(IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "Puerto de firewall inválido (0).",
            true,
        ));
    }
    Ok(effective_port)
}

pub(super) fn toggle_bridge_capability_in_settings(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    capability_id: String,
    enabled: bool,
) -> Result<
    (BTreeMap<String, bool>, PersistedAndroidBridgeConfig, String),
    IpcEnvelope<BTreeMap<String, bool>>,
> {
    let Ok(mut cfg) = settings.lock() else {
        return Err(IpcEnvelope::err(
            "STORAGE_IO_ERROR",
            "Settings lock poisoned",
            false,
        ));
    };
    cfg.android_bridge
        .capabilities
        .insert(capability_id, enabled);
    if let Err(e) = save_settings_to(paths, &cfg) {
        return Err(IpcEnvelope::err("STORAGE_IO_ERROR", e, true));
    }
    Ok((
        cfg.android_bridge.capabilities.clone(),
        cfg.android_bridge.clone(),
        cfg.shell.style.clone(),
    ))
}

#[cfg(test)]
pub(super) fn revoke_bridge_device_in_settings(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    device_id: &str,
) -> Result<(PersistedAndroidBridgeConfig, String), IpcEnvelope<PersistedAndroidBridgeConfig>> {
    let Ok(mut cfg) = settings.lock() else {
        return Err(IpcEnvelope::err(
            "STORAGE_IO_ERROR",
            "Settings lock poisoned",
            false,
        ));
    };
    cfg.android_bridge
        .paired_devices
        .retain(|d| d.id != device_id);
    if let Err(e) = save_settings_to(paths, &cfg) {
        return Err(IpcEnvelope::err("STORAGE_IO_ERROR", e, true));
    }
    Ok((cfg.android_bridge.clone(), cfg.shell.style.clone()))
}

pub(super) fn build_pomodoro_snapshot(
    is_running: bool,
    remaining_seconds: u32,
    total_seconds: u32,
    mode_label: String,
) -> PomodoroStateSnapshot {
    PomodoroStateSnapshot {
        is_running,
        remaining_seconds,
        total_seconds: total_seconds.max(60),
        mode_label,
    }
}

#[tauri::command]
pub async fn bridge_update_config(
    state: State<'_, AppRuntimeState>,
    patch: serde_json::Value,
) -> Result<IpcEnvelope<BridgeStateData>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let bridge_manager = Arc::clone(&state.bridge_manager);
    run_blocking_ipc(move || {
        let (bridge_cfg, shell_style) = {
            let Ok(mut cfg) = settings.lock() else {
                return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
            };
            let Ok(mut current_val) = serde_json::to_value(&cfg.android_bridge) else {
                return IpcEnvelope::err("INVALID_PAYLOAD", "Failed to serialize bridge config", true);
            };
            merge_json_object(&mut current_val, patch);
            let Ok(mut next_bridge) =
                serde_json::from_value::<PersistedAndroidBridgeConfig>(current_val)
            else {
                return IpcEnvelope::err("INVALID_PAYLOAD", "Invalid AndroidBridgeConfig patch", true);
            };
            // Preserve server-owned per-device token hashes across WebView config patches
            for dev in &mut next_bridge.paired_devices {
                if dev.token_hash.is_none() {
                    if let Some(existing) = cfg
                        .android_bridge
                        .paired_devices
                        .iter()
                        .find(|d| d.id == dev.id)
                    {
                        dev.token_hash = existing.token_hash.clone();
                        dev.token_created_at_iso = existing.token_created_at_iso.clone();
                    }
                }
            }
            cfg.android_bridge = next_bridge;
            if let Err(e) = save_settings_to(&paths, &cfg) {
                return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
            }
            (cfg.android_bridge.clone(), cfg.shell.style.clone())
        };

        if let Err(e) = bridge_manager.reconcile(&bridge_cfg, &shell_style) {
            let code = if e.starts_with("BRIDGE_TLS_CERT_ERROR") {
                "BRIDGE_TLS_CERT_ERROR"
            } else if e.starts_with("BRIDGE_BT_") {
                "BRIDGE_BT_UNAVAILABLE"
            } else {
                "BRIDGE_PORT_IN_USE"
            };
            return IpcEnvelope::err(code, e, true);
        }

        IpcEnvelope::ok(BridgeStateData {
            config: bridge_cfg.sanitized_for_ipc(),
            listening: bridge_manager.is_listening(),
            active_clients: bridge_manager.active_clients(),
            qr_session: bridge_manager.current_qr_session(),
            bluetooth: bridge_manager.bluetooth_status(),
            error: None,
        })
    })
    .await
}

#[tauri::command]
pub async fn bridge_rotate_qr(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<QrPairingSessionDto>, String> {
    let bridge_manager = Arc::clone(&state.bridge_manager);
    run_blocking_ipc(move || match bridge_manager.rotate_qr() {
        Ok(dto) => IpcEnvelope::ok(dto),
        Err(err) => IpcEnvelope::err(classify_bridge_qr_error(&err), err, true),
    })
    .await
}

#[tauri::command]
pub async fn bridge_firewall_status(
    port: Option<u16>,
) -> Result<IpcEnvelope<BridgeFirewallStatusData>, String> {
    run_blocking_ipc(move || {
        let effective_port = match validate_firewall_port(port) {
            Ok(p) => p,
            Err(env) => return env,
        };
        let command_preview = format_bridge_firewall_command_preview(effective_port);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;

            let mut cmd = std::process::Command::new("netsh");
            cmd.args([
                "advfirewall",
                "firewall",
                "show",
                "rule",
                &format!("name={BRIDGE_FIREWALL_RULE_NAME}"),
            ]);
            cmd.creation_flags(CREATE_NO_WINDOW);

            let (rule_present, profile_private_only) = match cmd.output() {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    parse_netsh_firewall_rule_output(&stdout, out.status.success())
                }
                Err(_) => (false, false),
            };

            IpcEnvelope::ok(BridgeFirewallStatusData {
                rule_present,
                profile_private_only,
                command_preview,
            })
        }

        #[cfg(not(windows))]
        {
            IpcEnvelope::ok(BridgeFirewallStatusData {
                rule_present: false,
                profile_private_only: false,
                command_preview,
            })
        }
    })
    .await
}

#[tauri::command]
pub async fn bridge_toggle_capability(
    state: State<'_, AppRuntimeState>,
    capability_id: String,
    enabled: bool,
) -> Result<IpcEnvelope<BTreeMap<String, bool>>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let bridge_manager = Arc::clone(&state.bridge_manager);
    run_blocking_ipc(move || {
        let (caps, bridge_cfg, shell_style) =
            match toggle_bridge_capability_in_settings(&settings, &paths, capability_id, enabled) {
                Ok(v) => v,
                Err(env) => return env,
            };
        let _ = bridge_manager.reconcile(&bridge_cfg, &shell_style);
        IpcEnvelope::ok(caps)
    })
    .await
}

#[tauri::command]
pub async fn bridge_revoke_device(
    state: State<'_, AppRuntimeState>,
    device_id: String,
) -> Result<IpcEnvelope<PersistedAndroidBridgeConfig>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let bridge_manager = Arc::clone(&state.bridge_manager);
    run_blocking_ipc(move || {
        let (bridge_cfg, shell_style) = {
            let Ok(mut cfg) = settings.lock() else {
                return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
            };
            cfg.android_bridge
                .paired_devices
                .retain(|d| d.id != device_id);
            if let Err(e) = save_settings_to(&paths, &cfg) {
                return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
            }
            (cfg.android_bridge.clone(), cfg.shell.style.clone())
        };
        let _ = bridge_manager.reconcile(&bridge_cfg, &shell_style);
        let _ = bridge_manager.disconnect_device(&device_id);
        IpcEnvelope::ok(bridge_cfg.sanitized_for_ipc())
    })
    .await
}


#[tauri::command]
pub async fn bridge_sync_pomodoro_state(
    state: State<'_, AppRuntimeState>,
    is_running: bool,
    remaining_seconds: u32,
    total_seconds: u32,
    mode_label: String,
) -> Result<IpcEnvelope<SavedData>, String> {
    state.bridge_manager.sync_pomodoro_state(build_pomodoro_snapshot(
        is_running,
        remaining_seconds,
        total_seconds,
        mode_label,
    ));
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::android_bridge::AndroidTransportMode;
    use crate::storage::PairedAndroidDeviceRecord;

    #[test]
    fn error_classifiers_firewall_port_and_pomodoro_snapshot_behave_deterministically() {
        assert_eq!(
            classify_bridge_reconcile_error("BRIDGE_TLS_CERT_ERROR: missing key"),
            "BRIDGE_TLS_CERT_ERROR"
        );
        assert_eq!(
            classify_bridge_reconcile_error("BRIDGE_BT_NO_ADAPTER"),
            "BRIDGE_BT_UNAVAILABLE"
        );
        assert_eq!(
            classify_bridge_reconcile_error("address already in use"),
            "BRIDGE_PORT_IN_USE"
        );

        assert_eq!(
            classify_bridge_qr_error("BRIDGE_TLS_CERT_ERROR: expired"),
            "BRIDGE_TLS_CERT_ERROR"
        );
        assert_eq!(
            classify_bridge_qr_error("wifi mode required"),
            "INVALID_PAYLOAD"
        );

        assert_eq!(validate_firewall_port(None).ok(), Some(DESKDECK_DEFAULT_PORT));
        assert_eq!(validate_firewall_port(Some(9000)).ok(), Some(9000));
        let invalid_port = validate_firewall_port(Some(0)).unwrap_err();
        assert!(!invalid_port.ok);
        assert_eq!(
            invalid_port.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let snap = build_pomodoro_snapshot(true, 30, 10, "Focus".to_string());
        assert!(snap.is_running);
        assert_eq!(snap.remaining_seconds, 30);
        assert_eq!(snap.total_seconds, 60);
        assert_eq!(snap.mode_label, "Focus");
    }

    #[test]
    fn bridge_config_patch_capability_toggle_and_device_revoke_persist_and_reject_invalid() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-bridge-cmds-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let paths = StoragePaths::in_directory(&dir);

        let mut initial = AppPersistedSettings::default();
        initial.android_bridge.paired_devices.push(PairedAndroidDeviceRecord {
            id: "dev-pixel".to_string(),
            name: "Pixel".to_string(),
            model: "Pixel 9".to_string(),
            transport: AndroidTransportMode::UsbAdbLoopback,
            protocol_version: "1.2".to_string(),
            last_seen_iso: "2026-01-01T00:00:00Z".to_string(),
            fingerprint_prefix: Some("USB-ADB".to_string()),
            token_hash: None,
            token_created_at_iso: None,
        });
        let settings = Mutex::new(initial);

        let patched = apply_bridge_config_patch(
            &settings,
            &paths,
            serde_json::json!({ "enabled": true, "port": 8766 }),
        )
        .expect("valid bridge patch");
        assert!(patched.0.enabled);
        assert_eq!(patched.0.port, 8766);

        let bad_patch = apply_bridge_config_patch(
            &settings,
            &paths,
            serde_json::json!({ "port": "not-a-number" }),
        )
        .unwrap_err();
        assert!(!bad_patch.ok);
        assert_eq!(
            bad_patch.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let (caps, _, _) = toggle_bridge_capability_in_settings(
            &settings,
            &paths,
            "notes_sync".to_string(),
            false,
        )
        .expect("toggle cap");
        assert_eq!(caps.get("notes_sync").copied(), Some(false));

        let (revoked_cfg, _) =
            revoke_bridge_device_in_settings(&settings, &paths, "dev-pixel").expect("revoke");
        assert!(revoked_cfg.paired_devices.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
