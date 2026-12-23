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
    let resolved_exe = exe_path
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(BRIDGE_FIREWALL_FALLBACK_EXE_PATH);
    format!(
        "New-NetFirewallRule -DisplayName \"{BRIDGE_FIREWALL_RULE_NAME}\" -Direction Inbound -Program \"{resolved_exe}\" -Protocol TCP -LocalPort {port} -Profile Private -Action Allow"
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
        Err(err) => {
            let code = if err.starts_with("BRIDGE_TLS_CERT_ERROR") {
                "BRIDGE_TLS_CERT_ERROR"
            } else {
                "INVALID_PAYLOAD"
            };
            IpcEnvelope::err(code, err, true)
        }
    })
    .await
}

#[tauri::command]
pub async fn bridge_firewall_status(
    port: Option<u16>,
) -> Result<IpcEnvelope<BridgeFirewallStatusData>, String> {
    run_blocking_ipc(move || {
        let effective_port = port.unwrap_or(DESKDECK_DEFAULT_PORT);
        if effective_port == 0 {
            return IpcEnvelope::err("INVALID_PAYLOAD", "Puerto de firewall inválido (0).", true);
        }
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
        let (caps, bridge_cfg, shell_style) = {
            let Ok(mut cfg) = settings.lock() else {
                return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
            };
            cfg.android_bridge
                .capabilities
                .insert(capability_id, enabled);
            if let Err(e) = save_settings_to(&paths, &cfg) {
                return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
            }
            (
                cfg.android_bridge.capabilities.clone(),
                cfg.android_bridge.clone(),
                cfg.shell.style.clone(),
            )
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
    state.bridge_manager.sync_pomodoro_state(PomodoroStateSnapshot {
        is_running,
        remaining_seconds,
        total_seconds: total_seconds.max(60),
        mode_label,
    });
    Ok(IpcEnvelope::ok(SavedData { saved: true }))
}
