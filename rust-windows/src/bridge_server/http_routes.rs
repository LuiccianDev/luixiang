use super::*;

pub(super) async fn handle_health(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls).await {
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

#[derive(Debug, Clone, Default, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevOpsStatusSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deploy_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deploy_env: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_temp_c: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress_percent: Option<u32>,
}

/// Builds the canonical DeskDeck v1.2 `type: "system"` JSON payload with all documented telemetry
/// fields, omitting unavailable optional sensor fields so Android retains safe defaults.
pub(super) fn build_system_snapshot_json(
    telemetry: Option<&WindowsTelemetrySnapshot>,
    media_value: serde_json::Value,
    stay_awake: bool,
    active_clients: u32,
    timestamp_ms: i64,
) -> serde_json::Value {
    let dev_ports: Vec<serde_json::Value> = Vec::new();
    let mut payload = serde_json::Map::new();
    payload.insert("ok".to_string(), serde_json::json!(true));
    payload.insert("type".to_string(), serde_json::json!("system"));
    payload.insert(
        "cpuPercent".to_string(),
        serde_json::json!(telemetry.map(|t| t.cpu_percent).unwrap_or(0)),
    );
    payload.insert(
        "ramUsedGb".to_string(),
        serde_json::json!(telemetry.map(|t| t.ram_used_gb).unwrap_or(0.0)),
    );
    payload.insert(
        "ramTotalGb".to_string(),
        serde_json::json!(telemetry.map(|t| t.ram_total_gb).unwrap_or(0.0)),
    );
    payload.insert(
        "ramPercent".to_string(),
        serde_json::json!(telemetry.map(|t| t.ram_percent).unwrap_or(0)),
    );
    payload.insert(
        "netDownKbps".to_string(),
        serde_json::json!(telemetry.map(|t| t.net_down_kbps).unwrap_or(0.0)),
    );
    payload.insert(
        "netUpKbps".to_string(),
        serde_json::json!(telemetry.map(|t| t.net_up_kbps).unwrap_or(0.0)),
    );
    payload.insert(
        "uptime".to_string(),
        serde_json::json!(telemetry
            .map(|t| t.uptime.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("0m")),
    );
    payload.insert(
        "disks".to_string(),
        serde_json::json!(telemetry.map(|t| &t.disks[..]).unwrap_or(&[])),
    );
    payload.insert(
        "processes".to_string(),
        serde_json::json!(telemetry.map(|t| &t.processes[..]).unwrap_or(&[])),
    );

    if let Some(t) = telemetry {
        if let Some(v) = t.cpu_temp_c {
            payload.insert("cpuTempC".to_string(), serde_json::json!(v));
        }
        if let Some(ref v) = t.cpu_model {
            if !v.trim().is_empty() {
                payload.insert("cpuModel".to_string(), serde_json::json!(v));
            }
        }
        if let Some(v) = t.gpu_percent {
            payload.insert("gpuPercent".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.gpu_temp_c {
            payload.insert("gpuTempC".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.gpu_power_w {
            payload.insert("gpuPowerW".to_string(), serde_json::json!(v));
        }
        if let Some(ref v) = t.gpu_model {
            if !v.trim().is_empty() {
                payload.insert("gpuModel".to_string(), serde_json::json!(v));
            }
        }
        if let Some(v) = t.vram_used_gb {
            payload.insert("vramUsedGb".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.vram_total_gb {
            payload.insert("vramTotalGb".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.ping_ms {
            payload.insert("pingMs".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.packet_loss_percent {
            payload.insert("packetLossPercent".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.battery_percent {
            payload.insert("batteryPercent".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.battery_charging {
            payload.insert("batteryCharging".to_string(), serde_json::json!(v));
        }
        if let Some(v) = t.brightness_percent {
            payload.insert("brightnessPercent".to_string(), serde_json::json!(v.min(100)));
        }
        if let Some(ref v) = t.power_profile {
            if !v.trim().is_empty() {
                payload.insert("powerProfile".to_string(), serde_json::json!(v));
            }
        }
    }

    payload.insert("stayAwake".to_string(), serde_json::json!(stay_awake));
    payload.insert("activeClients".to_string(), serde_json::json!(active_clients));
    payload.insert("devPorts".to_string(), serde_json::json!(dev_ports));
    payload.insert("media".to_string(), media_value);
    payload.insert("timestampMs".to_string(), serde_json::json!(timestamp_ms));
    serde_json::Value::Object(payload)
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

    let now_playing = deps.media_service.now_playing();
    *deps.last_now_playing.write().await = Some(now_playing.clone());
    let media_value = build_media_ws_value(&now_playing);
    let stay_snap = deps.stay_awake_manager.snapshot();

    build_system_snapshot_json(
        telemetry.as_ref(),
        media_value,
        stay_snap.enabled,
        deps.active_clients.load(Ordering::Acquire),
        unix_timestamp_ms(),
    )
}

pub fn build_brightness_ws_json(percent: u8) -> Option<String> {
    serde_json::to_string(&serde_json::json!({
        "type": "brightness",
        "brightnessPercent": percent.min(100),
    }))
    .ok()
}

pub fn build_power_profile_ws_json(profile: &str) -> Option<String> {
    let normalized = normalize_power_profile(profile)?;
    serde_json::to_string(&serde_json::json!({
        "type": "power_profile",
        "profile": normalized,
    }))
    .ok()
}

pub fn build_obs_ws_json(on_air: bool, subtitle: Option<&str>) -> Option<String> {
    let mut payload = serde_json::Map::new();
    payload.insert("type".to_string(), serde_json::json!("obs"));
    payload.insert("onAir".to_string(), serde_json::json!(on_air));
    if let Some(sub) = subtitle.map(str::trim).filter(|s| !s.is_empty()) {
        payload.insert("subtitle".to_string(), serde_json::json!(sub));
    }
    serde_json::to_string(&serde_json::Value::Object(payload)).ok()
}

pub fn build_devops_ws_json(snap: &DevOpsStatusSnapshot) -> Option<String> {
    let mut payload = serde_json::Map::new();
    payload.insert("type".to_string(), serde_json::json!("devops"));
    if let Some(ref v) = snap.build_status {
        payload.insert("buildStatus".to_string(), serde_json::json!(v));
    }
    if let Some(ref v) = snap.build_branch {
        payload.insert("buildBranch".to_string(), serde_json::json!(v));
    }
    if let Some(ref v) = snap.deploy_status {
        payload.insert("deployStatus".to_string(), serde_json::json!(v));
    }
    if let Some(ref v) = snap.deploy_env {
        payload.insert("deployEnv".to_string(), serde_json::json!(v));
    }
    if let Some(v) = snap.room_temp_c {
        payload.insert("roomTempC".to_string(), serde_json::json!(v));
    }
    if let Some(v) = snap.progress_percent {
        payload.insert("progressPercent".to_string(), serde_json::json!(v.min(100)));
    }
    serde_json::to_string(&serde_json::Value::Object(payload)).ok()
}

pub fn build_notify_ws_json(title: &str, body: &str, accent: &str) -> Option<String> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return None;
    }
    let accent_lower = accent.trim().to_ascii_lowercase();
    let mapped_accent = match accent_lower.as_str() {
        "success" | "green" => "green",
        "warning" | "amber" | "orange" => "amber",
        "error" | "red" | "danger" => "red",
        "info" | "blue" | "cyan" => "blue",
        other if !other.is_empty() => other,
        _ => "green",
    };
    serde_json::to_string(&serde_json::json!({
        "type": "notify",
        "title": clean_title,
        "body": body.trim(),
        "accent": mapped_accent,
    }))
    .ok()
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
    headers: HeaderMap,
    uri: Uri,
    Json(body): Json<RestShelfPushRequest>,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls).await {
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
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let persisted = match authorize_http_request(&deps, &headers, &uri, is_tls).await {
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
    headers: HeaderMap,
    uri: Uri,
    body: axum::body::Bytes,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    if let Err(resp) = authorize_http_request(&deps, &headers, &uri, is_tls).await {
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
