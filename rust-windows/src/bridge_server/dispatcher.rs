use super::*;

pub(super) fn inbound_request_meta(msg: &BridgeInboundMessage) -> (Option<&str>, &'static str) {
    match msg {
        BridgeInboundMessage::Hello { request_id, .. } => (Some(request_id.as_str()), "hello"),
        BridgeInboundMessage::SubscribeMetrics { .. } => (None, "subscribe_metrics"),
        BridgeInboundMessage::Audio { request_id, .. } => (Some(request_id.as_str()), "audio"),
        BridgeInboundMessage::Media { request_id, .. } => (Some(request_id.as_str()), "media"),
        BridgeInboundMessage::SystemBrightness { request_id, .. }
        | BridgeInboundMessage::Brightness { request_id, .. } => {
            (Some(request_id.as_str()), "system_brightness")
        }
        BridgeInboundMessage::SystemPower { request_id, .. } => {
            (Some(request_id.as_str()), "system_power")
        }
        BridgeInboundMessage::ProcessKill { request_id, .. } => {
            (Some(request_id.as_str()), "process_kill")
        }
        BridgeInboundMessage::AgentReply { request_id, .. } => {
            (Some(request_id.as_str()), "agent_reply")
        }
        BridgeInboundMessage::NoteUpsert { request_id, .. } => {
            (Some(request_id.as_str()), "note_upsert")
        }
        BridgeInboundMessage::StayAwakeSet { request_id, .. } => {
            (Some(request_id.as_str()), "stay_awake_set")
        }
        BridgeInboundMessage::PomodoroControl { request_id, .. } => {
            (Some(request_id.as_str()), "pomodoro_control")
        }
        BridgeInboundMessage::NotchControl { request_id, .. } => {
            (Some(request_id.as_str()), "notch_control")
        }
        BridgeInboundMessage::ShelfPush { request_id, .. } => {
            (Some(request_id.as_str()), "shelf_push")
        }
        BridgeInboundMessage::PhoneStatus { request_id, .. } => (
            request_id.as_deref().filter(|s| !s.trim().is_empty()),
            "phone_status",
        ),
        BridgeInboundMessage::Action { request_id, .. } => (Some(request_id.as_str()), "action"),
        BridgeInboundMessage::Obs { request_id, .. } => (Some(request_id.as_str()), "obs"),
        BridgeInboundMessage::Rule { request_id, .. } => (Some(request_id.as_str()), "rule"),
        BridgeInboundMessage::PowerProfile { request_id, .. } => {
            (Some(request_id.as_str()), "power_profile")
        }
    }
}

pub(super) async fn process_inbound_message(
    deps: &BridgeRuntimeDeps,
    session: &mut WsClientSessionState,
    msg: BridgeInboundMessage,
) -> InboundProcessResult {
    let ts_ms = unix_timestamp_ms().max(0) as u64;
    let cfg = deps.config.read().await.clone();
    let cap_enabled = |cap: &str| cfg.capabilities.get(cap).copied().unwrap_or(false);

    let mut outbound_json = Vec::new();
    let mut interval_changed = false;

    if !matches!(msg, BridgeInboundMessage::Hello { .. }) && !session.hello_negotiated {
        let (req_id_opt, action_label) = inbound_request_meta(&msg);
        deps.record_audit(
            &session.client_name,
            &format!("{action_label}:hello_required"),
            AuditOutcome::Blocked,
        );
        if let Some(req_id) = req_id_opt {
            push_ack(
                &mut outbound_json,
                BridgeAck::failure(
                    req_id.to_string(),
                    action_label,
                    "Handshake hello required before sending commands",
                    ts_ms,
                ),
            );
        }
        return InboundProcessResult {
            outbound_json,
            interval_changed,
        };
    }

    // SEC-M9: Refuse all inbound commands once the bridge has been disabled.
    if !cfg.enabled {
        return InboundProcessResult {
            outbound_json,
            interval_changed,
        };
    }

    match msg {
        BridgeInboundMessage::Hello {
            request_id,
            client,
            protocol_version,
            mode: _,
            capabilities,
            pairing_session_id,
            device_id: requested_device_id,
        } => {
            session.client_name = {
                let cleaned: String = client
                    .trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(64)
                    .collect();
                let cleaned = cleaned.trim();
                if cleaned.is_empty() {
                    "DeskDeck Android".to_string()
                } else {
                    cleaned.to_string()
                }
            };

            let non_empty_sid = pairing_session_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());

            // SEC-05: Wi-Fi LAN bootstrap enrollment strictly requires a valid, single-use 60s QR session.
            if cfg.transport == AndroidTransportMode::WifiLanWss
                && (session.authenticated_via_bootstrap || non_empty_sid.is_some())
            {
                let valid = match non_empty_sid {
                    Some(sid) => deps
                        .qr_session
                        .lock()
                        .ok()
                        .and_then(|mut guard| {
                            let res = guard
                                .as_ref()
                                .map(|qr| qr.validate_pairing_attempt(sid, Instant::now()))
                                .unwrap_or(Err(BridgeGuardError::QrSessionExpired));
                            if res.is_ok() {
                                // Consume atomically so a QR session can enroll exactly one device.
                                *guard = None;
                            }
                            Some(res)
                        })
                        .unwrap_or(Err(BridgeGuardError::QrSessionExpired)),
                    None => Err(BridgeGuardError::QrSessionExpired),
                };

                if let Err(err) = valid {
                    let (_, code) = err.http_status_and_code();
                    deps.record_audit(&session.client_name, &format!("hello:{code}"), AuditOutcome::Blocked);
                    let req_id = if request_id.is_empty() {
                        "hello".to_string()
                    } else {
                        request_id
                    };
                    push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(req_id, "hello", code, ts_ms),
                    );
                    return InboundProcessResult {
                        outbound_json,
                        interval_changed,
                    };
                }
            }

            let style = deps.shell_style.read().await.clone();
            let bind_mode = match cfg.transport {
                AndroidTransportMode::UsbAdbLoopback => "usb",
                AndroidTransportMode::WifiLanWss => "wifi_wss",
                AndroidTransportMode::BluetoothRfcomm => "bluetooth_rfcomm",
            };
            let mut hello_ack = build_hello_ack(
                &protocol_version,
                &capabilities,
                &cfg.capabilities,
                bind_mode,
                &style,
            );

            let fp_prefix = match cfg.transport {
                AndroidTransportMode::UsbAdbLoopback => Some("USB-ADB".to_string()),
                AndroidTransportMode::WifiLanWss => deps
                    .qr_session
                    .lock()
                    .ok()
                    .and_then(|g| {
                        g.as_ref()
                            .map(|s| fingerprint_short_prefix(&s.fingerprint_sha256))
                    })
                    .or_else(|| Some("TLS-1.3".to_string())),
                AndroidTransportMode::BluetoothRfcomm => Some("BT-RFCOMM".to_string()),
            };

            let (resolved_device, minted_token): (PairedAndroidDeviceRecord, Option<String>) =
                if let Some(auth_dev_id) = session.authenticated_device_id.clone() {
                    // Authenticated via per-device token: verify the device still exists in paired_devices.
                    let existing = cfg.paired_devices.iter().find(|d| d.id == auth_dev_id).cloned();
                    let Some(mut record) = existing else {
                        deps.record_audit(&auth_dev_id, "hello:device_revoked", AuditOutcome::Blocked);
                        let req_id = if request_id.is_empty() {
                            "hello".to_string()
                        } else {
                            request_id
                        };
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(req_id, "hello", "DEVICE_REVOKED", ts_ms),
                        );
                        return InboundProcessResult {
                            outbound_json,
                            interval_changed,
                        };
                    };
                    record.name = session.client_name.clone();
                    record.transport = cfg.transport;
                    record.protocol_version = hello_ack.protocol_version.clone();
                    record.last_seen_iso = format!("{ts_ms}");
                    if fp_prefix.is_some() {
                        record.fingerprint_prefix = fp_prefix;
                    }
                    (record, None)
                } else if session.authenticated_via_bootstrap {
                    // Authorized bootstrap pairing or one-time legacy upgrade: mint a per-device token.
                    let sanitized_requested_id = requested_device_id
                        .as_deref()
                        .map(str::trim)
                        .filter(|id| {
                            !id.is_empty()
                                && id.len() <= 64
                                && id
                                    .bytes()
                                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
                        })
                        .map(str::to_string);

                    let device_id = match sanitized_requested_id {
                        Some(req_id)
                            if !cfg
                                .paired_devices
                                .iter()
                                .any(|d| d.id == req_id && d.token_hash.is_some()) =>
                        {
                            req_id
                        }
                        _ => generate_unique_device_id(&session.client_name),
                    };

                    let mut token_hash = None;
                    let mut token_created_at_iso = None;
                    let mut provisioned_token = None;

                    if let Some(hmac_key) = deps.resolve_hmac_key() {
                        if let Ok(raw_token) = mint_device_token() {
                            let digest = compute_device_token_hash(&hmac_key, &device_id, &raw_token);
                            token_hash = Some(digest);
                            token_created_at_iso = Some(format!("{ts_ms}"));
                            provisioned_token = Some(raw_token.to_string());
                        }
                    }

                    let record = PairedAndroidDeviceRecord {
                        id: device_id.clone(),
                        name: session.client_name.clone(),
                        model: "Android".to_string(),
                        transport: cfg.transport,
                        protocol_version: hello_ack.protocol_version.clone(),
                        last_seen_iso: format!("{ts_ms}"),
                        fingerprint_prefix: fp_prefix,
                        token_hash,
                        token_created_at_iso,
                    };

                    session.authenticated_device_id = Some(device_id.clone());
                    session.authenticated_via_bootstrap = false;
                    deps.session_registry
                        .bind_device(session.session_id, device_id);

                    (record, provisioned_token)
                } else {
                    deps.record_audit(&session.client_name, "hello:unauthorized", AuditOutcome::Blocked);
                    let req_id = if request_id.is_empty() {
                        "hello".to_string()
                    } else {
                        request_id
                    };
                    push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(req_id, "hello", "UNAUTHORIZED", ts_ms),
                    );
                    return InboundProcessResult {
                        outbound_json,
                        interval_changed,
                    };
                };

            // Upsert device record in live runtime config (capped at 16 devices) and notify persistence callback.
            const MAX_PAIRED_DEVICES: usize = 16;
            {
                let mut live_cfg = deps.config.write().await;
                if let Some(slot) = live_cfg
                    .paired_devices
                    .iter_mut()
                    .find(|d| d.id == resolved_device.id)
                {
                    *slot = resolved_device.clone();
                } else {
                    if live_cfg.paired_devices.len() >= MAX_PAIRED_DEVICES {
                        deps.record_audit(
                            &session.client_name,
                            "hello:device_limit",
                            AuditOutcome::Blocked,
                        );
                        let req_id = if request_id.is_empty() {
                            "hello".to_string()
                        } else {
                            request_id
                        };
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(req_id, "hello", "PairedDeviceLimitReached", ts_ms),
                        );
                        return InboundProcessResult {
                            outbound_json,
                            interval_changed,
                        };
                    }
                    live_cfg.paired_devices.insert(0, resolved_device.clone());
                }
            }
            if let Some(cb) = deps.on_device_paired.as_ref() {
                cb(resolved_device.clone());
            }

            hello_ack.device_id = Some(resolved_device.id.clone());
            hello_ack.device_token = minted_token;

            session.hello_negotiated = true;
            session.protocol_v12 = hello_ack.protocol_version == "1.2";
            session.negotiated_caps = hello_ack.enabled_capabilities.iter().cloned().collect();

            if let Ok(s) = serde_json::to_string(&hello_ack) {
                outbound_json.push(s);
            }

            deps.events.emit_json(
                "bridge:device_paired",
                serde_json::json!({ "device": resolved_device.without_token_hash() }),
            );
            deps.events.emit_json(
                "bridge:device_presence",
                serde_json::json!({ "deviceId": resolved_device.id, "connected": true }),
            );
            deps.record_audit(
                &resolved_device.id,
                &format!("hello:v{}", hello_ack.protocol_version),
                AuditOutcome::Ok,
            );

            if !request_id.is_empty() {
                let ack = BridgeAck::success(request_id, "hello", "Handshake complete", ts_ms);
                if let Ok(s) = serde_json::to_string(&ack) {
                    outbound_json.push(s);
                }
            }

            if session.allows(&cfg, "notes_sync") {
                if let Ok(db) = deps.db.lock() {
                    if let Ok(notes) = db.list_notes() {
                        if let Ok(sync_json) = serde_json::to_string(&serde_json::json!({
                            "type": "notes_sync",
                            "notes": notes,
                        })) {
                            outbound_json.push(sync_json);
                        }
                    }
                }
            }
            if session.allows(&cfg, "media_lyrics") {
                let np = deps.media_service.now_playing();
                if let Some(media_json) = build_media_ws_json(&np) {
                    session.last_media_snapshot = Some(np);
                    outbound_json.push(media_json);
                }
            }
            if session.allows(&cfg, "audio_mixer") {
                let sessions = deps.media_service.audio_sessions();
                if let Some(audio_json) = build_audio_mixer_ws_json(&sessions) {
                    session.last_audio_json = Some(audio_json.clone());
                    outbound_json.push(audio_json);
                }
            }
            if session.allows(&cfg, "stay_awake_pomodoro") {
                let sa = deps.stay_awake_manager.snapshot();
                session.last_stay_awake = Some(sa);
                if let Some(sa_json) = build_stay_awake_ws_json(sa) {
                    outbound_json.push(sa_json);
                }
                if let Ok(pomo) = deps.pomodoro_state.lock() {
                    if let Some(pomo_json) = build_pomodoro_ws_json(&pomo) {
                        outbound_json.push(pomo_json);
                    }
                }
            }
        }
        BridgeInboundMessage::SubscribeMetrics { interval_ms } => {
            let next_interval = interval_ms.unwrap_or(1000).clamp(500, 10_000);
            interval_changed = next_interval != session.metrics_interval_ms;
            session.metrics_interval_ms = next_interval;

            if session.allows(&cfg, "system_stats") {
                let snapshot = collect_system_snapshot_json(deps).await;
                if let Ok(json) = serde_json::to_string(&snapshot) {
                    outbound_json.push(json);
                }
            }
        }
        BridgeInboundMessage::Audio {
            request_id,
            target,
            channel_id,
            volume,
            is_muted,
            output_device,
        } => {
            if !cap_enabled("audio_mixer") {
                deps.record_audit(&session.client_name, "audio", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "audio", "audio_mixer disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if target == "output_device" {
                let selected = output_device
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty());
                match selected {
                    Some(dev) => {
                        let media_svc = deps.media_service.clone();
                        let dev_owned = dev.to_string();
                        let switch_res = tokio::task::spawn_blocking(move || {
                            media_svc.set_audio_output_device(&dev_owned)
                        })
                        .await
                        .unwrap_or_else(|e| Err(format!("Audio output switch task failed: {e}")));
                        match switch_res {
                            Ok(updated_np) => {
                                let selected_label = updated_np
                                    .output_device
                                    .as_deref()
                                    .unwrap_or(dev)
                                    .to_string();
                                deps.events.emit_json(
                                    "bridge:audio_output_selected",
                                    serde_json::json!({ "outputDevice": selected_label }),
                                );
                                *deps.last_now_playing.write().await = Some(updated_np.clone());
                                if let Some(media_json) = build_media_ws_json(&updated_np) {
                                    session.last_media_snapshot = Some(updated_np.clone());
                                    let _ = deps.outbound_tx.send(media_json);
                                }
                                deps.record_audit(
                                    &session.client_name,
                                    "audio:output_device",
                                    AuditOutcome::Ok,
                                );
                                push_ack(
                                    &mut outbound_json,
                                    BridgeAck::success(
                                        request_id,
                                        "audio",
                                        format!("Output device selected: {selected_label}"),
                                        ts_ms,
                                    ),
                                );
                            }
                            Err(e) => {
                                deps.record_audit(
                                    &session.client_name,
                                    "audio:output_device",
                                    AuditOutcome::Denied,
                                );
                                push_ack(
                                    &mut outbound_json,
                                    BridgeAck::failure(request_id, "audio", e, ts_ms),
                                );
                            }
                        }
                    }
                    None => {
                        deps.record_audit(&session.client_name, "audio:output_device", AuditOutcome::Denied);
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(request_id, "audio", "Missing outputDevice", ts_ms),
                        );
                    }
                }
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let session_id = channel_id
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(target);
            let media_svc = deps.media_service.clone();
            let res = tokio::task::spawn_blocking(move || {
                media_svc.set_audio_session(&session_id, Some(volume), Some(is_muted))
            })
            .await
            .unwrap_or_else(|e| Err(format!("WASAPI task failed: {e}")));
            let ack = match res {
                Ok(()) => {
                    deps.record_audit(&session.client_name, "audio", AuditOutcome::Ok);
                    BridgeAck::success(request_id, "audio", "Audio updated", ts_ms)
                }
                Err(e) => {
                    deps.record_audit(&session.client_name, "audio", AuditOutcome::Denied);
                    BridgeAck::failure(request_id, "audio", e, ts_ms)
                }
            };
            push_ack(&mut outbound_json, ack);
        }
        BridgeInboundMessage::Media {
            request_id,
            command,
            value,
        } => {
            if !cap_enabled("media_lyrics") {
                deps.record_audit(&session.client_name, "media", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "media", "media_lyrics disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let media_svc = deps.media_service.clone();
            let media_res = if command == "volume" || command == "mute" {
                let vol_arg = if command == "volume" {
                    value.map(|v| v.clamp(0, 100) as u8)
                } else {
                    None
                };
                let mute_arg = if command == "mute" {
                    Some(value.unwrap_or(1) != 0)
                } else {
                    vol_arg.map(|v| v == 0)
                };
                tokio::task::spawn_blocking(move || {
                    media_svc
                        .set_audio_session("master", vol_arg, mute_arg)
                        .map(|_| true)
                })
                .await
                .unwrap_or_else(|e| Err(format!("Master audio task failed: {e}")))
            } else {
                let mapped_cmd = match command.as_str() {
                    "play_pause" | "toggle_play" => ("toggle_play", None),
                    "play" => ("play", None),
                    "pause" => ("pause", None),
                    "next" => ("next", None),
                    "previous" | "prev" => ("previous", None),
                    "seek" => ("seek", value.map(|v| v.max(0) as u32)),
                    other => (other, None),
                };
                let cmd_owned = mapped_cmd.0.to_string();
                let seek_arg = mapped_cmd.1;
                tokio::task::spawn_blocking(move || {
                    media_svc.send_media_command(&cmd_owned, seek_arg)
                })
                .await
                .unwrap_or_else(|e| Err(format!("GSMTC task failed: {e}")))
            };
            let ack = match media_res {
                Ok(_) => {
                    deps.record_audit(&session.client_name, &format!("media:{command}"), AuditOutcome::Ok);
                    BridgeAck::success(request_id, "media", "Media command dispatched", ts_ms)
                }
                Err(e) => {
                    deps.record_audit(&session.client_name, &format!("media:{command}"), AuditOutcome::Denied);
                    BridgeAck::failure(request_id, "media", e, ts_ms)
                }
            };
            push_ack(&mut outbound_json, ack);
        }
        BridgeInboundMessage::SystemBrightness {
            request_id,
            brightness_percent,
        }
        | BridgeInboundMessage::Brightness {
            request_id,
            brightness_percent,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "system_brightness", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "system_brightness", "notch_controls disabled", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if deps.media_service.is_live() {
                let res = tokio::task::spawn_blocking(move || {
                    set_display_brightness(brightness_percent)
                })
                .await
                .unwrap_or_else(|e| Err(format!("Brightness task failed: {e}")));
                match res {
                    Ok(dto) => {
                        crate::hardware_audio::update_cached_brightness_percent(Some(dto.percent));
                        if let Some(ws_json) = build_brightness_ws_json(dto.percent) {
                            let _ = deps.outbound_tx.send(ws_json);
                        }
                        deps.events
                            .emit_json("brightness:updated", serde_json::json!(&dto));
                        deps.record_audit(&session.client_name, "system_brightness", AuditOutcome::Ok);
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::success(
                                request_id,
                                "system_brightness",
                                format!("Brightness set to {}%", dto.percent),
                                ts_ms,
                            ),
                        );
                    }
                    Err(e) => {
                        deps.record_audit(
                            &session.client_name,
                            "system_brightness",
                            AuditOutcome::Denied,
                        );
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(request_id, "system_brightness", e, ts_ms),
                        );
                    }
                }
            } else {
                let clamped = brightness_percent.min(100);
                crate::hardware_audio::update_cached_brightness_percent(Some(clamped));
                if let Some(ws_json) = build_brightness_ws_json(clamped) {
                    let _ = deps.outbound_tx.send(ws_json);
                }
                deps.record_audit(&session.client_name, "system_brightness", AuditOutcome::Ok);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(
                        request_id,
                        "system_brightness",
                        "Brightness acknowledged",
                        ts_ms,
                    ),
                );
            }
        }
        BridgeInboundMessage::SystemPower { request_id, action } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "system_power", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "system_power",
                        "notch_controls disabled",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if deps.auto_deny_on_session_lock.load(Ordering::Acquire)
                && deps.approval.is_workstation_locked()
            {
                deps.record_audit(&session.client_name, "system_power", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "system_power",
                        "Workstation locked (WTS_SESSION_LOCK)",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let normalized = action.trim().to_ascii_lowercase();
            if !matches!(
                normalized.as_str(),
                "lock" | "display_off" | "sleep" | "restart" | "shutdown"
            ) {
                deps.record_audit(
                    &session.client_name,
                    "system_power:invalid",
                    AuditOutcome::Denied,
                );
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "system_power",
                        "Invalid system_power action",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if cfg.require_notch_confirm_for_power_and_kill {
                match queue_critical_notch_gate(
                    deps,
                    &session.client_name,
                    &request_id,
                    "system_power",
                    format!("Solicitud de energía desde Android: {normalized}"),
                ) {
                    Ok(()) => push_ack(
                        &mut outbound_json,
                        BridgeAck::success(
                            request_id,
                            "system_power",
                            "Awaiting Notch confirmation (120s gate)",
                            ts_ms,
                        ),
                    ),
                    Err(ApprovalState::LockedOut) => push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(
                            request_id,
                            "system_power",
                            "Workstation locked (WTS_SESSION_LOCK)",
                            ts_ms,
                        ),
                    ),
                    Err(_) => push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(
                            request_id,
                            "system_power",
                            "Approval gate busy",
                            ts_ms,
                        ),
                    ),
                }
            } else {
                deps.events.emit_json(
                    "bridge:system_power",
                    serde_json::json!({ "action": normalized }),
                );
                deps.record_audit(
                    &session.client_name,
                    &format!("system_power:{normalized}"),
                    AuditOutcome::Ok,
                );
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(
                        request_id,
                        "system_power",
                        format!("System power dispatched: {normalized}"),
                        ts_ms,
                    ),
                );
            }
        }
        BridgeInboundMessage::ProcessKill {
            request_id,
            pid,
            name,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "process_kill", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "process_kill",
                        "notch_controls disabled",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if deps.auto_deny_on_session_lock.load(Ordering::Acquire)
                && deps.approval.is_workstation_locked()
            {
                deps.record_audit(&session.client_name, "process_kill", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "process_kill",
                        "Workstation locked (WTS_SESSION_LOCK)",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if pid == 0 {
                deps.record_audit(
                    &session.client_name,
                    "process_kill:invalid",
                    AuditOutcome::Denied,
                );
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "process_kill",
                        "Invalid process_kill pid (must be > 0)",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if cfg.require_notch_confirm_for_power_and_kill {
                match queue_critical_notch_gate(
                    deps,
                    &session.client_name,
                    &request_id,
                    "process_kill",
                    format!("Finalizar proceso {name} (PID {pid})"),
                ) {
                    Ok(()) => push_ack(
                        &mut outbound_json,
                        BridgeAck::success(
                            request_id,
                            "process_kill",
                            "Awaiting Notch confirmation (120s gate)",
                            ts_ms,
                        ),
                    ),
                    Err(ApprovalState::LockedOut) => push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(
                            request_id,
                            "process_kill",
                            "Workstation locked (WTS_SESSION_LOCK)",
                            ts_ms,
                        ),
                    ),
                    Err(_) => push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(
                            request_id,
                            "process_kill",
                            "Approval gate busy",
                            ts_ms,
                        ),
                    ),
                }
            } else {
                deps.events.emit_json(
                    "bridge:process_kill",
                    serde_json::json!({
                        "pid": pid,
                        "name": name,
                    }),
                );
                deps.record_audit(&session.client_name, "process_kill", AuditOutcome::Ok);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(
                        request_id,
                        "process_kill",
                        format!("Process kill dispatched: PID {pid}"),
                        ts_ms,
                    ),
                );
            }
        }
        BridgeInboundMessage::AgentReply {
            request_id,
            prompt_id,
            decision,
            choice_label,
        } => {
            if !cap_enabled("agents_mirror") {
                deps.record_audit(&session.client_name, "agent_reply", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "agent_reply", "agents_mirror disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let resolved_state = match decision.as_str() {
                "allow" => Some(ApprovalState::Allowed),
                "always_allow" => Some(ApprovalState::AlwaysAllowed),
                "deny" => Some(ApprovalState::Denied),
                "choice" => Some(ApprovalState::ChoiceSelected),
                _ => None,
            };
            let Some(next_state) = resolved_state else {
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "agent_reply", "Invalid decision", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            };

            match deps.approval.resolve(
                &prompt_id,
                next_state,
                choice_label,
                ResolutionSource::Android,
            ) {
                Ok(outcome) => {
                    deps.events.emit_json(
                        "agent:prompt_resolved",
                        serde_json::json!({
                            "requestId": outcome.request_id,
                            "resolution": outcome.state,
                            "choiceLabel": outcome.choice_label,
                            "resolvedBy": "android",
                        }),
                    );
                    if let Some(ws_msg) =
                        format_agent_prompt_resolved_ws_json(&outcome.request_id, outcome.state)
                    {
                        outbound_json.push(ws_msg.clone());
                        session.locally_sent_resolved.insert(outcome.request_id.clone());
                        let _ = deps.outbound_tx.send(ws_msg);
                    }
                    deps.record_audit(&session.client_name, &format!("agent_reply:{decision}"), AuditOutcome::Ok);
                    push_ack(&mut outbound_json, BridgeAck::success(request_id, "agent_reply", "Decision applied", ts_ms));
                }
                Err(ResolveError::UnauthorizedSource) => {
                    deps.record_audit(
                        &session.client_name,
                        "agent_reply:unauthorized_source",
                        AuditOutcome::Blocked,
                    );
                    push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(
                            request_id,
                            "agent_reply",
                            "Notch-only approval cannot be resolved from Android",
                            ts_ms,
                        ),
                    );
                }
                Err(_) => {
                    push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(request_id, "agent_reply", "No matching pending approval", ts_ms),
                    );
                }
            }
        }
        BridgeInboundMessage::NoteUpsert {
            request_id,
            note_id,
            title,
            body,
            pinned,
            deleted,
        } => {
            if !cap_enabled("notes_sync") {
                deps.record_audit(&session.client_name, "note_upsert", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "note_upsert", "notes_sync disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if deleted {
                let db_res = deps.db.lock().ok().and_then(|db| {
                    db.delete_note(&note_id).ok()?;
                    db.list_notes().ok()
                });
                if let Some(notes) = db_res {
                    deps.events.emit_json(
                        "bridge:note_deleted",
                        serde_json::json!({
                            "noteId": note_id,
                        }),
                    );
                    if let Ok(sync_json) = serde_json::to_string(&serde_json::json!({
                        "type": "notes_sync",
                        "notes": notes,
                    })) {
                        outbound_json.push(sync_json.clone());
                        let _ = deps.outbound_tx.send(sync_json);
                    }
                    deps.record_audit(&session.client_name, "note_delete", AuditOutcome::Ok);
                    push_ack(&mut outbound_json, BridgeAck::success(request_id, "note_upsert", "Note deleted", ts_ms));
                } else {
                    push_ack(&mut outbound_json, BridgeAck::failure(request_id, "note_upsert", "SQLite error", ts_ms));
                }
            } else {
                let note = StoredNote {
                    note_id: note_id.clone(),
                    title: title.clone(),
                    body: body.clone(),
                    pinned,
                    updated_at_ms: ts_ms as i64,
                };
                let db_res = deps.db.lock().ok().and_then(|db| {
                    db.upsert_note(&note).ok()?;
                    db.list_notes().ok()
                });
                if let Some(notes) = db_res {
                    deps.events.emit_json(
                        "bridge:note_upsert",
                        serde_json::json!({
                            "noteId": note_id,
                            "title": title,
                            "body": body,
                            "pinned": pinned,
                            "updatedAtMs": note.updated_at_ms,
                        }),
                    );
                    if let Ok(sync_json) = serde_json::to_string(&serde_json::json!({
                        "type": "notes_sync",
                        "notes": notes,
                    })) {
                        outbound_json.push(sync_json.clone());
                        let _ = deps.outbound_tx.send(sync_json);
                    }
                    deps.record_audit(&session.client_name, "note_upsert", AuditOutcome::Ok);
                    push_ack(&mut outbound_json, BridgeAck::success(request_id, "note_upsert", "Note saved", ts_ms));
                } else {
                    push_ack(&mut outbound_json, BridgeAck::failure(request_id, "note_upsert", "SQLite error", ts_ms));
                }
            }
        }
        BridgeInboundMessage::StayAwakeSet {
            request_id,
            enabled,
            duration_minutes,
        } => {
            if !cap_enabled("stay_awake_pomodoro") {
                deps.record_audit(&session.client_name, "stay_awake_set", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "stay_awake_set", "stay_awake_pomodoro disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let ack = match deps.stay_awake_manager.set(enabled, Some(duration_minutes)) {
                Ok(snap) => {
                    deps.stay_awake_active.store(snap.enabled, Ordering::Release);
                    session.last_stay_awake = Some(snap);
                    deps.events.emit_json(
                        "bridge:stay_awake_set",
                        serde_json::json!({
                            "enabled": snap.enabled,
                            "durationMinutes": snap.duration_minutes,
                            "remainingSeconds": snap.remaining_seconds,
                        }),
                    );
                    if let Some(ws_json) = build_stay_awake_ws_json(snap) {
                        outbound_json.push(ws_json.clone());
                        let _ = deps.outbound_tx.send(ws_json);
                    }
                    deps.record_audit(&session.client_name, "stay_awake_set", AuditOutcome::Ok);
                    BridgeAck::success(request_id, "stay_awake_set", "Stay Awake updated", ts_ms)
                }
                Err(e) => BridgeAck::failure(request_id, "stay_awake_set", e, ts_ms),
            };
            push_ack(&mut outbound_json, ack);
        }
        BridgeInboundMessage::PomodoroControl {
            request_id,
            command,
            duration_minutes,
        } => {
            if !cap_enabled("stay_awake_pomodoro") {
                deps.record_audit(&session.client_name, "pomodoro_control", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "pomodoro_control", "stay_awake_pomodoro disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let cmd_lower = command.to_ascii_lowercase();
            let updated_snap = if let Ok(mut pomo) = deps.pomodoro_state.lock() {
                let target_mins = duration_minutes
                    .filter(|&m| m > 0)
                    .map(|m| m.clamp(1, 120));
                match cmd_lower.as_str() {
                    "start" | "resume" => {
                        if let Some(m) = target_mins {
                            pomo.total_seconds = m * 60;
                            if pomo.remaining_seconds == 0 || pomo.remaining_seconds > pomo.total_seconds {
                                pomo.remaining_seconds = pomo.total_seconds;
                            }
                        }
                        pomo.is_running = true;
                    }
                    "pause" | "stop" => {
                        pomo.is_running = false;
                    }
                    "reset" => {
                        if let Some(m) = target_mins {
                            pomo.total_seconds = m * 60;
                        }
                        pomo.remaining_seconds = pomo.total_seconds;
                        pomo.is_running = false;
                    }
                    "skip" => {
                        let is_focus = pomo.mode_label.eq_ignore_ascii_case("focus");
                        let next_mins = target_mins.unwrap_or(if is_focus { 5 } else { 25 });
                        pomo.mode_label = if is_focus {
                            "Short Break".to_string()
                        } else {
                            "Focus".to_string()
                        };
                        pomo.total_seconds = next_mins * 60;
                        pomo.remaining_seconds = pomo.total_seconds;
                        pomo.is_running = false;
                    }
                    _ => {}
                }
                Some(pomo.clone())
            } else {
                None
            };
            deps.events.emit_json(
                "bridge:pomodoro_control",
                serde_json::json!({
                    "command": command,
                    "durationMinutes": duration_minutes,
                }),
            );
            if let Some(snap) = updated_snap {
                if let Some(ws_json) = build_pomodoro_ws_json(&snap) {
                    let _ = deps.outbound_tx.send(ws_json);
                }
            }
            deps.record_audit(&session.client_name, &format!("pomodoro:{command}"), AuditOutcome::Ok);
            push_ack(&mut outbound_json, BridgeAck::success(request_id, "pomodoro_control", "Pomodoro updated", ts_ms));
        }
        BridgeInboundMessage::NotchControl {
            request_id,
            action,
            view_id,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "notch_control", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "notch_control", "notch_controls disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let normalized_action = action.trim().to_ascii_lowercase();
            const ALLOWED_NOTCH_ACTIONS: &[&str] = &[
                "open_view",
                "collapse",
                "toggle_shell_style",
                "start_dictation",
                "toggle_clipboard",
            ];
            if !ALLOWED_NOTCH_ACTIONS.contains(&normalized_action.as_str()) {
                deps.record_audit(&session.client_name, "notch_control:invalid", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "notch_control",
                        format!("Unsupported notch action '{action}'"),
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let clean_view_id = view_id.as_deref().map(str::trim).filter(|v| !v.is_empty());
            if normalized_action == "open_view" {
                const ALLOWED_VIEWS: &[&str] = &[
                    "home",
                    "music",
                    "lyrics",
                    "audio",
                    "pomodoro",
                    "camera",
                    "water",
                    "shelf",
                    "todo",
                    "telemetry",
                    "ai",
                    "queue",
                    "agents",
                    "pill",
                ];
                if let Some(view) = clean_view_id {
                    if !ALLOWED_VIEWS.contains(&view) {
                        deps.record_audit(&session.client_name, "notch_control:invalid_view", AuditOutcome::Blocked);
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(
                                request_id,
                                "notch_control",
                                format!("Unsupported notch viewId '{view}'"),
                                ts_ms,
                            ),
                        );
                        return InboundProcessResult {
                            outbound_json,
                            interval_changed,
                        };
                    }
                }
            }
            deps.events.emit_json(
                "bridge:notch_control",
                serde_json::json!({
                    "action": normalized_action,
                    "viewId": clean_view_id,
                }),
            );
            deps.record_audit(&session.client_name, &format!("notch_control:{normalized_action}"), AuditOutcome::Ok);
            push_ack(&mut outbound_json, BridgeAck::success(request_id, "notch_control", "Notch action dispatched", ts_ms));
        }
        BridgeInboundMessage::ShelfPush {
            request_id,
            kind,
            title,
            content,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "shelf_push", AuditOutcome::Blocked);
                push_ack(&mut outbound_json, BridgeAck::failure(request_id, "shelf_push", "notch_controls disabled", ts_ms));
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            match persist_and_emit_shelf_push(&deps, &session.client_name, &kind, &title, &content)
            {
                Ok(_) => push_ack(
                    &mut outbound_json,
                    BridgeAck::success(request_id, "shelf_push", "Added to Notch Shelf", ts_ms),
                ),
                Err(e) => push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "shelf_push", e, ts_ms),
                ),
            }
        }
        BridgeInboundMessage::PhoneStatus {
            request_id,
            device_id: _,
            battery_percent,
            is_charging,
        } => {
            // SEC-L3: Derive presence identity from the authenticated session, never untrusted payload.
            let id = session
                .authenticated_device_id
                .clone()
                .unwrap_or_else(|| {
                    format!(
                        "dev-{}",
                        session.client_name.to_ascii_lowercase().replace(' ', "-")
                    )
                });
            deps.events.emit_json(
                "bridge:device_presence",
                serde_json::json!({
                    "deviceId": id,
                    "connected": true,
                    "batteryPercent": battery_percent,
                    "isCharging": is_charging,
                }),
            );
            if let Some(req_id) = request_id.filter(|s| !s.trim().is_empty()) {
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(req_id, "phone_status", "Phone status updated", ts_ms),
                );
            }
        }
        BridgeInboundMessage::Action {
            request_id,
            id,
            label,
            action_type,
            payload,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "action", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "action", "notch_controls disabled", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if id.trim().is_empty() || action_type.trim().is_empty() {
                deps.record_audit(&session.client_name, "action:invalid", AuditOutcome::Denied);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "action", "Missing macro id or actionType", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if deps.auto_deny_on_session_lock.load(Ordering::Acquire)
                && deps.approval.is_workstation_locked()
            {
                deps.record_audit(&session.client_name, "action", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "action",
                        "Workstation locked (WTS_SESSION_LOCK)",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            // SEC-M7: Validate macro against whitelist BEFORE emitting UI events.
            let classified = match macro_exec::classify_whitelisted_macro(&action_type, &payload) {
                Ok(c) => c,
                Err(err_msg) => {
                    deps.record_audit(
                        &session.client_name,
                        &format!("action:{}:denied", action_type.trim()),
                        AuditOutcome::Denied,
                    );
                    push_ack(
                        &mut outbound_json,
                        BridgeAck::failure(request_id, "action", err_msg, ts_ms),
                    );
                    return InboundProcessResult {
                        outbound_json,
                        interval_changed,
                    };
                }
            };
            let power_plan_target = match classified {
                macro_exec::WhitelistedMacro::PowerPlan(plan) => Some(plan),
                _ => None,
            };
            deps.events.emit_json(
                "bridge:macro_action",
                serde_json::json!({
                    "id": id,
                    "label": label,
                    "actionType": action_type,
                    "payload": payload,
                }),
            );
            if deps.media_service.is_live() {
                let at = action_type.clone();
                let pl = payload.clone();
                let lb = label.clone();
                let exec_res = tokio::task::spawn_blocking(move || {
                    macro_exec::execute_whitelisted_macro(&at, &pl, &lb)
                })
                .await
                .unwrap_or_else(|e| Err(format!("Macro task error: {e}")));
                match exec_res {
                    Ok(msg) => {
                        if let Some(plan) = power_plan_target {
                            crate::hardware_audio::update_cached_power_profile(Some(plan));
                            if let Some(ws_json) = build_power_profile_ws_json(plan) {
                                let _ = deps.outbound_tx.send(ws_json);
                            }
                        }
                        deps.record_audit(
                            &session.client_name,
                            &format!("action:{}", action_type.trim()),
                            AuditOutcome::Ok,
                        );
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::success(request_id, "action", msg, ts_ms),
                        );
                    }
                    Err(err_msg) => {
                        deps.record_audit(
                            &session.client_name,
                            &format!("action:{}:denied", action_type.trim()),
                            AuditOutcome::Denied,
                        );
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(request_id, "action", err_msg, ts_ms),
                        );
                    }
                }
            } else {
                if let Some(plan) = power_plan_target {
                    crate::hardware_audio::update_cached_power_profile(Some(plan));
                    if let Some(ws_json) = build_power_profile_ws_json(plan) {
                        let _ = deps.outbound_tx.send(ws_json);
                    }
                }
                deps.record_audit(
                    &session.client_name,
                    &format!("action:{}", action_type.trim()),
                    AuditOutcome::Ok,
                );
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(request_id, "action", format!("Action dispatched: {label}"), ts_ms),
                );
            }
        }
        BridgeInboundMessage::Obs { request_id, on_air } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "obs", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "obs", "notch_controls disabled", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            deps.events.emit_json(
                "bridge:obs_toggled",
                serde_json::json!({
                    "onAir": on_air,
                }),
            );
            if let Some(ws_json) = build_obs_ws_json(on_air, None) {
                let _ = deps.outbound_tx.send(ws_json);
            }
            deps.record_audit(&session.client_name, "obs", AuditOutcome::Ok);
            push_ack(
                &mut outbound_json,
                BridgeAck::success(
                    request_id,
                    "obs",
                    if on_air {
                        "OBS On Air enabled"
                    } else {
                        "OBS On Air disabled"
                    },
                    ts_ms,
                ),
            );
        }
        BridgeInboundMessage::Rule {
            request_id,
            rule_id,
            active,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "rule", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "rule", "notch_controls disabled", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            if rule_id.trim().is_empty() {
                deps.record_audit(&session.client_name, "rule:invalid", AuditOutcome::Denied);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "rule", "Missing ruleId", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            deps.events.emit_json(
                "bridge:rule_toggled",
                serde_json::json!({
                    "ruleId": rule_id,
                    "active": active,
                }),
            );
            deps.record_audit(&session.client_name, "rule", AuditOutcome::Ok);
            push_ack(
                &mut outbound_json,
                BridgeAck::success(request_id, "rule", format!("Rule {rule_id} updated"), ts_ms),
            );
        }
        BridgeInboundMessage::PowerProfile {
            request_id,
            profile,
        } => {
            if !cap_enabled("notch_controls") {
                deps.record_audit(&session.client_name, "power_profile", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(request_id, "power_profile", "notch_controls disabled", ts_ms),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            }
            let Some(normalized) = normalize_power_profile(&profile) else {
                deps.record_audit(&session.client_name, "power_profile:invalid", AuditOutcome::Blocked);
                push_ack(
                    &mut outbound_json,
                    BridgeAck::failure(
                        request_id,
                        "power_profile",
                        "Invalid power profile (expected gaming, silent, or performance)",
                        ts_ms,
                    ),
                );
                return InboundProcessResult {
                    outbound_json,
                    interval_changed,
                };
            };
            deps.events.emit_json(
                "bridge:power_profile_set",
                serde_json::json!({
                    "profile": normalized,
                }),
            );
            if deps.media_service.is_live() {
                let prof = normalized.to_string();
                let power_res = tokio::task::spawn_blocking(move || {
                    macro_exec::apply_windows_power_profile(&prof)
                })
                .await
                .unwrap_or_else(|e| Err(format!("Power profile task error: {e}")));
                match power_res {
                    Ok(msg) => {
                        crate::hardware_audio::update_cached_power_profile(Some(normalized));
                        if let Some(ws_json) = build_power_profile_ws_json(normalized) {
                            let _ = deps.outbound_tx.send(ws_json);
                        }
                        deps.record_audit(
                            &session.client_name,
                            &format!("power_profile:{normalized}"),
                            AuditOutcome::Ok,
                        );
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::success(request_id, "power_profile", msg, ts_ms),
                        );
                    }
                    Err(err_msg) => {
                        deps.record_audit(
                            &session.client_name,
                            &format!("power_profile:{normalized}:denied"),
                            AuditOutcome::Denied,
                        );
                        push_ack(
                            &mut outbound_json,
                            BridgeAck::failure(request_id, "power_profile", err_msg, ts_ms),
                        );
                    }
                }
            } else {
                crate::hardware_audio::update_cached_power_profile(Some(normalized));
                if let Some(ws_json) = build_power_profile_ws_json(normalized) {
                    let _ = deps.outbound_tx.send(ws_json);
                }
                deps.record_audit(
                    &session.client_name,
                    &format!("power_profile:{normalized}"),
                    AuditOutcome::Ok,
                );
                push_ack(
                    &mut outbound_json,
                    BridgeAck::success(
                        request_id,
                        "power_profile",
                        format!("Power profile set to {normalized}"),
                        ts_ms,
                    ),
                );
            }
        }
    }

    InboundProcessResult {
        outbound_json,
        interval_changed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbound_request_meta_maps_request_ids_and_action_labels() {
        let hello: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"hello","requestId":"r-hello","client":"Pixel","protocolVersion":"1.2","mode":"USB_ADB","capabilities":[]}"#,
        )
        .unwrap();
        assert_eq!(inbound_request_meta(&hello), (Some("r-hello"), "hello"));

        let sub: BridgeInboundMessage =
            serde_json::from_str(r#"{"type":"subscribe_metrics","intervalMs":1500}"#).unwrap();
        assert_eq!(inbound_request_meta(&sub), (None, "subscribe_metrics"));

        let shelf: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"shelf_push","requestId":"r-sh","kind":"text","title":"T","content":"Body"}"#,
        )
        .unwrap();
        assert_eq!(inbound_request_meta(&shelf), (Some("r-sh"), "shelf_push"));

        let power: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"system_power","requestId":"r-pwr","action":"sleep"}"#,
        )
        .unwrap();
        assert_eq!(inbound_request_meta(&power), (Some("r-pwr"), "system_power"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn process_inbound_message_requires_hello_negotiates_caps_and_routes_commands() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-bridge-dispatch-unit-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = super::super::tests::make_test_deps(&dir, "tok-dispatch");
        let mut session = WsClientSessionState::new(1, &BridgeAuthContext::BootstrapToken);

        // 1. Pre-hello command is rejected with hello_required audit and failure ack
        let pre_hello_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"shelf_push","requestId":"r-pre","kind":"text","title":"T","content":"Early"}"#,
        )
        .unwrap();
        let pre_res = process_inbound_message(&deps, &mut session, pre_hello_msg).await;
        assert!(!session.hello_negotiated);
        assert_eq!(pre_res.outbound_json.len(), 1);
        let pre_ack: serde_json::Value = serde_json::from_str(&pre_res.outbound_json[0]).unwrap();
        assert_eq!(pre_ack["ok"], false);
        assert_eq!(pre_ack["requestId"], "r-pre");

        // 2. Hello negotiates v1.2 capabilities and emits bridge:device_paired
        {
            let mut cfg = deps.config.write().await;
            cfg.capabilities.insert("notch_controls".to_string(), true);
            cfg.capabilities.insert("notes_sync".to_string(), true);
            cfg.capabilities.insert("system_stats".to_string(), true);
            cfg.capabilities.insert("agents_mirror".to_string(), true);
            cfg.capabilities.insert("power_processes".to_string(), true);
            cfg.require_notch_confirm_for_power_and_kill = true;
        }
        let hello_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"hello","requestId":"r-h1","client":"Pixel-9","protocolVersion":"1.2","mode":"USB_ADB","capabilities":["notch_controls","notes_sync","system_stats","agents_mirror","power_processes"]}"#,
        )
        .unwrap();
        let hello_res = process_inbound_message(&deps, &mut session, hello_msg).await;
        assert!(session.hello_negotiated);
        assert!(session.protocol_v12);
        assert_eq!(session.client_name, "Pixel-9");
        assert!(hello_res.outbound_json.iter().any(|s| s.contains("\"type\":\"hello_ack\"")));

        // 3. SubscribeMetrics clamps interval and flags interval_changed
        let sub_msg: BridgeInboundMessage =
            serde_json::from_str(r#"{"type":"subscribe_metrics","intervalMs":2500}"#).unwrap();
        let sub_res = process_inbound_message(&deps, &mut session, sub_msg).await;
        assert!(sub_res.interval_changed);
        assert_eq!(session.metrics_interval_ms, 2500);

        // 4. ShelfPush persists item to SQLite and returns success ack
        let shelf_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"shelf_push","requestId":"r-sh1","kind":"text","title":"Clip","content":"Saved via WS"}"#,
        )
        .unwrap();
        let shelf_res = process_inbound_message(&deps, &mut session, shelf_msg).await;
        assert_eq!(shelf_res.outbound_json.len(), 1);
        let shelf_ack: serde_json::Value = serde_json::from_str(&shelf_res.outbound_json[0]).unwrap();
        assert_eq!(shelf_ack["ok"], true);
        assert_eq!(deps.db.lock().unwrap().list_shelf_items().unwrap().len(), 1);

        // 4b. NotchControl accepts toggle_clipboard & valid open_view, rejects unsupported action/viewId
        let clip_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"notch_control","requestId":"r-nc1","action":"toggle_clipboard"}"#,
        )
        .unwrap();
        let clip_res = process_inbound_message(&deps, &mut session, clip_msg).await;
        let clip_ack: serde_json::Value = serde_json::from_str(&clip_res.outbound_json[0]).unwrap();
        assert_eq!(clip_ack["ok"], true);

        let home_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"notch_control","requestId":"r-nc2","action":"open_view","viewId":"home"}"#,
        )
        .unwrap();
        let home_res = process_inbound_message(&deps, &mut session, home_msg).await;
        let home_ack: serde_json::Value = serde_json::from_str(&home_res.outbound_json[0]).unwrap();
        assert_eq!(home_ack["ok"], true);

        let bad_action: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"notch_control","requestId":"r-nc3","action":"shell_exec"}"#,
        )
        .unwrap();
        let bad_res = process_inbound_message(&deps, &mut session, bad_action).await;
        let bad_ack: serde_json::Value = serde_json::from_str(&bad_res.outbound_json[0]).unwrap();
        assert_eq!(bad_ack["ok"], false);

        let bad_view: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"notch_control","requestId":"r-nc4","action":"open_view","viewId":"nonexistent"}"#,
        )
        .unwrap();
        let bad_view_res = process_inbound_message(&deps, &mut session, bad_view).await;
        let bad_view_ack: serde_json::Value = serde_json::from_str(&bad_view_res.outbound_json[0]).unwrap();
        assert_eq!(bad_view_ack["ok"], false);

        // 5. SystemPower queues critical Notch approval gate instead of executing immediately
        let power_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"system_power","requestId":"r-pwr1","action":"sleep"}"#,
        )
        .unwrap();
        let _power_res = process_inbound_message(&deps, &mut session, power_msg).await;
        let pending = deps
            .approval
            .current_prompt()
            .expect("system_power must queue critical Notch gate");
        assert_eq!(pending.request_id, "ab-r-pwr1");

        // Cleanly deny the pending gate so background task finishes
        let _ = deps.approval.resolve(
            "ab-r-pwr1",
            ApprovalState::Denied,
            None,
            ResolutionSource::Notch,
        );

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted.iter().any(|(e, _)| e == "bridge:device_paired"));
        assert!(emitted.iter().any(|(e, _)| e == "bridge:shelf_push"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:notch_control" && p["action"] == "toggle_clipboard"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:notch_control" && p["action"] == "open_view" && p["viewId"] == "home"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}

