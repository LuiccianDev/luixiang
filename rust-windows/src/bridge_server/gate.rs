use super::*;

pub(super) fn queue_critical_notch_gate(
    deps: &BridgeRuntimeDeps,
    client_name: &str,
    request_id: &str,
    action_type: &str,
    summary: String,
) -> Result<(), ApprovalState> {
    if deps.auto_deny_on_session_lock.load(Ordering::Acquire)
        && deps.approval.is_workstation_locked()
    {
        deps.record_audit(client_name, action_type, AuditOutcome::Blocked);
        return Err(ApprovalState::LockedOut);
    }

    let mut approval = PendingApproval::new_permission(
        format!("ab-{request_id}"),
        client_name,
        summary,
        true,
        false,
        false,
    );
    approval.channel = CommandChannel::Android;
    approval.title = format!("Confirmación Android: {action_type}");

    let deps_c = deps.clone();
    let client_owned = client_name.to_string();
    let action_owned = action_type.to_string();

    if let Ok(permit) = deps.approval.try_acquire_gate() {
        let mut rx = deps
            .approval
            .open_gate(approval.clone(), &client_owned, &action_owned, false);
        if let Ok(outcome) = rx.try_recv() {
            if outcome.state == ApprovalState::LockedOut {
                deps.record_audit(client_name, action_type, AuditOutcome::Blocked);
                return Err(ApprovalState::LockedOut);
            }
        }
        deps.record_audit(client_name, &format!("gate_open:{action_type}"), AuditOutcome::Ok);
        deps.events.emit_json(
            "agent:prompt_opened",
            serde_json::json!({ "prompt": approval }),
        );
        tokio::spawn(async move {
            let _permit = permit;
            drive_bridge_gate_timer(deps_c, client_owned, action_owned, rx).await;
        });
    } else {
        tokio::spawn(async move {
            let _permit = deps_c.approval.acquire_gate().await;
            if deps_c.auto_deny_on_session_lock.load(Ordering::Acquire)
                && deps_c.approval.is_workstation_locked()
            {
                deps_c.record_audit(&client_owned, &action_owned, AuditOutcome::Blocked);
                return;
            }
            let mut rx = deps_c.approval.open_gate(
                approval.clone(),
                &client_owned,
                &action_owned,
                false,
            );
            if let Ok(outcome) = rx.try_recv() {
                if outcome.state == ApprovalState::LockedOut {
                    deps_c.record_audit(&client_owned, &action_owned, AuditOutcome::Blocked);
                    return;
                }
            }
            deps_c.record_audit(
                &client_owned,
                &format!("gate_open:{action_owned}"),
                AuditOutcome::Ok,
            );
            deps_c.events.emit_json(
                "agent:prompt_opened",
                serde_json::json!({ "prompt": approval }),
            );
            drive_bridge_gate_timer(deps_c, client_owned, action_owned, rx).await;
        });
    }

    Ok(())
}

pub(super) async fn drive_bridge_gate_timer(
    deps: BridgeRuntimeDeps,
    client_name: String,
    action_type: String,
    mut rx: tokio::sync::oneshot::Receiver<crate::command_bus::ApprovalResolutionOutcome>,
) {
    let mut ticker = tokio::time::interval(Duration::from_secs(1));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    ticker.tick().await;

    loop {
        tokio::select! {
            res = &mut rx => {
                if let Ok(outcome) = res {
                    let audit_outcome = match outcome.state {
                        ApprovalState::Allowed | ApprovalState::AlwaysAllowed | ApprovalState::ChoiceSelected => AuditOutcome::Ok,
                        ApprovalState::Expired => AuditOutcome::Expired,
                        ApprovalState::LockedOut => AuditOutcome::Blocked,
                        _ => AuditOutcome::Denied,
                    };
                    deps.record_audit(&client_name, &action_type, audit_outcome);
                }
                break;
            }
            _ = ticker.tick() => {
                if let Some(tick_res) = deps.approval.tick_active(1) {
                    match tick_res {
                        TickResult::Tick { request_id, remaining_secs } => {
                            emit_prompt_tick(&*deps.events, &request_id, remaining_secs);
                        }
                        TickResult::Expired(outcome) => {
                            emit_prompt_resolved(&*deps.events, Some(&deps.outbound_tx), &outcome);
                            deps.record_audit(&client_name, &action_type, AuditOutcome::Expired);
                            break;
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn push_ack(out: &mut Vec<String>, ack: BridgeAck) {
    if let Ok(s) = serde_json::to_string(&ack) {
        out.push(s);
    }
}
