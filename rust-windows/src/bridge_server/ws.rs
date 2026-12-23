use super::*;

pub(super) async fn handle_ws_upgrade(
    State(deps): State<BridgeRuntimeDeps>,
    tls_tag: Option<Extension<TlsConnectionTag>>,
    peer_ip_tag: Option<Extension<PeerIpTag>>,
    headers: HeaderMap,
    uri: Uri,
    ws: WebSocketUpgrade,
) -> Response {
    let is_tls = tls_tag.map(|Extension(t)| t.0).unwrap_or(false);
    let peer_ip = peer_ip_tag.map(|Extension(p)| p.0);
    let authorized = match authorize_http_request(&deps, &headers, &uri, is_tls, peer_ip).await {
        Ok(auth) => auth,
        Err(resp) => return resp,
    };

    ws.on_upgrade(move |socket| handle_ws_connection(socket, deps, authorized.auth))
}

struct ClientCountGuard {
    deps: BridgeRuntimeDeps,
    session_id: u64,
}

impl Drop for ClientCountGuard {
    fn drop(&mut self) {
        self.deps.session_registry.unregister(self.session_id);
        self.deps.active_clients.fetch_sub(1, Ordering::AcqRel);
        if let Ok(cfg) = self.deps.config.try_read() {
            self.deps.emit_status(cfg.transport, cfg.port, None);
        }
    }
}

pub(super) struct WsClientSessionState {
    pub(super) session_id: u64,
    pub(super) authenticated_device_id: Option<String>,
    pub(super) authenticated_via_bootstrap: bool,
    pub(super) client_name: String,
    pub(super) protocol_v12: bool,
    pub(super) hello_negotiated: bool,
    pub(super) negotiated_caps: HashSet<String>,
    pub(super) metrics_interval_ms: u64,
    pub(super) last_media_snapshot: Option<GsmtcNowPlayingDto>,
    pub(super) last_audio_json: Option<String>,
    pub(super) last_stay_awake: Option<StayAwakeStateSnapshot>,
    pub(super) locally_sent_resolved: HashSet<String>,
}

impl WsClientSessionState {
    pub(super) fn new(session_id: u64, auth: &BridgeAuthContext) -> Self {
        Self {
            session_id,
            authenticated_device_id: auth.device_id().map(str::to_string),
            authenticated_via_bootstrap: auth.is_bootstrap(),
            client_name: "DeskDeck-Android".to_string(),
            protocol_v12: false,
            hello_negotiated: false,
            negotiated_caps: HashSet::new(),
            metrics_interval_ms: 1000,
            last_media_snapshot: None,
            last_audio_json: None,
            last_stay_awake: None,
            locally_sent_resolved: HashSet::new(),
        }
    }

    pub(super) fn allows(&self, cfg: &PersistedAndroidBridgeConfig, cap: &str) -> bool {
        self.protocol_v12
            && self.negotiated_caps.contains(cap)
            && cfg.capabilities.get(cap).copied().unwrap_or(false)
    }
}

pub(super) struct InboundProcessResult {
    pub(super) outbound_json: Vec<String>,
    pub(super) interval_changed: bool,
}

/// Maps an outbound Bridge v1.2 event `type` to the optional capability required to deliver it.
/// `None` denotes base v1.2 events (such as `devops`, `notify`, `ack`) delivered after `hello`.
pub(super) fn required_capability_for_outbound_type(msg_type: &str) -> Option<&'static str> {
    match msg_type {
        "agent_prompt" | "agent_prompt_resolved" => Some("agents_mirror"),
        "media" => Some("media_lyrics"),
        "audio" => Some("audio_mixer"),
        "notes_sync" => Some("notes_sync"),
        "stay_awake" | "pomodoro" => Some("stay_awake_pomodoro"),
        "brightness" | "power_profile" | "obs" => Some("notch_controls"),
        _ => None,
    }
}

pub(super) async fn collect_live_tick_frames(
    deps: &BridgeRuntimeDeps,
    session: &mut WsClientSessionState,
) -> Vec<String> {
    if deps.active_clients.load(Ordering::Acquire) == 0 {
        return Vec::new();
    }

    let cfg = deps.config.read().await.clone();
    let mut frames = Vec::new();

    if session.allows(&cfg, "system_stats") {
        let snapshot = collect_system_snapshot_json(deps).await;
        if let Ok(json) = serde_json::to_string(&snapshot) {
            frames.push(json);
        }
    }

    if session.allows(&cfg, "media_lyrics") {
        let np = deps.media_service.now_playing();
        *deps.last_now_playing.write().await = Some(np.clone());
        match classify_media_change(session.last_media_snapshot.as_ref(), &np) {
            MediaEmissionKind::None => {}
            MediaEmissionKind::Full => {
                if let Some(media_json) = build_media_ws_json(&np) {
                    session.last_media_snapshot = Some(np);
                    frames.push(media_json);
                }
            }
            MediaEmissionKind::PositionTick => {
                if let Some(tick_json) = build_media_position_tick_ws_json(&np) {
                    session.last_media_snapshot = Some(np);
                    frames.push(tick_json);
                }
            }
        }
    }

    if session.allows(&cfg, "audio_mixer") {
        let sessions = deps.media_service.audio_sessions();
        if let Some(audio_json) = build_audio_mixer_ws_json(&sessions) {
            if session.last_audio_json.as_deref() != Some(&audio_json) {
                session.last_audio_json = Some(audio_json.clone());
                frames.push(audio_json);
            }
        }
    }

    if session.allows(&cfg, "stay_awake_pomodoro") {
        let snap = deps.stay_awake_manager.snapshot();
        if session.last_stay_awake != Some(snap) {
            session.last_stay_awake = Some(snap);
            if let Some(json) = build_stay_awake_ws_json(snap) {
                frames.push(json);
            }
        }
    }

    frames
}

async fn handle_ws_connection(
    socket: WebSocket,
    deps: BridgeRuntimeDeps,
    auth: BridgeAuthContext,
) {
    let (session_id, mut shutdown_rx) = deps
        .session_registry
        .register(auth.device_id().map(str::to_string));
    deps.active_clients.fetch_add(1, Ordering::AcqRel);
    let current_cfg = deps.config.read().await.clone();
    deps.emit_status(current_cfg.transport, current_cfg.port, None);
    let _guard = ClientCountGuard {
        deps: deps.clone(),
        session_id,
    };

    let (mut sender, mut receiver) = socket.split();
    let mut session = WsClientSessionState::new(session_id, &auth);
    let mut outbound_rx = deps.outbound_tx.subscribe();
    let mut outbound_open = true;

    let mut metrics_ticker = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_millis(800),
        Duration::from_millis(session.metrics_interval_ms),
    );
    metrics_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = &mut shutdown_rx => {
                let _ = sender
                    .send(Message::Close(Some(axum::extract::ws::CloseFrame {
                        code: 4001,
                        reason: std::borrow::Cow::Borrowed("device_revoked"),
                    })))
                    .await;
                let _ = sender.close().await;
                break;
            }
            maybe_frame = receiver.next() => {
                let Some(Ok(frame)) = maybe_frame else {
                    break;
                };
                let text = match frame {
                    Message::Text(t) => t,
                    Message::Close(_) => break,
                    Message::Ping(payload) => {
                        let _ = sender.send(Message::Pong(payload)).await;
                        continue;
                    }
                    _ => continue,
                };

                let parsed: BridgeInboundMessage = match serde_json::from_str(&text) {
                    Ok(msg) => msg,
                    Err(err) => {
                        let ack = BridgeAck::failure(
                            "unknown",
                            "parse_error",
                            format!("Invalid message JSON: {err}"),
                            unix_timestamp_ms().max(0) as u64,
                        );
                        if let Ok(json) = serde_json::to_string(&ack) {
                            let _ = sender.send(Message::Text(json)).await;
                        }
                        continue;
                    }
                };

                let result = process_inbound_message(&deps, &mut session, parsed).await;
                if result.interval_changed {
                    metrics_ticker = tokio::time::interval_at(
                        tokio::time::Instant::now() + Duration::from_millis(session.metrics_interval_ms),
                        Duration::from_millis(session.metrics_interval_ms),
                    );
                    metrics_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                }
                for reply in result.outbound_json {
                    if sender.send(Message::Text(reply)).await.is_err() {
                        return;
                    }
                }
            }
            recv_res = outbound_rx.recv(), if outbound_open => {
                match recv_res {
                    Ok(msg) => {
                        let cfg = deps.config.read().await.clone();
                        let parsed_val = serde_json::from_str::<serde_json::Value>(&msg).ok();
                        let msg_type = parsed_val
                            .as_ref()
                            .and_then(|v| v.get("type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");

                        let required_cap = required_capability_for_outbound_type(msg_type);
                        if let Some(cap) = required_cap {
                            if !session.allows(&cfg, cap) {
                                continue;
                            }
                        } else if !session.hello_negotiated {
                            continue;
                        }

                        if msg_type == "agent_prompt_resolved" {
                            if let Some(pid) = parsed_val
                                .as_ref()
                                .and_then(|v| v.get("promptId"))
                                .and_then(|v| v.as_str())
                            {
                                if session.locally_sent_resolved.remove(pid) {
                                    continue;
                                }
                            }
                        }
                        if msg_type == "media" {
                            session.last_media_snapshot = Some(deps.media_service.now_playing());
                        } else if msg_type == "audio" {
                            session.last_audio_json = Some(msg.clone());
                        }
                        if sender.send(Message::Text(msg)).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => {
                        outbound_open = false;
                    }
                }
            }
            _ = metrics_ticker.tick() => {
                for frame in collect_live_tick_frames(&deps, &mut session).await {
                    if sender.send(Message::Text(frame)).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}
