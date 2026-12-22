    use super::*;
    use std::path::PathBuf;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    struct TestEvents(Mutex<Vec<(String, serde_json::Value)>>);

    impl BridgeEventSink for TestEvents {
        fn emit_json(&self, event: &str, payload: serde_json::Value) {
            if let Ok(mut g) = self.0.lock() {
                g.push((event.to_string(), payload));
            }
        }
    }

    fn make_test_deps(dir: &std::path::Path, token: &str) -> (BridgeRuntimeDeps, Arc<TestEvents>) {
        let db = Arc::new(Mutex::new(
            LocalDatabase::open(&dir.join("bridge_test.db")).expect("sqlite"),
        ));
        let mut cfg = PersistedAndroidBridgeConfig::default();
        cfg.enabled = true;
        cfg.transport = AndroidTransportMode::UsbAdbLoopback;
        cfg.port = 0;

        let events = Arc::new(TestEvents(Mutex::new(Vec::new())));
        let (outbound_tx, _) = broadcast::channel(32);
        let tok = token.to_string();
        let stay_awake_active = Arc::new(AtomicBool::new(false));
        let deps = BridgeRuntimeDeps {
            config: Arc::new(RwLock::new(cfg)),
            shell_style: Arc::new(RwLock::new("notch".to_string())),
            db,
            approval: Arc::new(ApprovalCoordinator::new()),
            outbound_tx,
            stay_awake_active: Arc::clone(&stay_awake_active),
            stay_awake_manager: StayAwakeManager::mock_for_tests(stay_awake_active),
            media_service: MediaServiceHandle::mock_for_tests(Default::default()),
            pomodoro_state: Arc::new(Mutex::new(PomodoroStateSnapshot::default())),
            prev_cpu: Arc::new(Mutex::new(None)),
            active_clients: Arc::new(AtomicU32::new(0)),
            listening: Arc::new(AtomicBool::new(false)),
            last_now_playing: Arc::new(RwLock::new(None)),
            events: events.clone(),
            token_reader: Arc::new(move || Some(Zeroizing::new(tok.clone()))),
            certs_dir: dir.join("certs"),
            qr_session: Arc::new(Mutex::new(None)),
            auth_reject_limiter: Arc::new(Mutex::new(AuthRejectAuditLimiter::new())),
        };
        (deps, events)
    }

    async fn send_raw_http(addr: std::net::SocketAddr, req: &str) -> String {
        let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
        stream.write_all(req.as_bytes()).await.expect("write");
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let res = tokio::time::timeout(
                std::time::Duration::from_secs(3),
                stream.read(&mut chunk),
            )
            .await
            .expect("http read timeout");
            match res {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") && chunk[..n].ends_with(b"}") {
                        break;
                    }
                }
                Err(e) => panic!("http read error: {e}"),
            }
        }
        String::from_utf8_lossy(&buf).to_string()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn loopback_http_enforces_ab01_to_ab08_and_ws_hello_ack_and_agent_reply() {
        let dir: PathBuf = std::env::temp_dir().join(format!("luixiang-bridge-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "secret-bridge-token");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = build_bridge_router(deps.clone());
        let server_task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        // AB-02: Origin header rejected 403
        let r_origin = send_raw_http(
            addr,
            &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: https://evil.test\r\nAuthorization: Bearer secret-bridge-token\r\nConnection: close\r\n\r\n", addr.port()),
        ).await;
        assert!(r_origin.contains("403") && r_origin.contains("BrowserOriginBlocked"));

        // AB-03: Query token rejected 403
        let r_query = send_raw_http(
            addr,
            &format!("GET /api/health?token=secret-bridge-token HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer secret-bridge-token\r\nConnection: close\r\n\r\n", addr.port()),
        ).await;
        assert!(r_query.contains("403") && r_query.contains("QueryTokenForbidden"));

        // AB-06: Invalid Bearer rejected 401
        let r_auth = send_raw_http(
            addr,
            &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer wrong\r\nConnection: close\r\n\r\n", addr.port()),
        ).await;
        assert!(r_auth.contains("401") && r_auth.contains("Unauthorized"));

        // Valid /api/health returns 200 + protocolVersion 1.2
        let r_ok = send_raw_http(
            addr,
            &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer secret-bridge-token\r\nConnection: close\r\n\r\n", addr.port()),
        ).await;
        assert!(r_ok.contains("200") && r_ok.contains("\"protocolVersion\":\"1.2\""));

        // Valid /api/metrics returns 200
        let r_metrics = send_raw_http(
            addr,
            &format!("GET /api/metrics HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer secret-bridge-token\r\nConnection: close\r\n\r\n", addr.port()),
        ).await;
        assert!(r_metrics.contains("200") && r_metrics.contains("\"cpuPercent\""));

        // Real WS client handshake + hello -> hello_ack + agent_reply
        let url = format!("ws://127.0.0.1:{}/ws", addr.port());
        let ws_req = tokio_tungstenite::tungstenite::http::Request::builder()
            .uri(url)
            .header("Host", format!("127.0.0.1:{}", addr.port()))
            .header("Authorization", "Bearer secret-bridge-token")
            .header("Connection", "Upgrade")
            .header("Upgrade", "websocket")
            .header("Sec-WebSocket-Version", "13")
            .header("Sec-WebSocket-Key", tokio_tungstenite::tungstenite::handshake::client::generate_key())
            .body(())
            .expect("req");
        let (mut ws_stream, _) = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            tokio_tungstenite::connect_async(ws_req),
        )
        .await
        .expect("ws connect timeout")
        .expect("ws connect");

        // Send v1.2 hello
        ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"hello","requestId":"req-hello-01","client":"Pixel-9","protocolVersion":"1.2","mode":"USB_ADB","capabilities":["system_stats","agents_mirror","notch_controls","notes_sync"]}"#.to_string(),
            ))
            .await
            .expect("send hello");

        async fn next_txt<S>(ws: &mut S) -> String
        where
            S: futures_util::Stream<
                    Item = Result<
                        tokio_tungstenite::tungstenite::Message,
                        tokio_tungstenite::tungstenite::Error,
                    >,
                > + Unpin,
        {
            tokio::time::timeout(std::time::Duration::from_secs(3), ws.next())
                .await
                .expect("ws recv timeout")
                .expect("ws msg")
                .expect("ws ok")
                .into_text()
                .expect("txt")
        }

        let hello_ack_msg = next_txt(&mut ws_stream).await;
        assert!(hello_ack_msg.contains("\"type\":\"hello_ack\"") && hello_ack_msg.contains("\"protocolVersion\":\"1.2\""));
        let _hello_req_ack = next_txt(&mut ws_stream).await;
        let _notes_sync = next_txt(&mut ws_stream).await;

        // Queue a pending approval in ApprovalCoordinator and resolve it from Android via WS
        let _rx = deps.approval.open_gate(
            PendingApproval::new_permission(
                "claude-99",
                "Claude Code",
                "Run cargo test",
                true,
                false,
                true,
            ),
            "Claude Code",
            "shell_exec",
            false,
        );
        ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"agent_reply","requestId":"req-reply-01","promptId":"claude-99","decision":"allow","choiceLabel":null}"#.to_string(),
            ))
            .await
            .expect("send reply");

        let resolved_ws = next_txt(&mut ws_stream).await;
        let ack_ws = next_txt(&mut ws_stream).await;
        assert!(resolved_ws.contains("agent_prompt_resolved") && resolved_ws.contains("allowed"));
        assert!(ack_ws.contains("\"commandType\":\"agent_reply\"") && ack_ws.contains("\"ok\":true"));

        // Verify AB-10 critical gate queues approval instead of direct execution
        ws_stream
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"system_power","requestId":"req-pwr-01","action":"shutdown"}"#.to_string(),
            ))
            .await
            .expect("send power");
        let pwr_ack = next_txt(&mut ws_stream).await;
        assert!(pwr_ack.contains("120s gate"));

        // Clear power gate and test live outbound_tx mirror (agent_prompt -> on_workstation_locked -> agent_prompt_resolved)
        let locked_pwr = deps.approval.on_workstation_locked().expect("lock power gate");
        emit_prompt_resolved(&*deps.events, Some(&deps.outbound_tx), &locked_pwr);
        let locked_pwr_ws = next_txt(&mut ws_stream).await;
        assert!(locked_pwr_ws.contains("agent_prompt_resolved") && locked_pwr_ws.contains("locked_out"));

        let mcp_prompt = PendingApproval::new_permission(
            "mcp-mirror-77",
            "Codex",
            "Screen OCR",
            true,
            false,
            true,
        );
        let _rx_mirror = deps.approval.open_gate(mcp_prompt.clone(), "Codex", "screen_capture_ocr", true);
        crate::command_bus::emit_prompt_opened(&*deps.events, Some(&deps.outbound_tx), &mcp_prompt);
        let pushed_prompt_ws = next_txt(&mut ws_stream).await;
        assert!(pushed_prompt_ws.contains("\"type\":\"agent_prompt\"") && pushed_prompt_ws.contains("mcp-mirror-77"));

        let locked_mcp = deps.approval.on_workstation_locked().expect("lock mcp gate");
        emit_prompt_resolved(&*deps.events, Some(&deps.outbound_tx), &locked_mcp);
        let pushed_resolved_ws = next_txt(&mut ws_stream).await;
        assert!(pushed_resolved_ws.contains("mcp-mirror-77") && pushed_resolved_ws.contains("locked_out"));

        let emitted = events.0.lock().expect("events").clone();
        assert!(emitted.iter().any(|(name, _)| name == "bridge:device_paired"));
        assert!(emitted.iter().any(|(name, _)| name == "agent:prompt_resolved"));
        assert!(emitted.iter().any(|(name, _)| name == "agent:prompt_opened"));

        server_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[derive(Debug)]
    struct PinnedFingerprintVerifier {
        expected_sha256: String,
        supported: rustls::crypto::WebPkiSupportedAlgorithms,
    }

    impl rustls::client::danger::ServerCertVerifier for PinnedFingerprintVerifier {
        fn verify_server_cert(
            &self,
            end_entity: &rustls_pki_types::CertificateDer<'_>,
            _intermediates: &[rustls_pki_types::CertificateDer<'_>],
            _server_name: &rustls_pki_types::ServerName<'_>,
            _ocsp_response: &[u8],
            _now: rustls_pki_types::UnixTime,
        ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
            let actual = crate::bridge_tls::format_sha256_fingerprint(end_entity.as_ref());
            if actual == self.expected_sha256 {
                Ok(rustls::client::danger::ServerCertVerified::assertion())
            } else {
                Err(rustls::Error::General(format!(
                    "Certificate pin mismatch: expected {}, got {actual}",
                    self.expected_sha256
                )))
            }
        }

        fn verify_tls12_signature(
            &self,
            message: &[u8],
            cert: &rustls_pki_types::CertificateDer<'_>,
            dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls12_signature(message, cert, dss, &self.supported)
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            cert: &rustls_pki_types::CertificateDer<'_>,
            dss: &rustls::DigitallySignedStruct,
        ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls13_signature(message, cert, dss, &self.supported)
        }

        fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
            self.supported.supported_schemes()
        }
    }

    fn build_pinned_tls13_connector(expected_sha256: &str) -> tokio_rustls::TlsConnector {
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = Arc::new(PinnedFingerprintVerifier {
            expected_sha256: expected_sha256.to_string(),
            supported: provider.signature_verification_algorithms,
        });
        let cfg = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .expect("tls 1.3 client")
            .dangerous()
            .with_custom_certificate_verifier(verifier)
            .with_no_client_auth();
        tokio_rustls::TlsConnector::from(Arc::new(cfg))
    }

    async fn send_pinned_https_request(
        addr: std::net::SocketAddr,
        host_header: &str,
        expected_sha256: &str,
        req: &str,
    ) -> Result<String, String> {
        let connector = build_pinned_tls13_connector(expected_sha256);
        let tcp = tokio::net::TcpStream::connect(addr)
            .await
            .map_err(|e| format!("tcp connect: {e}"))?;
        let server_name = rustls_pki_types::ServerName::try_from("127.0.0.1")
            .map_err(|e| format!("server name: {e}"))?
            .to_owned();
        let mut tls = connector
            .connect(server_name, tcp)
            .await
            .map_err(|e| format!("tls handshake: {e}"))?;
        tls.write_all(req.as_bytes())
            .await
            .map_err(|e| format!("tls write: {e}"))?;
        tls.flush().await.map_err(|e| format!("tls flush: {e}"))?;

        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            let res = tokio::time::timeout(Duration::from_secs(3), tls.read(&mut chunk))
                .await
                .map_err(|_| "https read timeout".to_string())?;
            match res {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") && chunk[..n].ends_with(b"}") {
                        break;
                    }
                }
                Err(e) => {
                    if buf.is_empty() {
                        return Err(format!("tls read: {e}"));
                    }
                    break;
                }
            }
        }
        let _ = host_header;
        Ok(String::from_utf8_lossy(&buf).to_string())
    }

    #[test]
    fn wifi_lan_wss_enforces_ab05_ab07_ab08_and_sec05_live() {
        let dir: PathBuf = std::env::temp_dir().join(format!("luixiang-wss-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "wss-secret-token");
        let mgr = BridgeServerManager::new(deps.clone()).expect("manager");

        let mut cfg = PersistedAndroidBridgeConfig::default();
        cfg.enabled = true;
        cfg.transport = AndroidTransportMode::WifiLanWss;
        cfg.port = 0;
        mgr.reconcile(&cfg, "notch").expect("reconcile wifi_wss");
        assert!(mgr.is_listening());

        let port = mgr.bound_port().expect("bound port");
        let fp = mgr.tls_fingerprint().expect("tls fingerprint");
        let qr0 = mgr.current_qr_session().expect("active qr session");
        assert_eq!(qr0.fingerprint_sha256, fp);
        assert!(!qr0.expired);
        assert!(!serde_json::to_string(&qr0).unwrap().contains("wss-secret-token"));

        let addr: std::net::SocketAddr = format!("127.0.0.1:{port}").parse().unwrap();

        let client_rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("client runtime");

        client_rt.block_on(async {
            // AB-05a: Plaintext HTTP sent to live WifiLanWss TLS listener fails TLS handshake
            let mut plain = tokio::net::TcpStream::connect(addr).await.expect("tcp connect");
            plain
                .write_all(b"GET /api/health HTTP/1.1\r\nHost: 192.168.1.42\r\n\r\n")
                .await
                .expect("write plain");
            let mut plain_buf = [0u8; 256];
            let plain_read = tokio::time::timeout(Duration::from_secs(2), plain.read(&mut plain_buf))
                .await
                .expect("plain read timeout");
            let is_plaintext_http = match plain_read {
                Ok(n) if n > 0 => String::from_utf8_lossy(&plain_buf[..n]).starts_with("HTTP/"),
                _ => false,
            };
            assert!(!is_plaintext_http, "WifiLanWss must never respond with plaintext HTTP");

            // AB-05b: authorize_http_request rejects is_tls=false on WifiLanWss with 403 LanRequiresTls
            let plain_router = build_bridge_router(deps.clone());
            let plain_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let plain_addr = plain_listener.local_addr().unwrap();
            let plain_srv = tokio::spawn(async move {
                let _ = axum::serve(plain_listener, plain_router).await;
            });
            let ab05_resp = send_raw_http(
                plain_addr,
                &format!(
                    "GET /api/health HTTP/1.1\r\nHost: 192.168.1.42:{}\r\nAuthorization: Bearer wss-secret-token\r\nConnection: close\r\n\r\n",
                    plain_addr.port()
                ),
            )
            .await;
            assert!(ab05_resp.contains("403") && ab05_resp.contains("LanRequiresTls"));
            plain_srv.abort();

            // AB-07: Wrong expected SHA-256 fingerprint aborts TLS handshake BEFORE sending Bearer header
            let wrong_fp = "00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF";
            let wrong_res = send_pinned_https_request(
                addr,
                &format!("127.0.0.1:{port}"),
                wrong_fp,
                &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer wss-secret-token\r\nConnection: close\r\n\r\n"),
            )
            .await;
            assert!(wrong_res.is_err(), "Wrong SHA-256 pin must abort TLS handshake");

            // TLS 1.2 client must be rejected (TLS 1.3 ONLY)
            #[allow(deprecated)]
            let provider = Arc::new(rustls::crypto::ring::default_provider());
            let verifier = Arc::new(PinnedFingerprintVerifier {
                expected_sha256: fp.clone(),
                supported: provider.signature_verification_algorithms,
            });
            let tls12_cfg = rustls::ClientConfig::builder_with_provider(provider)
                .with_protocol_versions(&[&rustls::version::TLS12])
                .expect("tls 1.2 client")
                .dangerous()
                .with_custom_certificate_verifier(verifier)
                .with_no_client_auth();
            let tls12_conn = tokio_rustls::TlsConnector::from(Arc::new(tls12_cfg));
            let tcp12 = tokio::net::TcpStream::connect(addr).await.unwrap();
            let sn12 = rustls_pki_types::ServerName::try_from("127.0.0.1").unwrap().to_owned();
            assert!(tls12_conn.connect(sn12, tcp12).await.is_err(), "TLS 1.2 must be rejected");

            // AB-08 over wss://: Matching SHA-256 pin completes GET /api/health
            let ok_health = send_pinned_https_request(
                addr,
                &format!("127.0.0.1:{port}"),
                &fp,
                &format!("GET /api/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer wss-secret-token\r\nConnection: close\r\n\r\n"),
            )
            .await
            .expect("pinned https health");
            assert!(ok_health.contains("200") && ok_health.contains("\"bindMode\":\"wifi_wss\""));

            // POST /api/pair route has been removed (pairing happens via WS hello pairingSessionId)
            let pair_body = serde_json::json!({
                "requestId": "pair-req-1",
                "sessionId": qr0.session_id,
            })
            .to_string();
            let pair_removed = send_pinned_https_request(
                addr,
                &format!("127.0.0.1:{port}"),
                &fp,
                &format!(
                    "POST /api/pair HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer wss-secret-token\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    pair_body.len(),
                    pair_body
                ),
            )
            .await
            .expect("pair 404 response");
            assert!(
                pair_removed.contains("404"),
                "Removed POST /api/pair must return 404, got: {pair_removed}"
            );

            // SEC-05: Expire QR session -> WebSocket Hello with expired pairingSessionId rejects with QrSessionExpired
            mgr.expire_qr_for_test();
            assert!(mgr.current_qr_session().expect("qr").expired);

            let connector_exp = build_pinned_tls13_connector(&fp);
            let tcp_ws_exp = tokio::net::TcpStream::connect(addr).await.expect("ws exp tcp");
            let server_name_exp = rustls_pki_types::ServerName::try_from("127.0.0.1").unwrap().to_owned();
            let tls_ws_exp = connector_exp.connect(server_name_exp, tcp_ws_exp).await.expect("ws exp tls");
            let ws_exp_req = tokio_tungstenite::tungstenite::http::Request::builder()
                .uri(format!("wss://127.0.0.1:{port}/ws"))
                .header("Host", format!("127.0.0.1:{port}"))
                .header("Authorization", "Bearer wss-secret-token")
                .header("Connection", "Upgrade")
                .header("Upgrade", "websocket")
                .header("Sec-WebSocket-Version", "13")
                .header(
                    "Sec-WebSocket-Key",
                    tokio_tungstenite::tungstenite::handshake::client::generate_key(),
                )
                .body(())
                .expect("ws exp req");
            let (mut ws_exp_stream, _) = tokio_tungstenite::client_async(ws_exp_req, tls_ws_exp)
                .await
                .expect("wss exp client_async");
            let expired_hello_json = serde_json::json!({
                "type": "hello",
                "requestId": "wss-hello-exp",
                "client": "Pixel-9-LAN",
                "protocolVersion": "1.2",
                "mode": "WIFI_WSS",
                "pairingSessionId": qr0.session_id,
                "capabilities": ["system_stats"],
            })
            .to_string();
            ws_exp_stream
                .send(tokio_tungstenite::tungstenite::Message::Text(expired_hello_json))
                .await
                .expect("send expired hello");
            let exp_ack = tokio::time::timeout(Duration::from_secs(3), ws_exp_stream.next())
                .await
                .expect("exp hello ack timeout")
                .expect("msg")
                .expect("ok")
                .into_text()
                .expect("txt");
            assert!(
                exp_ack.contains("\"ok\":false") && exp_ack.contains("QrSessionExpired"),
                "Expired pairingSessionId in Hello must reject with QrSessionExpired: {exp_ack}"
            );
            let _ = ws_exp_stream.close(None).await;

            // Real wss:// WebSocket client via tokio_rustls::TlsConnector + tokio_tungstenite::client_async
            let connector = build_pinned_tls13_connector(&fp);
            let tcp_ws = tokio::net::TcpStream::connect(addr).await.expect("ws tcp");
            let server_name = rustls_pki_types::ServerName::try_from("127.0.0.1").unwrap().to_owned();
            let tls_ws = connector.connect(server_name, tcp_ws).await.expect("ws tls");
            let ws_req = tokio_tungstenite::tungstenite::http::Request::builder()
                .uri(format!("wss://127.0.0.1:{port}/ws"))
                .header("Host", format!("127.0.0.1:{port}"))
                .header("Authorization", "Bearer wss-secret-token")
                .header("Connection", "Upgrade")
                .header("Upgrade", "websocket")
                .header("Sec-WebSocket-Version", "13")
                .header(
                    "Sec-WebSocket-Key",
                    tokio_tungstenite::tungstenite::handshake::client::generate_key(),
                )
                .body(())
                .expect("ws req");
            let (mut ws_stream, _) = tokio_tungstenite::client_async(ws_req, tls_ws)
                .await
                .expect("wss client_async");

            // Rotate fresh QR for WS Hello pairingSessionId check -> new session succeeds
            let qr2 = mgr.rotate_qr().expect("rotate qr2 for wss hello");
            assert_ne!(qr2.session_id, qr0.session_id);
            let hello_json = serde_json::json!({
                "type": "hello",
                "requestId": "wss-hello-1",
                "client": "Pixel-9-LAN",
                "protocolVersion": "1.2",
                "mode": "WIFI_WSS",
                "pairingSessionId": qr2.session_id,
                "capabilities": ["system_stats", "agents_mirror", "notes_sync"],
            })
            .to_string();
            ws_stream
                .send(tokio_tungstenite::tungstenite::Message::Text(hello_json))
                .await
                .expect("send hello over wss");

            let ack1 = tokio::time::timeout(Duration::from_secs(3), ws_stream.next())
                .await
                .expect("hello_ack timeout")
                .expect("msg")
                .expect("ok")
                .into_text()
                .expect("txt");
            assert!(ack1.contains("\"type\":\"hello_ack\"") && ack1.contains("\"protocolVersion\":\"1.2\""));
            let _hello_req_ack = tokio::time::timeout(Duration::from_secs(3), ws_stream.next())
                .await
                .expect("hello req ack timeout")
                .expect("msg")
                .expect("ok");
            let _notes_sync = tokio::time::timeout(Duration::from_secs(3), ws_stream.next())
                .await
                .expect("notes_sync timeout")
                .expect("msg")
                .expect("ok");

            // agent_reply over wss://
            let _rx = deps.approval.open_gate(
                PendingApproval::new_permission(
                    "wss-gate-1",
                    "Claude Code",
                    "Run release check",
                    true,
                    false,
                    true,
                ),
                "Claude Code",
                "shell_exec",
                false,
            );
            ws_stream
                .send(tokio_tungstenite::tungstenite::Message::Text(
                    r#"{"type":"agent_reply","requestId":"wss-reply-1","promptId":"wss-gate-1","decision":"allow","choiceLabel":null}"#.to_string(),
                ))
                .await
                .expect("send agent_reply over wss");

            let resolved_ws = tokio::time::timeout(Duration::from_secs(3), ws_stream.next())
                .await
                .expect("resolved timeout")
                .expect("msg")
                .expect("ok")
                .into_text()
                .expect("txt");
            let reply_ack = tokio::time::timeout(Duration::from_secs(3), ws_stream.next())
                .await
                .expect("reply ack timeout")
                .expect("msg")
                .expect("ok")
                .into_text()
                .expect("txt");
            assert!(resolved_ws.contains("agent_prompt_resolved") && resolved_ws.contains("allowed"));
            assert!(reply_ack.contains("\"commandType\":\"agent_reply\"") && reply_ack.contains("\"ok\":true"));
        });

        let emitted = events.0.lock().expect("events").clone();
        assert!(emitted.iter().any(|(name, _)| name == "bridge:device_paired"));
        assert!(emitted.iter().any(|(name, _)| name == "agent:prompt_resolved"));

        mgr.shutdown();
        assert!(!mgr.is_listening());
        let _ = std::fs::remove_dir_all(&dir);
    }

    async fn connect_loopback_ws(
        addr: std::net::SocketAddr,
        token: &str,
    ) -> tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    > {
        let url = format!("ws://127.0.0.1:{}/ws", addr.port());
        let ws_req = tokio_tungstenite::tungstenite::http::Request::builder()
            .uri(url)
            .header("Host", format!("127.0.0.1:{}", addr.port()))
            .header("Authorization", format!("Bearer {token}"))
            .header("Connection", "Upgrade")
            .header("Upgrade", "websocket")
            .header("Sec-WebSocket-Version", "13")
            .header(
                "Sec-WebSocket-Key",
                tokio_tungstenite::tungstenite::handshake::client::generate_key(),
            )
            .body(())
            .expect("ws req");
        let (ws_stream, _) = tokio::time::timeout(
            Duration::from_secs(5),
            tokio_tungstenite::connect_async(ws_req),
        )
        .await
        .expect("ws connect timeout")
        .expect("ws connect");
        ws_stream
    }

    async fn recv_ws_text<S>(ws: &mut S) -> String
    where
        S: futures_util::Stream<
                Item = Result<
                    tokio_tungstenite::tungstenite::Message,
                    tokio_tungstenite::tungstenite::Error,
                >,
            > + Unpin,
    {
        tokio::time::timeout(Duration::from_secs(3), ws.next())
            .await
            .expect("ws recv timeout")
            .expect("ws stream end")
            .expect("ws frame err")
            .into_text()
            .expect("ws text frame")
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ws_v1_2_commands_ack_emit_events_and_delete_notes() {
        let dir: PathBuf =
            std::env::temp_dir().join(format!("luixiang-hito1-cmds-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "hito1-token");

        {
            let db = deps.db.lock().expect("db");
            db.upsert_note(&StoredNote {
                note_id: "n-keep".to_string(),
                title: "Keep".to_string(),
                body: "Still here".to_string(),
                pinned: false,
                updated_at_ms: 100,
            })
            .expect("seed keep");
            db.upsert_note(&StoredNote {
                note_id: "n-drop".to_string(),
                title: "Drop".to_string(),
                body: "Delete me".to_string(),
                pinned: true,
                updated_at_ms: 200,
            })
            .expect("seed drop");
        }

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = build_bridge_router(deps.clone());
        let server_task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        let mut ws = connect_loopback_ws(addr, "hito1-token").await;
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"hello","requestId":"h1","client":"Pixel-9","protocolVersion":"1.2","capabilities":["system_stats","media_lyrics","audio_mixer","notes_sync","stay_awake_pomodoro","notch_controls","agents_mirror"]}"#.to_string(),
        ))
        .await
        .expect("send hello");

        let _hello_ack = recv_ws_text(&mut ws).await;
        let _hello_req_ack = recv_ws_text(&mut ws).await;
        let initial_sync = recv_ws_text(&mut ws).await;
        assert!(initial_sync.contains("n-keep") && initial_sync.contains("n-drop"));
        // Drain initial media, stay_awake, and pomodoro snapshots emitted by v1.2 hello
        let _init_media = recv_ws_text(&mut ws).await;
        let _init_stay_awake = recv_ws_text(&mut ws).await;
        let _init_pomodoro = recv_ws_text(&mut ws).await;

        // Bidirectional note deletion
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"note_upsert","requestId":"req-del-1","noteId":"n-drop","deleted":true}"#
                .to_string(),
        ))
        .await
        .expect("send delete");
        let mut updated_sync = String::new();
        let mut del_ack = String::new();
        for _ in 0..6 {
            let msg = recv_ws_text(&mut ws).await;
            if msg.contains("\"type\":\"notes_sync\"") {
                updated_sync = msg;
            } else if msg.contains("\"requestId\":\"req-del-1\"") {
                del_ack = msg;
                if !updated_sync.is_empty() {
                    break;
                }
            }
        }
        assert!(updated_sync.contains("\"type\":\"notes_sync\""));
        assert!(updated_sync.contains("n-keep") && !updated_sync.contains("n-drop"));
        assert!(del_ack.contains("\"commandType\":\"note_upsert\"") && del_ack.contains("\"ok\":true"));

        let remaining = deps.db.lock().expect("db").list_notes().expect("list");
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].note_id, "n-keep");

        // Audio output_device
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"audio","requestId":"req-aud-1","target":"output_device","outputDevice":"Headphones (USB)"}"#.to_string(),
        ))
        .await
        .expect("send audio output_device");
        let mut aud_ack = String::new();
        for _ in 0..6 {
            let msg = recv_ws_text(&mut ws).await;
            if msg.contains("\"requestId\":\"req-aud-1\"") {
                aud_ack = msg;
                break;
            }
        }
        assert!(aud_ack.contains("\"commandType\":\"audio\"") && aud_ack.contains("\"ok\":true"));

        // Action, Obs, Rule, PowerProfile (valid + invalid)
        for (payload, cmd, expected_ok) in [
            (
                r#"{"type":"action","requestId":"req-act-1","id":"m1","label":"Terminal","actionType":"APP_LAUNCH","payload":"wt.exe"}"#,
                "action",
                true,
            ),
            (
                r#"{"type":"obs","requestId":"req-obs-1","onAir":true}"#,
                "obs",
                true,
            ),
            (
                r#"{"type":"rule","requestId":"req-rul-1","ruleId":"focus-dnd","active":true}"#,
                "rule",
                true,
            ),
            (
                r#"{"type":"power_profile","requestId":"req-pwr-ok","profile":"Gaming"}"#,
                "power_profile",
                true,
            ),
            (
                r#"{"type":"power_profile","requestId":"req-pwr-bad","profile":"overclock"}"#,
                "power_profile",
                false,
            ),
        ] {
            ws.send(tokio_tungstenite::tungstenite::Message::Text(
                payload.to_string(),
            ))
            .await
            .expect("send cmd");
            let ack_txt = recv_ws_text(&mut ws).await;
            let ack_val: serde_json::Value = serde_json::from_str(&ack_txt).expect("ack json");
            assert_eq!(ack_val["commandType"], cmd);
            assert_eq!(ack_val["ok"], expected_ok, "ack was: {ack_txt}");
        }

        let emitted = events.0.lock().expect("events").clone();
        assert!(emitted.iter().any(|(e, p)| e == "bridge:note_deleted" && p["noteId"] == "n-drop"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:audio_output_selected" && p["outputDevice"] == "Headphones (USB)"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:macro_action" && p["id"] == "m1"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:obs_toggled" && p["onAir"] == true));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:rule_toggled" && p["ruleId"] == "focus-dnd"));
        assert!(emitted.iter().any(|(e, p)| e == "bridge:power_profile_set" && p["profile"] == "gaming"));

        // Zero-payload audit guarantee
        let audit_rows = deps
            .db
            .lock()
            .expect("db")
            .list_audit("android", "all", 50)
            .expect("audit");
        let audit_json = serde_json::to_string(&audit_rows).expect("audit json");
        assert!(!audit_json.contains("wt.exe"));
        assert!(audit_rows.iter().any(|r| r.action == "note_delete" && r.outcome == "ok"));
        assert!(audit_rows.iter().any(|r| r.action == "power_profile:invalid" && r.outcome == "blocked"));

        server_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ws_subscribe_metrics_pushes_system_with_dev_ports_and_respects_disabled_caps() {
        let dir: PathBuf =
            std::env::temp_dir().join(format!("luixiang-hito1-metrics-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _events) = make_test_deps(&dir, "metrics-token");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = build_bridge_router(deps.clone());
        let server_task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        // Client completes `hello` handshake before sending `subscribe_metrics`
        let mut ws = connect_loopback_ws(addr, "metrics-token").await;
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"hello","requestId":"h-metrics-1","client":"HostMonitor","protocolVersion":"1.2","mode":"USB","capabilities":["system_stats"]}"#.to_string(),
        ))
        .await
        .expect("send hello");
        let _hello_ack = recv_ws_text(&mut ws).await;
        let _hello_req_ack = recv_ws_text(&mut ws).await;

        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"subscribe_metrics","intervalMs":750}"#.to_string(),
        ))
        .await
        .expect("send subscribe_metrics");

        let sys_txt = recv_ws_text(&mut ws).await;
        let sys_val: serde_json::Value = serde_json::from_str(&sys_txt).expect("sys json");
        assert_eq!(sys_val["type"], "system");
        assert!(sys_val["cpuPercent"].is_number());
        assert!(sys_val["ramUsedGb"].is_number());
        assert!(sys_val["ramTotalGb"].is_number());
        assert!(sys_val["ramPercent"].is_number());
        assert!(sys_val["stayAwake"].is_boolean());
        assert!(sys_val["activeClients"].as_u64().unwrap_or(0) >= 1);
        let ports = sys_val["devPorts"].as_array().expect("devPorts array");
        assert!(
            ports.is_empty(),
            "expected empty devPorts array for Android backward compatibility: {sys_txt}"
        );

        // Verify /api/metrics shares the exact same snapshot shape with devPorts
        let http_metrics = send_raw_http(
            addr,
            &format!(
                "GET /api/metrics HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer metrics-token\r\nConnection: close\r\n\r\n",
                addr.port()
            ),
        )
        .await;
        assert!(http_metrics.contains("200") && http_metrics.contains("\"devPorts\""));

        drop(ws);

        // When system_stats capability is disabled, subscribe_metrics emits neither `system` nor `parse_error`
        {
            let mut cfg = deps.config.write().await;
            cfg.capabilities.insert("system_stats".to_string(), false);
        }
        let mut ws_disabled = connect_loopback_ws(addr, "metrics-token").await;
        ws_disabled
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"hello","requestId":"h-metrics-2","client":"HostMonitor","protocolVersion":"1.2","mode":"USB","capabilities":["system_stats","notch_controls"]}"#.to_string(),
            ))
            .await
            .expect("send hello disabled");
        let _hello_ack_d = recv_ws_text(&mut ws_disabled).await;
        let _hello_req_ack_d = recv_ws_text(&mut ws_disabled).await;
        ws_disabled
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"subscribe_metrics","intervalMs":500}"#.to_string(),
            ))
            .await
            .expect("send subscribe_metrics disabled");
        ws_disabled
            .send(tokio_tungstenite::tungstenite::Message::Text(
                r#"{"type":"obs","requestId":"after-sub","onAir":false}"#.to_string(),
            ))
            .await
            .expect("send obs");
        let next_txt = recv_ws_text(&mut ws_disabled).await;
        let next_val: serde_json::Value = serde_json::from_str(&next_txt).expect("next json");
        assert_eq!(next_val["type"], "ack");
        assert_eq!(next_val["commandType"], "obs");
        assert_eq!(next_val["requestId"], "after-sub");

        server_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn maps_audio_mixer_payload_with_mic_and_app_channels() {
        use crate::hardware_audio::WasapiSessionDto;
        let sessions = vec![
            WasapiSessionDto {
                id: "master".to_string(),
                pid: 0,
                name: "Master Output".to_string(),
                channel: "output".to_string(),
                volume: 80,
                muted: false,
                accent: "#38BDF8".to_string(),
                glyph: "podcast".to_string(),
            },
            WasapiSessionDto {
                id: "mic".to_string(),
                pid: 0,
                name: "Microphone".to_string(),
                channel: "input".to_string(),
                volume: 65,
                muted: true,
                accent: "#34D399".to_string(),
                glyph: "mic".to_string(),
            },
            WasapiSessionDto {
                id: "pid-4242".to_string(),
                pid: 4242,
                name: "Spotify".to_string(),
                channel: "output".to_string(),
                volume: 72,
                muted: false,
                accent: "#1DB954".to_string(),
                glyph: "music".to_string(),
            },
        ];

        let json_str = build_audio_mixer_ws_json(&sessions).expect("audio json");
        let val: serde_json::Value = serde_json::from_str(&json_str).expect("parse audio json");
        assert_eq!(val["type"], "audio");
        assert_eq!(val["micVolume"], 65);
        assert_eq!(val["isMicMuted"], true);
        let channels = val["channels"].as_array().expect("channels");
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0]["id"], "pid-4242");
        assert_eq!(channels[0]["appName"], "Spotify");
        assert_eq!(channels[0]["iconKey"], "music");
        assert_eq!(channels[0]["volume"], 72);
        assert_eq!(channels[0]["isMuted"], false);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ws_sync_handles_media_volume_notes_stay_awake_pomodoro_and_rest_shelf_push() {
        let dir = std::env::temp_dir().join(format!("luixiang-sync-e2e-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _events) = make_test_deps(&dir, "sync-token");

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = build_bridge_router(deps.clone());
        let server_task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        let mut ws = connect_loopback_ws(addr, "sync-token").await;
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            serde_json::json!({
                "type": "hello",
                "requestId": "h1",
                "client": "DeskDeck-Android",
                "protocolVersion": "1.2",
                "capabilities": ["system_stats", "media_lyrics", "audio_mixer", "notes_sync", "stay_awake_pomodoro", "notch_controls"]
            })
            .to_string(),
        ))
        .await
        .expect("send hello");

        // Drain initial hello_ack / ack / notes_sync / media / stay_awake / pomodoro frames until ack for h1
        let mut saw_hello_ack = false;
        let mut saw_pomodoro = false;
        for _ in 0..8 {
            let txt = recv_ws_text(&mut ws).await;
            let v: serde_json::Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "hello_ack" {
                saw_hello_ack = true;
            }
            if v["type"] == "pomodoro" {
                saw_pomodoro = true;
                break;
            }
        }
        assert!(saw_hello_ack);
        assert!(saw_pomodoro);

        // Send media volume command (must succeed via WASAPI master fallback, not fail GSMTC)
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"media","requestId":"m1","command":"volume","value":42}"#.to_string(),
        ))
        .await
        .expect("send media volume");
        let mut got_media_ack = false;
        for _ in 0..6 {
            let txt = recv_ws_text(&mut ws).await;
            let v: serde_json::Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "ack" && v["requestId"] == "m1" {
                assert_eq!(v["ok"], true);
                got_media_ack = true;
                break;
            }
        }
        assert!(got_media_ack);

        // Upsert note -> must broadcast notes_sync back AND ack ok
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"note_upsert","requestId":"n1","noteId":"note-1","title":"Test","body":"Body","pinned":true,"deleted":false}"#.to_string(),
        ))
        .await
        .expect("send note_upsert");
        let mut got_notes_sync = false;
        let mut got_note_ack = false;
        for _ in 0..8 {
            let txt = recv_ws_text(&mut ws).await;
            let v: serde_json::Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "notes_sync" && v["notes"].as_array().is_some_and(|a| a.len() == 1) {
                got_notes_sync = true;
            }
            if v["type"] == "ack" && v["requestId"] == "n1" {
                assert_eq!(v["ok"], true);
                got_note_ack = true;
            }
            if got_notes_sync && got_note_ack {
                break;
            }
        }
        assert!(got_notes_sync && got_note_ack);

        // Stay Awake set -> returns stay_awake frame with durationMinutes + remainingSeconds
        ws.send(tokio_tungstenite::tungstenite::Message::Text(
            r#"{"type":"stay_awake_set","requestId":"sa1","enabled":true,"durationMinutes":45}"#.to_string(),
        ))
        .await
        .expect("send stay_awake");
        let mut got_sa_state = false;
        for _ in 0..8 {
            let txt = recv_ws_text(&mut ws).await;
            let v: serde_json::Value = serde_json::from_str(&txt).unwrap();
            if v["type"] == "stay_awake" && v["enabled"] == true && v["durationMinutes"] == 45 {
                got_sa_state = true;
                break;
            }
        }
        assert!(got_sa_state);

        // REST POST /api/shelf/push persists to SQLite shelf_items
        let body = r#"{"requestId":"sh1","kind":"link","title":"Docs","content":"https://example.com"}"#;
        let resp = send_raw_http(
            addr,
            &format!(
                "POST /api/shelf/push HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer sync-token\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                addr.port(),
                body.len(),
                body
            ),
        )
        .await;
        assert!(resp.contains("200") && resp.contains("\"ok\":true"), "resp: {resp}");
        let stored_shelf = deps.db.lock().unwrap().list_shelf_items().unwrap();
        assert_eq!(stored_shelf.len(), 1);
        assert_eq!(stored_shelf[0].ref_value, "https://example.com");

        server_task.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn system_brightness_and_brightness_ack_safely_when_not_live() {
        let dir = std::env::temp_dir().join(format!("luixiang-bright-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "bright-token");
        assert!(!deps.media_service.is_live());

        let mut session = WsClientSessionState::new();
        session.hello_negotiated = true;
        let res1 = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::SystemBrightness {
                request_id: "b1".to_string(),
                brightness_percent: 55,
            },
        )
        .await;
        assert_eq!(res1.outbound_json.len(), 1);
        let ack1: serde_json::Value = serde_json::from_str(&res1.outbound_json[0]).unwrap();
        assert_eq!(ack1["ok"], true);
        assert_eq!(ack1["commandType"], "system_brightness");

        let res2 = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::Brightness {
                request_id: "b2".to_string(),
                brightness_percent: 80,
            },
        )
        .await;
        assert_eq!(res2.outbound_json.len(), 1);
        let ack2: serde_json::Value = serde_json::from_str(&res2.outbound_json[0]).unwrap();
        assert_eq!(ack2["ok"], true);
        assert_eq!(ack2["commandType"], "system_brightness");

        let emitted = events.0.lock().unwrap();
        assert!(!emitted.iter().any(|(e, _)| e == "brightness:updated"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn ws_rejects_non_hello_commands_before_handshake() {
        let dir = std::env::temp_dir().join(format!("luixiang-nohello-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "nohello-token");
        let mut session = WsClientSessionState::new();
        assert!(!session.hello_negotiated);

        let frames = vec![
            BridgeInboundMessage::SystemBrightness {
                request_id: "r1".to_string(),
                brightness_percent: 40,
            },
            BridgeInboundMessage::Action {
                request_id: "r2".to_string(),
                id: "m1".to_string(),
                label: "Macro".to_string(),
                action_type: "shortcut".to_string(),
                payload: "Ctrl+C".to_string(),
            },
            BridgeInboundMessage::Obs {
                request_id: "r3".to_string(),
                on_air: true,
            },
            BridgeInboundMessage::Rule {
                request_id: "r4".to_string(),
                rule_id: "rule-1".to_string(),
                active: true,
            },
            BridgeInboundMessage::PowerProfile {
                request_id: "r5".to_string(),
                profile: "performance".to_string(),
            },
            BridgeInboundMessage::SubscribeMetrics {
                interval_ms: Some(1000),
            },
        ];

        for frame in frames {
            let has_req_id = inbound_request_meta(&frame).0.is_some();
            let res = process_inbound_message(&deps, &mut session, frame).await;
            if has_req_id {
                assert_eq!(res.outbound_json.len(), 1);
                let ack: serde_json::Value = serde_json::from_str(&res.outbound_json[0]).unwrap();
                assert_eq!(ack["ok"], false);
                assert!(ack["message"].as_str().unwrap_or("").contains("Handshake hello required"));
            } else {
                assert!(res.outbound_json.is_empty());
            }
        }

        let emitted = events.0.lock().unwrap();
        assert!(
            !emitted.iter().any(|(e, _)| e.starts_with("bridge:") || e == "brightness:updated"),
            "Pre-hello commands must never emit bridge/hardware events"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn ws_enforces_notch_controls_capability_on_privileged_commands() {
        let dir = std::env::temp_dir().join(format!("luixiang-capgate-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "capgate-token");
        {
            let mut cfg = deps.config.write().await;
            cfg.capabilities.insert("notch_controls".to_string(), false);
        }

        let mut session = WsClientSessionState::new();
        let _ = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::Hello {
                request_id: "h1".to_string(),
                client: "Pixel-Test".to_string(),
                protocol_version: "1.2".to_string(),
                mode: "usb".to_string(),
                capabilities: vec!["notch_controls".to_string()],
                pairing_session_id: None,
            },
        )
        .await;
        assert!(session.hello_negotiated);
        events.0.lock().unwrap().clear();

        let blocked_frames = vec![
            BridgeInboundMessage::SystemBrightness {
                request_id: "c1".to_string(),
                brightness_percent: 50,
            },
            BridgeInboundMessage::Brightness {
                request_id: "c2".to_string(),
                brightness_percent: 70,
            },
            BridgeInboundMessage::Action {
                request_id: "c3".to_string(),
                id: "m1".to_string(),
                label: "Macro".to_string(),
                action_type: "shortcut".to_string(),
                payload: "Ctrl+S".to_string(),
            },
            BridgeInboundMessage::Obs {
                request_id: "c4".to_string(),
                on_air: true,
            },
            BridgeInboundMessage::Rule {
                request_id: "c5".to_string(),
                rule_id: "r1".to_string(),
                active: true,
            },
            BridgeInboundMessage::PowerProfile {
                request_id: "c6".to_string(),
                profile: "gaming".to_string(),
            },
        ];

        for frame in blocked_frames {
            let res = process_inbound_message(&deps, &mut session, frame).await;
            assert_eq!(res.outbound_json.len(), 1);
            let ack: serde_json::Value = serde_json::from_str(&res.outbound_json[0]).unwrap();
            assert_eq!(ack["ok"], false);
            assert!(ack["message"].as_str().unwrap_or("").contains("notch_controls disabled"));
        }

        let emitted = events.0.lock().unwrap();
        assert!(
            !emitted.iter().any(|(e, _)| matches!(
                e.as_str(),
                "brightness:updated"
                    | "bridge:macro_action"
                    | "bridge:obs_toggled"
                    | "bridge:rule_toggled"
                    | "bridge:power_profile_set"
            )),
            "Disabled notch_controls must block all privileged WS commands"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auth_reject_audit_limiter_coalesces_flood_and_protects_fifo_history() {
        let dir = std::env::temp_dir().join(format!("luixiang-auditflood-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _) = make_test_deps(&dir, "flood-token");

        // Seed 10 legitimate audit records
        for i in 0..10 {
            deps.record_audit("LegitClient", &format!("media:play_{i}"), AuditOutcome::Ok);
        }

        let t0 = Instant::now();
        for _ in 0..600 {
            deps.record_auth_rejected_audit("DeskDeck-HTTP", "Unauthorized", t0);
        }

        let rows = deps.db.lock().unwrap().list_audit("all", "all", 500).unwrap();
        let legit_count = rows.iter().filter(|r| r.client == "LegitClient").count();
        let reject_count = rows
            .iter()
            .filter(|r| r.action.starts_with("auth_rejected:Unauthorized"))
            .count();
        assert_eq!(legit_count, 10, "Legitimate audit history must not be evicted by auth flood");
        assert_eq!(reject_count, AUTH_REJECT_AUDIT_BURST as usize);

        // After the rate-limit window elapses, next rejection logs the coalesced suppressed count
        let t1 = t0 + AUTH_REJECT_AUDIT_WINDOW + Duration::from_millis(10);
        deps.record_auth_rejected_audit("DeskDeck-HTTP", "Unauthorized", t1);
        let rows_after = deps.db.lock().unwrap().list_audit("all", "all", 500).unwrap();
        assert!(
            rows_after
                .iter()
                .any(|r| r.action == "auth_rejected:Unauthorized (+597 suppressed)"),
            "Coalesced count should be reported on next window"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn phone_status_emits_presence_and_acks_when_request_id_present() {
        let dir = std::env::temp_dir().join(format!("luixiang-phonestatus-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "phone-token");

        // Pre-hello phone_status with requestId returns failure ack
        let mut pre_hello_session = WsClientSessionState::new();
        let pre_msg: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"phone_status","requestId":"ps-pre","batteryPercent":75,"isCharging":false}"#,
        )
        .expect("parse phone_status with requestId");
        assert_eq!(inbound_request_meta(&pre_msg), (Some("ps-pre"), "phone_status"));
        let pre_res = process_inbound_message(&deps, &mut pre_hello_session, pre_msg).await;
        assert_eq!(pre_res.outbound_json.len(), 1);
        let pre_ack: serde_json::Value = serde_json::from_str(&pre_res.outbound_json[0]).unwrap();
        assert_eq!(pre_ack["ok"], false);
        assert_eq!(pre_ack["requestId"], "ps-pre");
        assert_eq!(pre_ack["commandType"], "phone_status");

        // Authenticated session: phone_status WITH requestId emits presence AND ack
        let mut session = WsClientSessionState::new();
        session.hello_negotiated = true;
        session.client_name = "DeskDeck-Android".to_string();

        let with_id: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"phone_status","requestId":"ps-1","batteryPercent":84,"isCharging":true}"#,
        )
        .expect("parse phone_status with requestId");
        let res_with = process_inbound_message(&deps, &mut session, with_id).await;
        assert_eq!(res_with.outbound_json.len(), 1);
        let ack: serde_json::Value = serde_json::from_str(&res_with.outbound_json[0]).unwrap();
        assert_eq!(ack["type"], "ack");
        assert_eq!(ack["requestId"], "ps-1");
        assert_eq!(ack["commandType"], "phone_status");
        assert_eq!(ack["ok"], true);

        // Older client: phone_status WITHOUT requestId deserializes cleanly, emits presence, sends no ack
        let without_id: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"phone_status","batteryPercent":52,"isCharging":false}"#,
        )
        .expect("parse legacy phone_status without requestId");
        assert_eq!(inbound_request_meta(&without_id), (None, "phone_status"));
        let res_without = process_inbound_message(&deps, &mut session, without_id).await;
        assert!(res_without.outbound_json.is_empty());

        let emitted = events.0.lock().unwrap();
        let presence_events: Vec<_> = emitted
            .iter()
            .filter(|(e, _)| e == "bridge:device_presence")
            .collect();
        assert_eq!(presence_events.len(), 2);
        assert_eq!(presence_events[0].1["deviceId"], "dev-deskdeck-android");
        assert_eq!(presence_events[0].1["batteryPercent"], 84);
        assert_eq!(presence_events[0].1["isCharging"], true);
        assert_eq!(presence_events[1].1["batteryPercent"], 52);
        assert_eq!(presence_events[1].1["isCharging"], false);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn system_power_and_process_kill_dispatch_directly_when_notch_confirm_disabled() {
        let dir = std::env::temp_dir().join(format!("luixiang-powerkill-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, events) = make_test_deps(&dir, "pk-token");
        {
            let mut cfg = deps.config.write().await;
            cfg.require_notch_confirm_for_power_and_kill = false;
        }

        let mut session = WsClientSessionState::new();
        session.hello_negotiated = true;
        session.client_name = "DeskDeck-Android".to_string();

        // Valid system_power dispatches directly
        let pwr_ok = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::SystemPower {
                request_id: "pwr-ok".to_string(),
                action: "sleep".to_string(),
            },
        )
        .await;
        assert_eq!(pwr_ok.outbound_json.len(), 1);
        let pwr_ok_ack: serde_json::Value = serde_json::from_str(&pwr_ok.outbound_json[0]).unwrap();
        assert_eq!(pwr_ok_ack["ok"], true);
        assert_eq!(pwr_ok_ack["commandType"], "system_power");
        assert_eq!(pwr_ok_ack["requestId"], "pwr-ok");

        // Invalid system_power is denied
        let pwr_bad = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::SystemPower {
                request_id: "pwr-bad".to_string(),
                action: "format_disk".to_string(),
            },
        )
        .await;
        assert_eq!(pwr_bad.outbound_json.len(), 1);
        let pwr_bad_ack: serde_json::Value = serde_json::from_str(&pwr_bad.outbound_json[0]).unwrap();
        assert_eq!(pwr_bad_ack["ok"], false);
        assert_eq!(pwr_bad_ack["commandType"], "system_power");

        // Valid process_kill dispatches directly
        let kill_ok = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::ProcessKill {
                request_id: "kill-ok".to_string(),
                pid: 4242,
                name: "Code.exe".to_string(),
            },
        )
        .await;
        assert_eq!(kill_ok.outbound_json.len(), 1);
        let kill_ok_ack: serde_json::Value = serde_json::from_str(&kill_ok.outbound_json[0]).unwrap();
        assert_eq!(kill_ok_ack["ok"], true);
        assert_eq!(kill_ok_ack["commandType"], "process_kill");

        // Invalid process_kill (pid == 0) is denied
        let kill_bad = process_inbound_message(
            &deps,
            &mut session,
            BridgeInboundMessage::ProcessKill {
                request_id: "kill-bad".to_string(),
                pid: 0,
                name: "System".to_string(),
            },
        )
        .await;
        assert_eq!(kill_bad.outbound_json.len(), 1);
        let kill_bad_ack: serde_json::Value = serde_json::from_str(&kill_bad.outbound_json[0]).unwrap();
        assert_eq!(kill_bad_ack["ok"], false);
        assert_eq!(kill_bad_ack["commandType"], "process_kill");

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted
            .iter()
            .any(|(e, p)| e == "bridge:system_power" && p["action"] == "sleep"));
        assert!(!emitted
            .iter()
            .any(|(e, p)| e == "bridge:system_power" && p["action"] == "format_disk"));
        assert!(emitted
            .iter()
            .any(|(e, p)| e == "bridge:process_kill" && p["pid"] == 4242 && p["name"] == "Code.exe"));
        assert!(!emitted
            .iter()
            .any(|(e, p)| e == "bridge:process_kill" && p["pid"] == 0));

        let audit_rows = deps
            .db
            .lock()
            .unwrap()
            .list_audit("android", "all", 50)
            .unwrap();
        assert!(audit_rows
            .iter()
            .any(|r| r.action == "system_power:sleep" && r.outcome == "ok"));
        assert!(audit_rows
            .iter()
            .any(|r| r.action == "system_power:invalid" && r.outcome == "denied"));
        assert!(audit_rows
            .iter()
            .any(|r| r.action == "process_kill" && r.outcome == "ok"));
        assert!(audit_rows
            .iter()
            .any(|r| r.action == "process_kill:invalid" && r.outcome == "denied"));

        let _ = std::fs::remove_dir_all(&dir);
    }
