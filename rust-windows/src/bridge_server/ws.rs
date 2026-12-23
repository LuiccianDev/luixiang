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

    ws.max_message_size(512 * 1024)
        .max_frame_size(128 * 1024)
        .on_upgrade(move |socket| handle_ws_connection(socket, deps, authorized.auth))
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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;

    #[test]
    fn ws_client_session_state_allows_requires_v12_negotiated_and_enabled_capability() {
        let mut cfg = PersistedAndroidBridgeConfig::default();
        cfg.capabilities.insert("media_lyrics".to_string(), true);

        let mut session = WsClientSessionState::new(1, &BridgeAuthContext::BootstrapToken);
        assert!(!session.allows(&cfg, "media_lyrics"));

        session.negotiated_caps.insert("media_lyrics".to_string());
        assert!(!session.allows(&cfg, "media_lyrics"), "Requires protocol_v12");

        session.protocol_v12 = true;
        assert!(session.allows(&cfg, "media_lyrics"));

        cfg.capabilities.insert("media_lyrics".to_string(), false);
        assert!(
            !session.allows(&cfg, "media_lyrics"),
            "Host config toggle off must immediately disallow capability"
        );
    }

    #[tokio::test]
    async fn ws_upgrade_requires_upgrade_and_authorizes_ws_uri_without_origin() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-bridge-ws-auth-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _events) = super::super::tests::make_test_deps(&dir, "ws-secret");
        let app = build_bridge_router(deps.clone());

        // Without WebSocket upgrade headers, Axum's WebSocketUpgrade extractor rejects with 400
        let non_upgrade = app
            .oneshot(
                Request::builder()
                    .uri("/ws")
                    .header("host", "127.0.0.1:8765")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(non_upgrade.status(), StatusCode::BAD_REQUEST);

        // Verify /ws authorization directly: missing token -> 401, Origin header -> 403, valid Bearer -> Ok
        let ws_uri: Uri = "/ws".parse().unwrap();
        let mut unauth_headers = HeaderMap::new();
        unauth_headers.insert("host", "127.0.0.1:8765".parse().unwrap());
        let unauth_resp = authorize_http_request(&deps, &unauth_headers, &ws_uri, false, None)
            .await
            .unwrap_err();
        assert_eq!(unauth_resp.status(), StatusCode::UNAUTHORIZED);

        let mut origin_headers = HeaderMap::new();
        origin_headers.insert("host", "127.0.0.1:8765".parse().unwrap());
        origin_headers.insert("origin", "https://attacker.example".parse().unwrap());
        origin_headers.insert("authorization", "Bearer ws-secret".parse().unwrap());
        let origin_resp = authorize_http_request(&deps, &origin_headers, &ws_uri, false, None)
            .await
            .unwrap_err();
        assert_eq!(origin_resp.status(), StatusCode::FORBIDDEN);

        let mut valid_headers = HeaderMap::new();
        valid_headers.insert("host", "127.0.0.1:8765".parse().unwrap());
        valid_headers.insert("authorization", "Bearer ws-secret".parse().unwrap());
        assert!(authorize_http_request(&deps, &valid_headers, &ws_uri, false, None)
            .await
            .is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn collect_live_tick_frames_respects_active_clients_and_deduplicates_state() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-bridge-ws-tick-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _events) = super::super::tests::make_test_deps(&dir, "ws-tick");

        {
            let mut cfg = deps.config.write().await;
            cfg.capabilities.insert("media_lyrics".to_string(), true);
            cfg.capabilities.insert("audio_mixer".to_string(), true);
            cfg.capabilities.insert("stay_awake_pomodoro".to_string(), true);
            cfg.capabilities.insert("system_stats".to_string(), false);
        }

        let mut session = WsClientSessionState::new(1, &BridgeAuthContext::BootstrapToken);
        session.protocol_v12 = true;
        session.hello_negotiated = true;
        session.negotiated_caps.insert("media_lyrics".to_string());
        session.negotiated_caps.insert("audio_mixer".to_string());
        session
            .negotiated_caps
            .insert("stay_awake_pomodoro".to_string());

        // Zero active clients -> no frames emitted
        assert!(collect_live_tick_frames(&deps, &mut session).await.is_empty());

        // One active client -> first tick emits media and stay_awake frames (audio omitted when no sessions)
        deps.active_clients.store(1, Ordering::Release);
        let first = collect_live_tick_frames(&deps, &mut session).await;
        assert!(first.iter().any(|f| f.contains("\"type\":\"media\"")));
        assert!(first.iter().any(|f| f.contains("\"type\":\"stay_awake\"")));

        // Second tick with unchanged state deduplicates all frames
        let second = collect_live_tick_frames(&deps, &mut session).await;
        assert!(
            second.is_empty(),
            "Unchanged media/audio/stay_awake snapshots should be deduplicated"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
