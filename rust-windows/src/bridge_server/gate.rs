use super::*;

const MAX_PENDING_ANDROID_GATES: usize = 1;
static PENDING_ANDROID_GATES: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

struct PendingGateGuard;
impl Drop for PendingGateGuard {
    fn drop(&mut self) {
        PENDING_ANDROID_GATES.fetch_sub(1, Ordering::AcqRel);
    }
}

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
        // Bound queued Android gate tasks so a paired device cannot starve the shared MCP/Notch gate.
        let prev = PENDING_ANDROID_GATES.fetch_add(1, Ordering::AcqRel);
        if prev >= MAX_PENDING_ANDROID_GATES {
            PENDING_ANDROID_GATES.fetch_sub(1, Ordering::AcqRel);
            deps.record_audit(client_name, &format!("gate_busy:{action_type}"), AuditOutcome::Blocked);
            return Err(ApprovalState::Expired);
        }
        let guard = PendingGateGuard;
        tokio::spawn(async move {
            let _guard = guard;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_ack_serializes_success_and_failure_payloads() {
        let mut out = Vec::new();
        push_ack(&mut out, BridgeAck::success("r-1", "shelf_push", "ok", 100));
        push_ack(&mut out, BridgeAck::failure("r-2", "system_power", "denied", 200));
        assert_eq!(out.len(), 2);

        let v1: serde_json::Value = serde_json::from_str(&out[0]).unwrap();
        assert_eq!(v1["ok"], true);
        assert_eq!(v1["requestId"], "r-1");
        assert_eq!(v1["commandType"], "shelf_push");

        let v2: serde_json::Value = serde_json::from_str(&out[1]).unwrap();
        assert_eq!(v2["ok"], false);
        assert_eq!(v2["requestId"], "r-2");
        assert_eq!(v2["commandType"], "system_power");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn queue_critical_notch_gate_opens_prompt_and_records_resolution_audit() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-bridge-gate-unit-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = super::super::tests::make_test_deps(&dir, "tok-gate");

        let _ = queue_critical_notch_gate(
            &deps,
            "Pixel-9",
            "req-pwr-1",
            "system_power",
            "Suspend PC requested".to_string(),
        );

        let prompt = deps
            .approval
            .current_prompt()
            .expect("critical gate prompt must be active immediately");
        assert_eq!(prompt.request_id, "ab-req-pwr-1");
        assert_eq!(prompt.channel, CommandChannel::Android);
        assert!(prompt.title.contains("system_power"));

        // Resolve as Denied from Notch
        let outcome = deps
            .approval
            .resolve(
                "ab-req-pwr-1",
                ApprovalState::Denied,
                None,
                ResolutionSource::Notch,
            )
            .expect("resolve gate");
        assert_eq!(outcome.state, ApprovalState::Denied);

        // Wait briefly for the spawned timer task to record the final audit row
        for _ in 0..40 {
            let rows = deps.db.lock().unwrap().list_audit("android", "all", 20).unwrap();
            if rows.iter().any(|r| r.action == "system_power" && r.outcome == "denied") {
                break;
            }
            tokio::task::yield_now().await;
            tokio::time::sleep(Duration::from_millis(5)).await;
        }

        let rows = deps.db.lock().unwrap().list_audit("android", "all", 20).unwrap();
        assert!(rows.iter().any(|r| r.action == "gate_open:system_power" && r.outcome == "ok"));
        assert!(rows.iter().any(|r| r.action == "system_power" && r.outcome == "denied"));

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted.iter().any(|(e, _)| e == "agent:prompt_opened"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
