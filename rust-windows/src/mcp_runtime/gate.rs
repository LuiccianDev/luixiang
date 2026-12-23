use super::*;

struct GateCancelGuard<'a> {
    approval: &'a ApprovalCoordinator,
    request_id: String,
    active: bool,
}

impl<'a> Drop for GateCancelGuard<'a> {
    fn drop(&mut self) {
        if self.active {
            self.approval.cancel_if_active(&self.request_id);
        }
    }
}

#[cfg(windows)]
fn map_resolution_outcome(
    outcome: crate::command_bus::ApprovalResolutionOutcome,
) -> Result<(ApprovalState, Option<String>), (i64, String, AuditOutcome)> {
    match outcome.state {
        ApprovalState::Allowed
        | ApprovalState::AlwaysAllowed
        | ApprovalState::ChoiceSelected => Ok((outcome.state, outcome.choice_label)),
        ApprovalState::Denied => Err((
            -32001,
            "Action denied by user on Notch/Android".to_string(),
            AuditOutcome::Denied,
        )),
        ApprovalState::Expired => Err((
            -32001,
            "Approval timed out after 120s".to_string(),
            AuditOutcome::Expired,
        )),
        ApprovalState::LockedOut => Err((
            -32001,
            "Workstation locked (WTS_SESSION_LOCK)".to_string(),
            AuditOutcome::Blocked,
        )),
        ApprovalState::Pending => Err((
            -32001,
            "Approval did not complete".to_string(),
            AuditOutcome::Denied,
        )),
    }
}

#[cfg(windows)]
async fn wait_for_gate_decision(
    deps: &McpRuntimeDeps,
    prompt: PendingApproval,
    client_key: &str,
    action_name: &str,
    allow_always_cache: bool,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(ApprovalState, Option<String>), (i64, String, AuditOutcome)> {
    let _permit = tokio::select! {
        guard = deps.approval.acquire_gate() => guard,
        _ = shutdown_rx.changed() => {
            return Err((-32000, "MCP server shutting down".to_string(), AuditOutcome::Blocked));
        }
    };

    if deps.read_config().auto_deny_on_session_lock && deps.approval.is_workstation_locked() {
        return Err((
            -32001,
            "Workstation locked (WTS_SESSION_LOCK)".to_string(),
            AuditOutcome::Blocked,
        ));
    }

    if allow_always_cache && deps.approval.is_always_allowed(client_key, action_name) {
        return Ok((ApprovalState::AlwaysAllowed, None));
    }

    let req_id = prompt.request_id.clone();
    let mut rx = deps
        .approval
        .open_gate(prompt.clone(), client_key, action_name, allow_always_cache);
    let mut guard = GateCancelGuard {
        approval: &deps.approval,
        request_id: req_id.clone(),
        active: true,
    };

    if let Ok(outcome) = rx.try_recv() {
        guard.active = false;
        return map_resolution_outcome(outcome);
    }

    emit_prompt_opened(
        &*deps.events,
        Some(&deps.android_outbound_tx),
        &prompt,
    );

    let mut ticker = tokio::time::interval(Duration::from_secs(1));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // Consume the immediate t=0 tick so countdown decrements after 1 full second.
    ticker.tick().await;

    tokio::pin!(rx);

    loop {
        tokio::select! {
            res = &mut rx => {
                guard.active = false;
                match res {
                    Ok(outcome) => return map_resolution_outcome(outcome),
                    Err(_) => {
                        return Err((
                            -32001,
                            "Approval gate cancelled".to_string(),
                            AuditOutcome::Blocked,
                        ));
                    }
                }
            }
            _ = ticker.tick() => {
                if let Some(tick_res) = deps.approval.tick_active(1) {
                    match tick_res {
                        crate::command_bus::TickResult::Tick { request_id, remaining_secs } => {
                            emit_prompt_tick(&*deps.events, &request_id, remaining_secs);
                        }
                        crate::command_bus::TickResult::Expired(outcome) => {
                            guard.active = false;
                            emit_prompt_resolved(
                                &*deps.events,
                                Some(&deps.android_outbound_tx),
                                &outcome,
                            );
                            return Err((
                                -32001,
                                "Approval timed out".to_string(),
                                AuditOutcome::Expired,
                            ));
                        }
                    }
                }
            }
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    return Err((
                        -32000,
                        "MCP server shutting down".to_string(),
                        AuditOutcome::Blocked,
                    ));
                }
            }
        }
    }
}

#[cfg(windows)]
pub(super) async fn handle_tools_call(
    deps: &McpRuntimeDeps,
    client_info: &Arc<RwLock<SessionClientInfo>>,
    id: serde_json::Value,
    params: serde_json::Value,
    shutdown_rx: watch::Receiver<bool>,
) -> String {
    let Some(tool_name) = params.get("name").and_then(|v| v.as_str()) else {
        return jsonrpc_error(Some(id), -32602, "Missing `name` parameter in tools/call");
    };
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let Some(def) = find_tool_definition(tool_name) else {
        return jsonrpc_error(Some(id), -32602, &format!("Unknown tool: {tool_name}"));
    };

    let info = client_info.read().await.clone();
    let cfg = deps.read_config();

    let mut perms = cfg.permissions.clone();
    perms.enforce_invariants();
    if !cfg.enabled || !perms.is_permission_enabled(def.permission) {
        deps.record_audit(&info.client_id, def.name, AuditOutcome::Blocked);
        return jsonrpc_error(
            Some(id),
            -32003,
            &format!("Permission denied for MCP tool `{}`", def.name),
        );
    }

    let (client_key, allow_always_cache) =
        resolve_always_allow_policy(&info.peer, !def.always_requires_approval);

    if def.requires_gate(cfg.require_approval_on_sensitive) {
        if allow_always_cache && deps.approval.is_always_allowed(&client_key, def.name) {
            // Session AlwaysAllow already granted for non-destructive sensitive tool
        } else {
            let android_cfg = deps.android_config.read().await.clone();
            let mirrored = cfg.mirror_approvals_to_android
                && android_cfg.enabled
                && android_cfg
                    .capabilities
                    .get("agents_mirror")
                    .copied()
                    .unwrap_or(false);

            let req_id = format!(
                "mcp-{}-{}",
                unix_timestamp_ms(),
                REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
            );
            let preview = build_sanitized_command_preview(&def, &arguments);
            let prompt = build_pending_approval_from_peer(
                req_id,
                &info.client_name,
                format!("Herramienta MCP: {}", def.name),
                def.description,
                Some(preview),
                cfg.approval_timeout_sec,
                mirrored,
                &info.peer,
            );

            if let Err((code, msg, audit_outcome)) = wait_for_gate_decision(
                deps,
                prompt,
                &client_key,
                def.name,
                allow_always_cache,
                shutdown_rx,
            )
            .await
            {
                deps.record_audit(&info.client_id, def.name, audit_outcome);
                return jsonrpc_error(Some(id), code, &msg);
            }
        }
    }

    // SEC-L1: Re-verify tool permission after waiting up to 120s for approval.
    let post_cfg = deps.read_config();
    let mut post_perms = post_cfg.permissions.clone();
    post_perms.enforce_invariants();
    if !post_cfg.enabled || !post_perms.is_permission_enabled(def.permission) {
        deps.record_audit(&info.client_id, def.name, AuditOutcome::Blocked);
        return jsonrpc_error(
            Some(id),
            -32003,
            &format!("Permission revoked for MCP tool `{}`", def.name),
        );
    }

    let deps_exec = deps.clone();
    let tool_owned = def.name.to_string();
    let exec_res = tokio::task::spawn_blocking(move || {
        execute_mcp_tool(&deps_exec, &tool_owned, &arguments)
    })
    .await
    .unwrap_or_else(|e| Err(format!("Tool execution panicked: {e}")));

    match exec_res {
        Ok(payload) => {
            deps.record_audit(&info.client_id, def.name, AuditOutcome::Ok);
            let text = serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string());
            jsonrpc_ok(
                id,
                json!({
                    "content": [
                        {
                            "type": "text",
                            "text": text
                        }
                    ],
                    "isError": false
                }),
            )
        }
        Err(err_msg) => {
            deps.record_audit(&info.client_id, def.name, AuditOutcome::Denied);
            jsonrpc_ok(
                id,
                json!({
                    "content": [
                        {
                            "type": "text",
                            "text": err_msg
                        }
                    ],
                    "isError": true
                }),
            )
        }
    }
}

#[cfg(windows)]
pub(super) async fn handle_hook_approve(
    deps: &McpRuntimeDeps,
    client_info: &Arc<RwLock<SessionClientInfo>>,
    id: serde_json::Value,
    params: serde_json::Value,
    shutdown_rx: watch::Receiver<bool>,
) -> String {
    let cfg = deps.read_config();
    if !cfg.enabled {
        return jsonrpc_error(Some(id), -32003, "Local MCP server is disabled");
    }

    let info = client_info.read().await.clone();
    let client_name = params
        .get("clientName")
        .or_else(|| params.get("client_name"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&info.client_name)
        .to_string();

    let tool_label = params
        .get("toolName")
        .or_else(|| params.get("tool_name"))
        .and_then(|v| v.as_str())
        .unwrap_or("agent_hook")
        .to_string();

    let title = params
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Aprobación de agente")
        .to_string();
    let detail = params
        .get("detail")
        .or_else(|| params.get("summary"))
        .and_then(|v| v.as_str())
        .unwrap_or("Un agente solicita confirmación en el Notch.")
        .to_string();
    let command_preview = params
        .get("commandPreview")
        .or_else(|| params.get("command_preview"))
        .and_then(|v| v.as_str())
        .map(String::from);

    let choices: Vec<String> = params
        .get("choices")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let is_choice = params
        .get("kind")
        .and_then(|v| v.as_str())
        .is_some_and(|k| k == "choice")
        || !choices.is_empty();

    let action_key = format!("hook:{tool_label}");

    // Do not bypass AlwaysAllow on choices, destructive delete hooks, or unverified/script runners.
    let destructive_hook = matches!(tool_label.as_str(), "items_delete" | "shelf_clear");
    let (client_key, allow_always_cache) =
        resolve_always_allow_policy(&info.peer, !is_choice && !destructive_hook);

    if allow_always_cache && deps.approval.is_always_allowed(&client_key, &action_key) {
        deps.record_audit(&client_name, &action_key, AuditOutcome::Ok);
        return jsonrpc_ok(
            id,
            json!({
                "decision": "always_allow",
                "choiceLabel": serde_json::Value::Null,
                "resolution": ApprovalState::AlwaysAllowed,
            }),
        );
    }

    let android_cfg = deps.android_config.read().await.clone();
    let mirrored = cfg.mirror_approvals_to_android
        && android_cfg.enabled
        && android_cfg
            .capabilities
            .get("agents_mirror")
            .copied()
            .unwrap_or(false);

    let req_id = format!(
        "hook-{}-{}",
        unix_timestamp_ms(),
        REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
    );

    let mut prompt = if is_choice {
        PendingApproval::new_choice(
            req_id,
            &client_name,
            detail,
            choices,
            info.peer.signer_verified,
            info.peer.is_script_runner,
            mirrored,
        )
    } else {
        PendingApproval::new_permission(
            req_id,
            &client_name,
            detail,
            info.peer.signer_verified,
            info.peer.is_script_runner,
            mirrored,
        )
    }
    .with_execution_metadata(
        &info.peer.client_executable,
        title,
        command_preview,
        cfg.approval_timeout_sec,
    );
    prompt.channel = CommandChannel::Mcp;

    match wait_for_gate_decision(
        deps,
        prompt,
        &client_key,
        &action_key,
        allow_always_cache,
        shutdown_rx,
    )
    .await
    {
        Ok((state, choice_label)) => {
            deps.record_audit(&client_name, &action_key, AuditOutcome::Ok);
            let decision = match state {
                ApprovalState::AlwaysAllowed => "always_allow",
                ApprovalState::ChoiceSelected => "choice",
                _ => "allow",
            };
            jsonrpc_ok(
                id,
                json!({
                    "decision": decision,
                    "choiceLabel": choice_label,
                    "resolution": state,
                }),
            )
        }
        Err((_, _, outcome)) => {
            deps.record_audit(&client_name, &action_key, outcome);
            let resolution = match outcome {
                AuditOutcome::Expired => ApprovalState::Expired,
                AuditOutcome::Blocked => ApprovalState::LockedOut,
                _ => ApprovalState::Denied,
            };
            jsonrpc_ok(
                id,
                json!({
                    "decision": "deny",
                    "choiceLabel": serde_json::Value::Null,
                    "resolution": resolution,
                }),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_cancel_guard_cancels_active_prompt_on_drop_only_when_active() {
        let approval = ApprovalCoordinator::new();
        let prompt = PendingApproval::new_permission(
            "req-guard-1",
            "Codex",
            "Test guard",
            true,
            false,
            false,
        );
        let _rx = approval.open_gate(prompt, "codex.exe", "shelf_list", false);
        assert!(approval.current_prompt().is_some());

        {
            let _guard = GateCancelGuard {
                approval: &approval,
                request_id: "req-guard-1".to_string(),
                active: true,
            };
        }
        assert!(
            approval.current_prompt().is_none(),
            "Active guard drop must cancel pending prompt"
        );

        let prompt2 = PendingApproval::new_permission(
            "req-guard-2",
            "Codex",
            "Test guard inactive",
            true,
            false,
            false,
        );
        let _rx2 = approval.open_gate(prompt2, "codex.exe", "shelf_list", false);
        {
            let _guard = GateCancelGuard {
                approval: &approval,
                request_id: "req-guard-2".to_string(),
                active: false,
            };
        }
        assert!(
            approval.current_prompt().is_some(),
            "Deactivated guard drop must leave pending prompt intact"
        );
    }

    #[cfg(windows)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn handle_tools_call_enforces_validation_permissions_and_approval_gate() {
        let (dir, deps, _events, approval, db, _tx) =
            super::super::tests::make_isolated_mcp_deps("gate-tools-call", true);
        let client_info = Arc::new(RwLock::new(SessionClientInfo {
            client_name: "Claude".to_string(),
            client_id: "Claude".to_string(),
            peer: PeerProcessInfo {
                client_pid: 4001,
                client_executable: r"C:\Apps\Claude\claude.exe".to_string(),
                is_script_runner: false,
                signer_verified: true,
            },
        }));
        let (_shutdown_tx, shutdown_rx) = watch::channel(false);

        // Missing name -> -32602
        let missing_name: serde_json::Value = serde_json::from_str(
            &handle_tools_call(&deps, &client_info, json!(1), json!({}), shutdown_rx.clone())
                .await,
        )
        .unwrap();
        assert_eq!(missing_name["error"]["code"], -32602);

        // Unknown tool -> -32602
        let unknown_tool: serde_json::Value = serde_json::from_str(
            &handle_tools_call(
                &deps,
                &client_info,
                json!(2),
                json!({ "name": "nonexistent_tool" }),
                shutdown_rx.clone(),
            )
            .await,
        )
        .unwrap();
        assert_eq!(unknown_tool["error"]["code"], -32602);

        // Permission disabled -> -32003 + Blocked audit
        let denied_perm: serde_json::Value = serde_json::from_str(
            &handle_tools_call(
                &deps,
                &client_info,
                json!(3),
                json!({ "name": "shelf_list", "arguments": {} }),
                shutdown_rx.clone(),
            )
            .await,
        )
        .unwrap();
        assert_eq!(denied_perm["error"]["code"], -32003);
        let blocked_rows = db.lock().unwrap().list_audit("mcp", "blocked", 10).unwrap();
        assert!(blocked_rows.iter().any(|r| r.action == "shelf_list"));

        // Enable read_files_shelf -> sensitive tool opens gate, deny resolves cleanly
        {
            let mut cfg = deps.config.write().unwrap();
            cfg.permissions.read_files_shelf = true;
            cfg.require_approval_on_sensitive = true;
        }
        let approval_bg = Arc::clone(&approval);
        let resolver = tokio::spawn(async move {
            loop {
                if let Some(p) = approval_bg.current_prompt() {
                    let _ = approval_bg.resolve(
                        &p.request_id,
                        ApprovalState::Denied,
                        None,
                        crate::command_bus::ResolutionSource::Notch,
                    );
                    break;
                }
                tokio::task::yield_now().await;
            }
        });
        let gate_denied: serde_json::Value = serde_json::from_str(
            &handle_tools_call(
                &deps,
                &client_info,
                json!(4),
                json!({ "name": "shelf_list", "arguments": {} }),
                shutdown_rx.clone(),
            )
            .await,
        )
        .unwrap();
        resolver.await.unwrap();
        assert_eq!(gate_denied["error"]["code"], -32001);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn handle_hook_approve_rejects_when_disabled_and_resolves_choice() {
        let (dir, deps, _events, approval, _db, _tx) =
            super::super::tests::make_isolated_mcp_deps("gate-hook-approve", false);
        let client_info = Arc::new(RwLock::new(SessionClientInfo {
            client_name: "Codex".to_string(),
            client_id: "Codex".to_string(),
            peer: PeerProcessInfo {
                client_pid: 5001,
                client_executable: r"C:\Apps\Codex\codex.exe".to_string(),
                is_script_runner: false,
                signer_verified: true,
            },
        }));
        let (_shutdown_tx, shutdown_rx) = watch::channel(false);

        // Disabled MCP server -> -32003
        let disabled: serde_json::Value = serde_json::from_str(
            &handle_hook_approve(
                &deps,
                &client_info,
                json!(1),
                json!({ "title": "Confirm" }),
                shutdown_rx.clone(),
            )
            .await,
        )
        .unwrap();
        assert_eq!(disabled["error"]["code"], -32003);

        // Enable MCP server and resolve choice prompt immediately
        deps.config.write().unwrap().enabled = true;
        let approval_bg = Arc::clone(&approval);
        let resolver = tokio::spawn(async move {
            loop {
                if let Some(p) = approval_bg.current_prompt() {
                    let _ = approval_bg.resolve(
                        &p.request_id,
                        ApprovalState::ChoiceSelected,
                        Some("Option A".to_string()),
                        crate::command_bus::ResolutionSource::Notch,
                    );
                    break;
                }
                tokio::task::yield_now().await;
            }
        });
        let choice_resp: serde_json::Value = serde_json::from_str(
            &handle_hook_approve(
                &deps,
                &client_info,
                json!(2),
                json!({
                    "kind": "choice",
                    "title": "Pick mode",
                    "choices": ["Option A", "Option B"]
                }),
                shutdown_rx,
            )
            .await,
        )
        .unwrap();
        resolver.await.unwrap();
        assert_eq!(choice_resp["result"]["decision"], "choice");
        assert_eq!(choice_resp["result"]["choiceLabel"], "Option A");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
