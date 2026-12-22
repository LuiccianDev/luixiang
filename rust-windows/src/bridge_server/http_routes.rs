use super::*;

pub(super) async fn handle_health(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    peer_ip_tag: Option<Extension<PeerIpTag>>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let peer_ip = peer_ip_tag.map(|Extension(p)| p.0);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls, peer_ip).await {
        Ok(cfg) => cfg,
        Err(resp) => return resp,
    };

    let server_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "LUIXIANG-PC".to_string());
    let bind_mode = match persisted.transport {
        AndroidTransportMode::UsbAdbLoopback => "usb",
        AndroidTransportMode::WifiLanWss => "wifi_wss",
        AndroidTransportMode::BluetoothRfcomm => "bluetooth_rfcomm",
    };
    (
        StatusCode::OK,
        Json(serde_json::json!({
            "ok": true,
            "serverName": server_name,
            "version": env!("CARGO_PKG_VERSION"),
            "protocolVersion": "1.2",
            "bindMode": bind_mode,
            "activeClients": deps.active_clients.load(Ordering::Acquire),
            "timestampMs": unix_timestamp_ms(),
        })),
    )
        .into_response()
}

pub(super) async fn collect_system_snapshot_json(deps: &BridgeRuntimeDeps) -> serde_json::Value {
    let prev_cpu = deps.prev_cpu.clone();
    let telemetry = tokio::time::timeout(
        Duration::from_millis(800),
        tokio::task::spawn_blocking(move || {
            prev_cpu
                .lock()
                .ok()
                .and_then(|mut prev| sample_windows_telemetry(&mut prev).ok())
        }),
    )
    .await
    .ok()
    .and_then(|res| res.ok())
    .flatten();

    let dev_ports: Vec<serde_json::Value> = Vec::new();

    let now_playing = deps.media_service.now_playing();
    *deps.last_now_playing.write().await = Some(now_playing.clone());
    let stay_snap = deps.stay_awake_manager.snapshot();

    serde_json::json!({
        "ok": true,
        "type": "system",
        "cpuPercent": telemetry.as_ref().map(|t| t.cpu_percent).unwrap_or(0),
        "ramUsedGb": telemetry.as_ref().map(|t| t.ram_used_gb).unwrap_or(0.0),
        "ramTotalGb": telemetry.as_ref().map(|t| t.ram_total_gb).unwrap_or(0.0),
        "ramPercent": telemetry.as_ref().map(|t| t.ram_percent).unwrap_or(0),
        "stayAwake": stay_snap.enabled,
        "activeClients": deps.active_clients.load(Ordering::Acquire),
        "devPorts": dev_ports,
        "media": now_playing,
        "timestampMs": unix_timestamp_ms(),
    })
}

pub(super) fn build_stay_awake_ws_json(snap: StayAwakeStateSnapshot) -> Option<String> {
    serde_json::to_string(&serde_json::json!({
        "type": "stay_awake",
        "enabled": snap.enabled,
        "durationMinutes": snap.duration_minutes,
        "remainingSeconds": snap.remaining_seconds,
    }))
    .ok()
}

pub(super) fn build_pomodoro_ws_json(snap: &PomodoroStateSnapshot) -> Option<String> {
    serde_json::to_string(&serde_json::json!({
        "type": "pomodoro",
        "isRunning": snap.is_running,
        "remainingSeconds": snap.remaining_seconds,
        "totalSeconds": snap.total_seconds,
        "modeLabel": snap.mode_label,
    }))
    .ok()
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RestShelfPushRequest {
    #[serde(default)]
    request_id: String,
    #[serde(default = "default_shelf_kind")]
    kind: String,
    #[serde(default)]
    title: String,
    content: String,
}

fn default_shelf_kind() -> String {
    "text".to_string()
}

pub(super) fn persist_and_emit_shelf_push(
    deps: &BridgeRuntimeDeps,
    client_name: &str,
    kind: &str,
    title: &str,
    content: &str,
) -> Result<StoredShelfItem, String> {
    let clean_content = content.trim();
    if clean_content.is_empty() {
        return Err("Empty shelf content".to_string());
    }
    let clean_kind = if kind.trim().is_empty() {
        "text"
    } else {
        kind.trim()
    };
    let clean_title = if title.trim().is_empty() {
        if clean_kind == "link" {
            "Shared Link"
        } else {
            "Shared Snippet"
        }
    } else {
        title.trim()
    };
    let now_ms = unix_timestamp_ms();
    let item = StoredShelfItem {
        item_id: format!("sh-{now_ms}"),
        kind: clean_kind.to_string(),
        title: clean_title.to_string(),
        ref_value: clean_content.to_string(),
        added_at_ms: now_ms,
    };
    if let Ok(db) = deps.db.lock() {
        db.upsert_shelf_item(&item)?;
    }
    deps.events.emit_json(
        "bridge:shelf_push",
        serde_json::json!({
            "itemId": item.item_id,
            "kind": item.kind,
            "title": item.title,
            "content": item.ref_value,
            "addedAtMs": item.added_at_ms,
        }),
    );
    deps.record_audit(client_name, "shelf_push", AuditOutcome::Ok);
    Ok(item)
}

pub(super) async fn handle_rest_shelf_push(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    peer_ip_tag: Option<Extension<PeerIpTag>>,
    headers: HeaderMap,
    uri: Uri,
    Json(body): Json<RestShelfPushRequest>,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let peer_ip = peer_ip_tag.map(|Extension(p)| p.0);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls, peer_ip).await {
        Ok(cfg) => cfg,
        Err(resp) => return resp,
    };
    let ts_ms = unix_timestamp_ms().max(0) as u64;
    let req_id = if body.request_id.trim().is_empty() {
        format!("rest-shelf-{ts_ms}")
    } else {
        body.request_id.trim().to_string()
    };

    if !persisted
        .capabilities
        .get("notch_controls")
        .copied()
        .unwrap_or(false)
    {
        deps.record_audit("DeskDeck-HTTP", "shelf_push", AuditOutcome::Blocked);
        return (
            StatusCode::FORBIDDEN,
            Json(BridgeAck::failure(
                req_id,
                "shelf_push",
                "notch_controls disabled",
                ts_ms,
            )),
        )
            .into_response();
    }

    match persist_and_emit_shelf_push(
        &deps,
        "DeskDeck-HTTP",
        &body.kind,
        &body.title,
        &body.content,
    ) {
        Ok(_) => (
            StatusCode::OK,
            Json(BridgeAck::success(
                req_id,
                "shelf_push",
                "Added to Notch Shelf",
                ts_ms,
            )),
        )
            .into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(BridgeAck::failure(req_id, "shelf_push", e, ts_ms)),
        )
            .into_response(),
    }
}

pub(super) async fn handle_metrics(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    peer_ip_tag: Option<Extension<PeerIpTag>>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let peer_ip = peer_ip_tag.map(|Extension(p)| p.0);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls, peer_ip).await {
        Ok(cfg) => cfg,
        Err(resp) => return resp,
    };

    if !persisted
        .capabilities
        .get("system_stats")
        .copied()
        .unwrap_or(false)
    {
        return (
            StatusCode::FORBIDDEN,
            Json(BridgeErrorBody {
                ok: false,
                code: "CAPABILITY_DISABLED",
                message: "system_stats capability is disabled.".to_string(),
            }),
        )
            .into_response();
    }

    (StatusCode::OK, Json(collect_system_snapshot_json(&deps).await)).into_response()
}

pub(super) async fn handle_pair(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    peer_ip_tag: Option<Extension<PeerIpTag>>,
    headers: HeaderMap,
    uri: Uri,
    body: axum::body::Bytes,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let peer_ip = peer_ip_tag.map(|Extension(p)| p.0);
    if let Err(resp) = authorize_http_request(&deps, &headers, &uri, is_tls, peer_ip).await {
        return resp;
    }

    let Ok(req) = serde_json::from_slice::<PairRequest>(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(BridgeErrorBody {
                ok: false,
                code: "INVALID_PAYLOAD",
                message: "Invalid JSON pairing payload.".to_string(),
            }),
        )
            .into_response();
    };

    let pair_res = deps
        .qr_session
        .lock()
        .ok()
        .and_then(|mut guard| {
            let result = guard.as_ref().map(|session| {
                session
                    .validate_pairing_attempt(&req.session_id, Instant::now())
                    .map(|()| (session.session_id.clone(), session.fingerprint_sha256.clone()))
            });
            if matches!(result, Some(Ok(_))) {
                *guard = None;
            }
            result
        })
        .unwrap_or(Err(BridgeGuardError::QrSessionExpired));

    match pair_res {
        Ok((session_id, fingerprint_sha256)) => {
            deps.record_audit("DeskDeck-Pair", "pair_wifi_wss", AuditOutcome::Ok);
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "ok": true,
                    "paired": true,
                    "sessionId": session_id,
                    "fingerprintSha256": fingerprint_sha256,
                    "requestId": req.request_id,
                })),
            )
                .into_response()
        }
        Err(err) => {
            let (_, code) = err.http_status_and_code();
            deps.record_audit("DeskDeck-Pair", &format!("pair_rejected:{code}"), AuditOutcome::Blocked);
            guard_error_response(err)
        }
    }
}
