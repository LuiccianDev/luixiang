use super::*;

// ============================================================================
// Domain 3 — Local MCP Permissions & Invariants (`mcp_*`)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStateData {
    pub config: PersistedMcpServerConfig,
    pub pipe_path: String,
    pub visible_tools: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpTogglePermissionData {
    pub permissions: McpPermissionSet,
    pub visible_tools: Vec<String>,
    pub blocked_reason: Option<String>,
    pub auto_disabled: Vec<String>,
}

#[tauri::command]
pub async fn mcp_get_state(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<McpStateData>, String> {
    let settings = Arc::clone(&state.settings);
    let mcp_manager = Arc::clone(&state.mcp_manager);
    run_blocking_ipc(move || {
        let Ok(cfg) = settings.lock() else {
            return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
        };
        let tools = cfg
            .mcp_server
            .permissions
            .visible_tools()
            .into_iter()
            .map(String::from)
            .collect();
        IpcEnvelope::ok(McpStateData {
            config: cfg.mcp_server.clone(),
            pipe_path: mcp_manager.pipe_path(),
            visible_tools: tools,
        })
    })
    .await
}

pub(super) fn apply_mcp_config_patch(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    patch: serde_json::Value,
) -> Result<PersistedMcpServerConfig, IpcEnvelope<McpStateData>> {
    let Ok(mut cfg) = settings.lock() else {
        return Err(IpcEnvelope::err(
            "STORAGE_IO_ERROR",
            "Settings lock poisoned",
            false,
        ));
    };
    let Ok(mut current_val) = serde_json::to_value(&cfg.mcp_server) else {
        return Err(IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "Failed to serialize mcp config",
            true,
        ));
    };
    merge_json_object(&mut current_val, patch);
    let Ok(mut next_mcp) = serde_json::from_value::<PersistedMcpServerConfig>(current_val) else {
        return Err(IpcEnvelope::err(
            "INVALID_PAYLOAD",
            "Invalid McpServerConfig patch",
            true,
        ));
    };
    next_mcp.permissions.enforce_invariants();
    cfg.mcp_server = next_mcp.clone();
    if let Err(e) = save_settings_to(paths, &cfg) {
        return Err(IpcEnvelope::err("STORAGE_IO_ERROR", e, true));
    }
    Ok(next_mcp)
}

pub(super) fn apply_mcp_permission_toggle(
    settings: &Mutex<AppPersistedSettings>,
    paths: &StoragePaths,
    permission_id: McpPermissionId,
) -> Result<(PersistedMcpServerConfig, Vec<String>), IpcEnvelope<McpTogglePermissionData>> {
    let Ok(mut cfg) = settings.lock() else {
        return Err(IpcEnvelope::err(
            "STORAGE_IO_ERROR",
            "Settings lock poisoned",
            false,
        ));
    };

    let perms = &mut cfg.mcp_server.permissions;
    let mut blocked_reason = None;
    let mut auto_disabled = Vec::new();

    if permission_id == McpPermissionId::DeleteClearItems
        && !perms.delete_clear_items
        && !perms.has_any_read_permission()
    {
        blocked_reason = Some(
            "delete_clear_items requiere al menos un permiso de Lectura e Inspección activo."
                .to_string(),
        );
    } else {
        let was_delete_on = perms.delete_clear_items;
        toggle_perm_field(perms, permission_id);
        perms.enforce_invariants();
        if was_delete_on
            && !perms.delete_clear_items
            && permission_id != McpPermissionId::DeleteClearItems
        {
            auto_disabled.push("delete_clear_items".to_string());
        }
        if let Err(e) = save_settings_to(paths, &cfg) {
            return Err(IpcEnvelope::err("STORAGE_IO_ERROR", e, true));
        }
    }

    if let Some(reason) = blocked_reason {
        return Err(IpcEnvelope::err(
            "MCP_PERMISSION_DEPENDENCY_BLOCKED",
            reason,
            true,
        ));
    }

    Ok((cfg.mcp_server.clone(), auto_disabled))
}

pub(super) fn build_mcp_preset_permissions(
    preset_id: &str,
) -> Result<McpPermissionSet, IpcEnvelope<McpTogglePermissionData>> {
    let mut next = McpPermissionSet::default();
    match preset_id {
        "read_only" => {
            next.read_clipboard = true;
            next.read_files_shelf = true;
            next.read_calendar_todo_notes = true;
            next.dev_ports_telemetry = true;
        }
        "productivity" => {
            next.read_clipboard = true;
            next.read_files_shelf = true;
            next.read_calendar_todo_notes = true;
            next.dev_ports_telemetry = true;
            next.control_timers_awake = true;
            next.show_notch_alerts = true;
            next.control_media_audio = true;
            next.create_items = true;
        }
        "revoke_all" => {}
        _ => {
            return Err(IpcEnvelope::err(
                "INVALID_PAYLOAD",
                "Preset MCP desconocido",
                true,
            ));
        }
    }
    next.enforce_invariants();
    Ok(next)
}

#[tauri::command]
pub async fn mcp_update_config(
    state: State<'_, AppRuntimeState>,
    patch: serde_json::Value,
) -> Result<IpcEnvelope<McpStateData>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let auto_deny = Arc::clone(&state.auto_deny_on_session_lock);
    let approval = Arc::clone(&state.approval);
    let mcp_manager = Arc::clone(&state.mcp_manager);

    run_blocking_ipc(move || {
        let next_mcp = match apply_mcp_config_patch(&settings, &paths, patch) {
            Ok(cfg) => cfg,
            Err(env) => return env,
        };

        auto_deny.store(next_mcp.auto_deny_on_session_lock, Ordering::Release);
        if !next_mcp.enabled {
            approval.clear_always_allowed();
        }

        if let Err(e) = mcp_manager.reconcile(&next_mcp) {
            return IpcEnvelope::err("MCP_PIPE_ERROR", e, true);
        }

        let tools = next_mcp
            .permissions
            .visible_tools()
            .into_iter()
            .map(String::from)
            .collect();
        IpcEnvelope::ok(McpStateData {
            config: next_mcp,
            pipe_path: mcp_manager.pipe_path(),
            visible_tools: tools,
        })
    })
    .await
}

#[tauri::command]
pub async fn mcp_toggle_permission(
    state: State<'_, AppRuntimeState>,
    permission_id: McpPermissionId,
) -> Result<IpcEnvelope<McpTogglePermissionData>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let mcp_manager = Arc::clone(&state.mcp_manager);

    run_blocking_ipc(move || {
        let (next_mcp, auto_disabled) =
            match apply_mcp_permission_toggle(&settings, &paths, permission_id) {
                Ok(v) => v,
                Err(env) => return env,
            };

        mcp_manager.update_permissions_and_notify(&next_mcp);

        let visible_tools = next_mcp
            .permissions
            .visible_tools()
            .into_iter()
            .map(String::from)
            .collect();

        IpcEnvelope::ok(McpTogglePermissionData {
            permissions: next_mcp.permissions,
            visible_tools,
            blocked_reason: None,
            auto_disabled,
        })
    })
    .await
}

#[tauri::command]
pub async fn mcp_apply_preset(
    state: State<'_, AppRuntimeState>,
    preset_id: String,
) -> Result<IpcEnvelope<McpTogglePermissionData>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let approval = Arc::clone(&state.approval);
    let mcp_manager = Arc::clone(&state.mcp_manager);

    run_blocking_ipc(move || {
        let next = match build_mcp_preset_permissions(&preset_id) {
            Ok(perms) => perms,
            Err(env) => return env,
        };
        let next_mcp = {
            let Ok(mut cfg) = settings.lock() else {
                return IpcEnvelope::err("STORAGE_IO_ERROR", "Settings lock poisoned", false);
            };
            cfg.mcp_server.permissions = next;
            if let Err(e) = save_settings_to(&paths, &cfg) {
                return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
            }
            cfg.mcp_server.clone()
        };

        if preset_id == "revoke_all" {
            approval.clear_always_allowed();
        }
        mcp_manager.update_permissions_and_notify(&next_mcp);

        let visible_tools = next_mcp
            .permissions
            .visible_tools()
            .into_iter()
            .map(String::from)
            .collect();

        IpcEnvelope::ok(McpTogglePermissionData {
            permissions: next_mcp.permissions,
            visible_tools,
            blocked_reason: None,
            auto_disabled: Vec::new(),
        })
    })
    .await
}

#[tauri::command]
pub async fn mcp_connect_client(
    state: State<'_, AppRuntimeState>,
    client_id: String,
    connect: bool,
) -> Result<IpcEnvelope<McpConnectClientData>, String> {
    let settings = Arc::clone(&state.settings);
    let paths = state.paths.clone();
    let mcp_manager = Arc::clone(&state.mcp_manager);

    run_blocking_ipc(move || {
        let res = match connect_client_default(&client_id, connect) {
            Ok(data) => data,
            Err(e) => return IpcEnvelope::err("MCP_CLIENT_CONFIG_WRITE_FAILED", e, true),
        };

        if let Ok(mut cfg) = settings.lock() {
            cfg.mcp_server.connected_clients.insert(client_id, connect);
            if let Err(e) = save_settings_to(&paths, &cfg) {
                return IpcEnvelope::err("STORAGE_IO_ERROR", e, true);
            }
            mcp_manager.update_permissions_and_notify(&cfg.mcp_server);
        }

        IpcEnvelope::ok(res)
    })
    .await
}

fn toggle_perm_field(perms: &mut McpPermissionSet, id: McpPermissionId) {
    match id {
        McpPermissionId::ReadClipboard => perms.read_clipboard = !perms.read_clipboard,
        McpPermissionId::ReadFilesShelf => perms.read_files_shelf = !perms.read_files_shelf,
        McpPermissionId::ReadCalendarTodoNotes => {
            perms.read_calendar_todo_notes = !perms.read_calendar_todo_notes
        }
        McpPermissionId::ControlTimersAwake => {
            perms.control_timers_awake = !perms.control_timers_awake
        }
        McpPermissionId::ShowNotchAlerts => perms.show_notch_alerts = !perms.show_notch_alerts,
        McpPermissionId::ControlMediaAudio => {
            perms.control_media_audio = !perms.control_media_audio
        }
        McpPermissionId::ChangeNotchSettings => {
            perms.change_notch_settings = !perms.change_notch_settings
        }
        McpPermissionId::ManagePlugins => perms.manage_plugins = !perms.manage_plugins,
        McpPermissionId::CaptureOcr => perms.capture_ocr = !perms.capture_ocr,
        McpPermissionId::DevPortsTelemetry => {
            perms.dev_ports_telemetry = !perms.dev_ports_telemetry
        }
        McpPermissionId::RunQuickActions => perms.run_quick_actions = !perms.run_quick_actions,
        McpPermissionId::CreateItems => perms.create_items = !perms.create_items,
        McpPermissionId::DeleteClearItems => perms.delete_clear_items = !perms.delete_clear_items,
    }
}

// ============================================================================
// Domain 4 — Notch Approval Gate (`agent_*`)
// ============================================================================

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPendingData {
    pub prompt: Option<PendingApproval>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentResolvedData {
    pub request_id: String,
    pub resolution: ApprovalState,
}

#[tauri::command]
pub async fn agent_get_pending(
    state: State<'_, AppRuntimeState>,
) -> Result<IpcEnvelope<AgentPendingData>, String> {
    let approval = Arc::clone(&state.approval);
    run_blocking_ipc(move || {
        IpcEnvelope::ok(AgentPendingData {
            prompt: approval.current_prompt(),
        })
    })
    .await
}

pub(super) fn resolve_agent_prompt_core(
    approval: &ApprovalCoordinator,
    auto_deny: &AtomicBool,
    android_outbound_tx: &tokio::sync::broadcast::Sender<String>,
    db: &Mutex<LocalDatabase>,
    sink: &dyn RuntimeEventSink,
    request_id: String,
    decision: &str,
    choice_label: Option<String>,
) -> IpcEnvelope<AgentResolvedData> {
    if decision == "lock_session" {
        let auto_deny_val = auto_deny.load(Ordering::Acquire);
        if !auto_deny_val {
            approval.clear_always_allowed();
            return IpcEnvelope::err(
                "INVALID_PAYLOAD",
                "Rechazo automático en bloqueo de sesión está desactivado.",
                true,
            );
        }
        let Some(current) = approval.current_prompt() else {
            return IpcEnvelope::err("APPROVAL_NOT_FOUND", "No hay aprobación pendiente", true);
        };
        if current.request_id != request_id {
            return IpcEnvelope::err("APPROVAL_NOT_FOUND", "requestId no coincide", true);
        }
        handle_workstation_session_lock(
            approval,
            true,
            sink,
            Some(android_outbound_tx),
            db,
        );
        return IpcEnvelope::ok(AgentResolvedData {
            request_id,
            resolution: ApprovalState::LockedOut,
        });
    }

    let next_state = match decision {
        "allow" => ApprovalState::Allowed,
        "always_allow" => ApprovalState::AlwaysAllowed,
        "deny" => ApprovalState::Denied,
        "choice" => ApprovalState::ChoiceSelected,
        _ => return IpcEnvelope::err("INVALID_PAYLOAD", "Decisión de agente inválida", true),
    };

    match approval.resolve(&request_id, next_state, choice_label, ResolutionSource::Notch) {
        Ok(outcome) => {
            emit_prompt_resolved(sink, Some(android_outbound_tx), &outcome);
            IpcEnvelope::ok(AgentResolvedData {
                request_id: outcome.request_id,
                resolution: outcome.state,
            })
        }
        Err(ResolveError::NotFound) => {
            IpcEnvelope::err("APPROVAL_NOT_FOUND", "No hay aprobación pendiente", true)
        }
        Err(ResolveError::AlreadyResolved) => {
            IpcEnvelope::err("APPROVAL_EXPIRED", "La aprobación ya fue resuelta", true)
        }
        Err(ResolveError::InvalidDecision) => {
            IpcEnvelope::err("INVALID_PAYLOAD", "Decisión de agente inválida", true)
        }
        Err(ResolveError::UnauthorizedSource) => IpcEnvelope::err(
            "APPROVAL_FORBIDDEN",
            "Origen no autorizado para resolver esta aprobación",
            false,
        ),
    }
}

#[tauri::command]
pub async fn agent_resolve_prompt(
    app: AppHandle,
    state: State<'_, AppRuntimeState>,
    request_id: String,
    decision: String,
    choice_label: Option<String>,
) -> Result<IpcEnvelope<AgentResolvedData>, String> {
    let approval = Arc::clone(&state.approval);
    let auto_deny = Arc::clone(&state.auto_deny_on_session_lock);
    let android_outbound_tx = state.android_outbound_tx.clone();
    let db = Arc::clone(&state.db);

    run_blocking_ipc(move || {
        let sink = TauriIpcEventSink(app);
        resolve_agent_prompt_core(
            &approval,
            &auto_deny,
            &android_outbound_tx,
            &db,
            &sink,
            request_id,
            &decision,
            choice_label,
        )
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoopSink;
    impl RuntimeEventSink for NoopSink {
        fn emit_json(&self, _event: &str, _payload: serde_json::Value) {}
    }

    #[test]
    fn mcp_config_patch_permission_toggle_and_presets_enforce_invariants() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-mcp-cmds-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let paths = StoragePaths::in_directory(&dir);
        let settings = Mutex::new(AppPersistedSettings::default());

        // Blocking delete_clear_items when no read permissions are enabled
        let blocked =
            apply_mcp_permission_toggle(&settings, &paths, McpPermissionId::DeleteClearItems)
                .unwrap_err();
        assert!(!blocked.ok);
        assert_eq!(
            blocked.error.as_ref().map(|e| e.code.as_str()),
            Some("MCP_PERMISSION_DEPENDENCY_BLOCKED")
        );

        // Enable read_clipboard, then delete_clear_items, then disable read_clipboard -> cascade
        let (cfg1, auto1) =
            apply_mcp_permission_toggle(&settings, &paths, McpPermissionId::ReadClipboard)
                .expect("enable read_clipboard");
        assert!(cfg1.permissions.read_clipboard);
        assert!(auto1.is_empty());

        let (cfg2, _) =
            apply_mcp_permission_toggle(&settings, &paths, McpPermissionId::DeleteClearItems)
                .expect("enable delete");
        assert!(cfg2.permissions.delete_clear_items);

        let (cfg3, auto3) =
            apply_mcp_permission_toggle(&settings, &paths, McpPermissionId::ReadClipboard)
                .expect("disable read_clipboard");
        assert!(!cfg3.permissions.delete_clear_items);
        assert_eq!(auto3, vec!["delete_clear_items".to_string()]);

        // Presets
        let ro = build_mcp_preset_permissions("read_only").expect("read_only");
        assert!(ro.read_clipboard && ro.read_files_shelf && !ro.create_items);
        let prod = build_mcp_preset_permissions("productivity").expect("productivity");
        assert!(prod.create_items && prod.control_media_audio && !prod.delete_clear_items);
        let revoked = build_mcp_preset_permissions("revoke_all").expect("revoke_all");
        assert!(!revoked.has_any_read_permission());
        let bad_preset = build_mcp_preset_permissions("unknown").unwrap_err();
        assert_eq!(
            bad_preset.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        // Config patch strips invalid delete_clear_items and rejects invalid JSON types
        let patched = apply_mcp_config_patch(
            &settings,
            &paths,
            serde_json::json!({ "enabled": true, "permissions": { "delete_clear_items": true } }),
        )
        .expect("patch mcp");
        assert!(patched.enabled);
        assert!(!patched.permissions.delete_clear_items);

        let bad_patch = apply_mcp_config_patch(
            &settings,
            &paths,
            serde_json::json!({ "approvalTimeoutSec": "invalid" }),
        )
        .unwrap_err();
        assert_eq!(
            bad_patch.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_agent_prompt_core_maps_decisions_and_errors() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-ipc-mcp-resolve-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let db = Mutex::new(LocalDatabase::open(&dir.join("resolve.db")).expect("open db"));
        let approval = ApprovalCoordinator::new();
        let auto_deny = AtomicBool::new(true);
        let (tx, _rx) = tokio::sync::broadcast::channel(8);
        let sink = NoopSink;

        let invalid = resolve_agent_prompt_core(
            &approval,
            &auto_deny,
            &tx,
            &db,
            &sink,
            "req-1".to_string(),
            "bogus",
            None,
        );
        assert_eq!(
            invalid.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let missing = resolve_agent_prompt_core(
            &approval,
            &auto_deny,
            &tx,
            &db,
            &sink,
            "req-missing".to_string(),
            "allow",
            None,
        );
        assert_eq!(
            missing.error.as_ref().map(|e| e.code.as_str()),
            Some("APPROVAL_NOT_FOUND")
        );

        let prompt = PendingApproval::new_permission(
            "req-ok",
            "Codex",
            "Read shelf",
            true,
            false,
            false,
        );
        let _rx_gate = approval.open_gate(prompt, "codex.exe", "shelf_list", true);

        let resolved = resolve_agent_prompt_core(
            &approval,
            &auto_deny,
            &tx,
            &db,
            &sink,
            "req-ok".to_string(),
            "allow",
            None,
        );
        assert!(resolved.ok);
        assert_eq!(
            resolved.data.as_ref().map(|d| d.resolution),
            Some(ApprovalState::Allowed)
        );

        // lock_session when auto_deny = false returns INVALID_PAYLOAD
        auto_deny.store(false, Ordering::Release);
        let locked_disabled = resolve_agent_prompt_core(
            &approval,
            &auto_deny,
            &tx,
            &db,
            &sink,
            "req-lock".to_string(),
            "lock_session",
            None,
        );
        assert_eq!(
            locked_disabled.error.as_ref().map(|e| e.code.as_str()),
            Some("INVALID_PAYLOAD")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

