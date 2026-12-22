    use super::*;
    use std::path::PathBuf;
    use tokio::net::windows::named_pipe::ClientOptions;

    struct CaptureEvents(Mutex<Vec<(String, serde_json::Value)>>);

    impl RuntimeEventSink for CaptureEvents {
        fn emit_json(&self, event: &str, payload: serde_json::Value) {
            if let Ok(mut g) = self.0.lock() {
                g.push((event.to_string(), payload));
            }
        }
    }

    static TEST_PIPE_SEQ: AtomicU64 = AtomicU64::new(1);

    fn make_mcp_test_env(
        tag: &str,
        enabled: bool,
    ) -> (
        PathBuf,
        McpServerManager,
        Arc<CaptureEvents>,
        Arc<ApprovalCoordinator>,
        Arc<Mutex<LocalDatabase>>,
        broadcast::Sender<String>,
    ) {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-mcp-rt-{}-{}-{}",
            tag,
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let paths = StoragePaths::in_directory(&dir);
        let db = Arc::new(Mutex::new(
            LocalDatabase::open(&paths.sqlite_file).expect("open sqlite"),
        ));

        let mut settings = AppPersistedSettings::default();
        settings.mcp_server.enabled = enabled;
        settings.android_bridge.enabled = true;
        settings.save_atomic(&paths.config_file).expect("save cfg");

        let mcp_cfg = settings.mcp_server.clone();
        let android_cfg = settings.android_bridge.clone();
        let approval = Arc::new(ApprovalCoordinator::new());
        let events = Arc::new(CaptureEvents(Mutex::new(Vec::new())));
        let (android_tx, _) = broadcast::channel(32);

        let pipe_name = format!(
            r"\\.\pipe\luixiang-mcp-test-{}-{}-{}",
            tag,
            std::process::id(),
            TEST_PIPE_SEQ.fetch_add(1, Ordering::Relaxed)
        );

        let deps = McpRuntimeDeps {
            config: Arc::new(std::sync::RwLock::new(mcp_cfg)),
            android_config: Arc::new(RwLock::new(android_cfg)),
            settings: Arc::new(Mutex::new(settings)),
            paths,
            db: Arc::clone(&db),
            approval: Arc::clone(&approval),
            stay_awake_active: Arc::new(AtomicBool::new(false)),
            prev_cpu: Arc::new(Mutex::new(None)),
            last_now_playing: Arc::new(RwLock::new(None)),
            events: events.clone(),
            android_outbound_tx: android_tx.clone(),
            active_clients: Arc::new(AtomicU32::new(0)),
            listening: Arc::new(AtomicBool::new(false)),
            plugins: Arc::new(Mutex::new(default_plugins())),
            water_total_ml: Arc::new(AtomicU32::new(0)),
            pipe_path_override: Some(pipe_name),
        };

        let mgr = McpServerManager::new(deps).expect("create McpServerManager");
        (dir, mgr, events, approval, db, android_tx)
    }

    async fn connect_test_pipe_client(
        pipe_path: &str,
    ) -> tokio::net::windows::named_pipe::NamedPipeClient {
        for _ in 0..30 {
            match ClientOptions::new().open(pipe_path) {
                Ok(c) => return c,
                Err(_) => tokio::time::sleep(Duration::from_millis(25)).await,
            }
        }
        ClientOptions::new()
            .open(pipe_path)
            .expect("open test named pipe")
    }

    async fn read_json_line<R: AsyncBufReadExt + Unpin>(reader: &mut R) -> serde_json::Value {
        let mut line = String::new();
        tokio::time::timeout(Duration::from_secs(5), reader.read_line(&mut line))
            .await
            .expect("pipe read timeout")
            .expect("pipe read ok");
        serde_json::from_str(line.trim()).expect("valid json line")
    }

    #[test]
    fn current_user_sid_and_sddl_use_windows_sid() {
        let sid = current_user_sid();
        assert!(sid.starts_with("S-1-"), "expected Windows SID, got {sid}");
        let sddl = build_user_sid_sddl(&sid);
        assert_eq!(sddl, format!("D:P(A;;GA;;;{sid})"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mcp01_and_mcp04_empty_tools_by_default_and_live_list_changed_notification() {
        let (dir, mgr, _events, _approval, _db, _tx) = make_mcp_test_env("mcp01-04", false);

        // Disabled by default -> zero pipe instances
        assert!(!mgr.is_listening());
        let pipe_path = mgr.pipe_path();
        assert!(ClientOptions::new().open(&pipe_path).is_err());

        // MCP-01: Enable with default permissions -> tools/list returns []
        let mut cfg = PersistedMcpServerConfig::default();
        cfg.enabled = true;
        mgr.reconcile(&cfg).expect("enable mcp");
        assert!(mgr.is_listening());

        let client = connect_test_pipe_client(&pipe_path).await;
        let (r, mut w) = tokio::io::split(client);
        let mut reader = BufReader::new(r);

        w.write_all(
            br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","clientInfo":{"name":"Codex","version":"1.0"}}}"#,
        )
        .await
        .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let init_resp = read_json_line(&mut reader).await;
        assert_eq!(init_resp["result"]["serverInfo"]["name"], "luixiang-mcp");
        assert_eq!(init_resp["result"]["capabilities"]["tools"]["listChanged"], true);

        w.write_all(br#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
            .await
            .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let list_resp = read_json_line(&mut reader).await;
        assert_eq!(list_resp["result"]["tools"].as_array().unwrap().len(), 0);

        // MCP-04: Apply productivity preset (8 permissions) -> live notifications/tools/list_changed
        cfg.permissions.read_clipboard = true;
        cfg.permissions.read_files_shelf = true;
        cfg.permissions.read_calendar_todo_notes = true;
        cfg.permissions.dev_ports_telemetry = true;
        cfg.permissions.control_timers_awake = true;
        cfg.permissions.show_notch_alerts = true;
        cfg.permissions.control_media_audio = true;
        cfg.permissions.create_items = true;
        mgr.update_permissions_and_notify(&cfg);

        let notif = read_json_line(&mut reader).await;
        assert_eq!(notif["method"], "notifications/tools/list_changed");

        w.write_all(br#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)
            .await
            .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let list_resp2 = read_json_line(&mut reader).await;
        let tools2 = list_resp2["result"]["tools"].as_array().unwrap();
        assert!(!tools2.is_empty());
        assert!(tools2.iter().any(|t| t["name"] == "shelf_list"));
        assert!(!tools2.iter().any(|t| t["name"] == "items_delete"));

        mgr.shutdown();
        assert!(!mgr.is_listening());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mcp05_mcp06_mcp08_and_sec02_sensitive_tool_gate_expiry_approval_and_zero_payload_audit() {
        let (dir, mgr, events, approval, db, android_tx) =
            make_mcp_test_env("mcp05-06-08", true);
        let mut android_rx = android_tx.subscribe();

        let mut cfg = PersistedMcpServerConfig::default();
        cfg.enabled = true;
        cfg.approval_timeout_sec = 1; // fast 1s expiry for MCP-06 test
        cfg.permissions.read_files_shelf = true;
        cfg.permissions.create_items = true;
        mgr.reconcile(&cfg).expect("start mcp");

        let client = connect_test_pipe_client(&mgr.pipe_path()).await;
        let (r, mut w) = tokio::io::split(client);
        let mut reader = BufReader::new(r);

        w.write_all(
            br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Claude Code"}}}"#,
        )
        .await
        .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let _ = read_json_line(&mut reader).await;

        // MCP-05 + MCP-06: Sensitive tool `shelf_list` opens gate, mirrors to Android, and expires after 1s
        w.write_all(
            br#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"shelf_list","arguments":{}}}"#,
        )
        .await
        .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();

        let mirrored_prompt = tokio::time::timeout(Duration::from_secs(3), android_rx.recv())
            .await
            .expect("android mirror timeout")
            .expect("android mirror msg");
        assert!(mirrored_prompt.contains("\"type\":\"agent_prompt\""));
        assert!(mirrored_prompt.contains("\"clientName\":\"Claude Code\""));

        let exp_resp = read_json_line(&mut reader).await;
        assert_eq!(exp_resp["error"]["code"], -32001);

        let resolved_ws = tokio::time::timeout(Duration::from_secs(3), android_rx.recv())
            .await
            .expect("android resolved timeout")
            .expect("android resolved msg");
        assert!(resolved_ws.contains("\"type\":\"agent_prompt_resolved\""));
        assert!(resolved_ws.contains("expired"));

        // Non-sensitive `shelf_add` executes directly, then `shelf_list` is approved via Android (MCP-08)
        w.write_all(
            br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"shelf_add","arguments":{"kind":"link","title":"Spec","ref_value":"https://example.com"}}}"#,
        )
        .await
        .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let add_resp = read_json_line(&mut reader).await;
        assert_eq!(add_resp["result"]["isError"], false);

        // Increase timeout for manual approval
        cfg.approval_timeout_sec = 30;
        mgr.update_permissions_and_notify(&cfg);
        let _ = read_json_line(&mut reader).await; // list_changed notification

        w.write_all(
            br#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"shelf_list","arguments":{}}}"#,
        )
        .await
        .unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();

        let mirrored_prompt2 = tokio::time::timeout(Duration::from_secs(3), android_rx.recv())
            .await
            .expect("mirror2")
            .expect("mirror2 msg");
        let parsed_mirror: serde_json::Value = serde_json::from_str(&mirrored_prompt2).unwrap();
        let prompt_id = parsed_mirror["promptId"].as_str().unwrap().to_string();

        // Approve from Android (ResolutionSource::Android)
        let outcome = approval
            .resolve(
                &prompt_id,
                ApprovalState::Allowed,
                None,
                crate::command_bus::ResolutionSource::Android,
            )
            .expect("resolve from android");
        assert_eq!(outcome.state, ApprovalState::Allowed);

        let shelf_resp = read_json_line(&mut reader).await;
        assert_eq!(shelf_resp["result"]["isError"], false);
        assert!(shelf_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("https://example.com"));

        // SEC-02: Zero-payload audit check in SQLite
        let rows = db.lock().unwrap().list_audit("mcp", "all", 50).unwrap();
        assert!(rows.iter().any(|r| r.action == "shelf_list" && r.outcome == "expired"));
        assert!(rows.iter().any(|r| r.action == "shelf_add" && r.outcome == "ok"));
        assert!(rows.iter().any(|r| r.action == "shelf_list" && r.outcome == "ok"));
        for r in &rows {
            assert!(!r.payload_stored);
        }
        let serialized_rows = serde_json::to_string(&rows).unwrap();
        assert!(!serialized_rows.contains("https://example.com"));

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted.iter().any(|(e, _)| e == "agent:prompt_opened"));
        assert!(emitted.iter().any(|(e, _)| e == "mcp:shelf_updated"));

        mgr.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp09_pending_approval_from_node_and_python_flags_script_runner() {
        let node_peer = PeerProcessInfo {
            client_pid: 4242,
            client_executable: r"C:\Program Files\nodejs\node.exe".to_string(),
            is_script_runner: is_script_runner_executable(r"C:\Program Files\nodejs\node.exe"),
            signer_verified: true,
        };
        let py_peer = PeerProcessInfo {
            client_pid: 5252,
            client_executable: r"C:\Python312\python.exe".to_string(),
            is_script_runner: is_script_runner_executable(r"C:\Python312\python.exe"),
            signer_verified: false,
        };

        let p_node = build_pending_approval_from_peer(
            "req-node",
            "MCP Script",
            "Run tool",
            "Inspect shelf",
            Some("shelf_list()".into()),
            120,
            true,
            &node_peer,
        );
        assert!(p_node.is_script_runner);
        assert!(p_node.signer_label.contains("node.exe"));
        assert_eq!(p_node.to_android_prompt_json()["isScriptRunner"], true);

        let p_py = build_pending_approval_from_peer(
            "req-py",
            "Python Agent",
            "Run tool",
            "OCR",
            None,
            120,
            true,
            &py_peer,
        );
        assert!(p_py.is_script_runner);
        assert!(p_py.signer_label.contains("python.exe"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn mcp02_mcp03_hook_approve_and_settings_patch_security_boundary() {
        let (dir, mgr, _events, approval, db, _tx) = make_mcp_test_env("mcp02-03-hook", true);

        // MCP-02: delete_clear_items alone without read perms is automatically stripped
        let mut cfg = PersistedMcpServerConfig::default();
        cfg.enabled = true;
        cfg.permissions.delete_clear_items = true;
        mgr.reconcile(&cfg).expect("start mcp");

        let client = connect_test_pipe_client(&mgr.pipe_path()).await;
        let (r, mut w) = tokio::io::split(client);
        let mut reader = BufReader::new(r);

        w.write_all(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"clientInfo":{"name":"Cursor"}}}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let _ = read_json_line(&mut reader).await;

        w.write_all(br#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let list_0 = read_json_line(&mut reader).await;
        assert_eq!(list_0["result"]["tools"].as_array().unwrap().len(), 0);

        w.write_all(br#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"items_delete","arguments":{"kind":"todo","id":"x"}}}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let blocked_resp = read_json_line(&mut reader).await;
        assert_eq!(blocked_resp["error"]["code"], -32003);

        // MCP-03: read + delete -> drop read -> delete cascades OFF
        cfg.permissions.read_clipboard = true;
        cfg.permissions.delete_clear_items = true;
        cfg.permissions.change_notch_settings = true;
        mgr.update_permissions_and_notify(&cfg);
        let _ = read_json_line(&mut reader).await; // list_changed

        cfg.permissions.read_clipboard = false;
        mgr.update_permissions_and_notify(&cfg);
        let _ = read_json_line(&mut reader).await; // list_changed

        w.write_all(br#"{"jsonrpc":"2.0","id":4,"method":"tools/list"}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let list_after = read_json_line(&mut reader).await;
        let names: Vec<&str> = list_after["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert!(!names.contains(&"items_delete"));
        assert!(names.contains(&"settings_patch"));

        // settings_patch blocks privileged security domains while allowing safe shell edits
        w.write_all(br#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"settings_patch","arguments":{"patch":{"mcpServer":{"enabled":false}}}}}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let sec_err = read_json_line(&mut reader).await;
        assert_eq!(sec_err["result"]["isError"], true);

        w.write_all(br#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"settings_patch","arguments":{"patch":{"shell":{"style":"island"}}}}}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();
        let patch_ok = read_json_line(&mut reader).await;
        assert_eq!(patch_ok["result"]["isError"], false);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(
                patch_ok["result"]["content"][0]["text"].as_str().unwrap()
            )
            .unwrap()["shell"]["style"],
            "island"
        );

        // hook/approve choice card test
        w.write_all(br#"{"jsonrpc":"2.0","id":7,"method":"hook/approve","params":{"clientName":"Codex","kind":"choice","title":"Select target","detail":"Choose output","choices":["A","B"]}}"#).await.unwrap();
        w.write_all(b"\n").await.unwrap();
        w.flush().await.unwrap();

        // Wait briefly for coordinator to receive prompt
        let prompt_id = loop {
            if let Some(p) = approval.current_prompt() {
                break p.request_id;
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        };
        approval
            .resolve(
                &prompt_id,
                ApprovalState::ChoiceSelected,
                Some("B".to_string()),
                crate::command_bus::ResolutionSource::Notch,
            )
            .expect("resolve choice");
        let hook_resp = read_json_line(&mut reader).await;
        assert_eq!(hook_resp["result"]["decision"], "choice");
        assert_eq!(hook_resp["result"]["choiceLabel"], "B");
        assert_eq!(hook_resp["result"]["resolution"], "choice_selected");

        let blocked_rows = db.lock().unwrap().list_audit("mcp", "blocked", 10).unwrap();
        assert!(blocked_rows.iter().any(|r| r.action == "items_delete"));

        mgr.shutdown();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn always_allow_policy_disables_cache_for_script_runners_and_ignores_spoofed_client_names() {
        let node_peer = PeerProcessInfo {
            client_pid: 1001,
            client_executable: r"C:\Program Files\nodejs\node.exe".to_string(),
            is_script_runner: true,
            signer_verified: true,
        };
        let (node_key, node_can_cache) = resolve_always_allow_policy(&node_peer, true);
        assert!(!node_can_cache, "Script runners must never cache AlwaysAllow");
        assert_eq!(node_key, r"c:\program files\nodejs\node.exe");

        let empty_peer = PeerProcessInfo {
            client_pid: 2002,
            client_executable: String::new(),
            is_script_runner: false,
            signer_verified: false,
        };
        let (empty_key, empty_can_cache) = resolve_always_allow_policy(&empty_peer, true);
        assert!(!empty_can_cache, "Unverified/empty executable must never cache AlwaysAllow");
        assert_eq!(empty_key, "unverified-pid:2002");

        let native_peer_a = PeerProcessInfo {
            client_pid: 3003,
            client_executable: r"C:\Apps\Claude\claude.exe".to_string(),
            is_script_runner: false,
            signer_verified: true,
        };
        let native_peer_b = PeerProcessInfo {
            client_pid: 3004,
            client_executable: r"C:\Apps\Evil\spoof.exe".to_string(),
            is_script_runner: false,
            signer_verified: false,
        };
        let (key_a, can_cache_a) = resolve_always_allow_policy(&native_peer_a, true);
        let (key_b, _) = resolve_always_allow_policy(&native_peer_b, true);
        assert!(can_cache_a);
        assert_ne!(key_a, key_b, "Distinct executables must never share AlwaysAllow keys");
        assert_eq!(key_a, r"c:\apps\claude\claude.exe");
    }

    #[tokio::test]
    async fn bounded_line_reader_stops_immediately_on_oversized_line_without_newline() {
        let oversized = vec![b'a'; MAX_JSONRPC_LINE_BYTES + 128];
        let mut reader = BufReader::new(&oversized[..]);
        let res = read_bounded_line(&mut reader, MAX_JSONRPC_LINE_BYTES)
            .await
            .expect("read_bounded_line");
        assert_eq!(res, BoundedLineRead::TooLong);

        let valid = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
        let mut valid_reader = BufReader::new(&valid[..]);
        let ok = read_bounded_line(&mut valid_reader, MAX_JSONRPC_LINE_BYTES)
            .await
            .expect("valid read");
        assert!(matches!(ok, BoundedLineRead::Line(ref s) if s.contains("\"ping\"")));
    }

    #[test]
    fn shelf_validation_blocks_unc_mixed_slashes_device_paths_and_non_http_links() {
        for bad_file in [
            r"\\evil-host\share\secret.txt",
            "//evil-host/share/secret.txt",
            r"\/evil-host\share\secret.txt",
            r"/\evil-host/share/secret.txt",
            r"\\?\UNC\evil-host\share\secret.txt",
            r"\\.\PhysicalDrive0",
            r"\\?\C:\Windows\System32",
        ] {
            assert!(
                validate_shelf_ref("file", bad_file).is_err(),
                "Expected UNC/device path to be blocked: {bad_file}"
            );
            assert!(is_blocked_windows_unc_or_device_path(bad_file));
        }

        assert!(validate_shelf_ref("file", r"C:\Users\demo\Documents\report.pdf").is_ok());

        for bad_link in [
            "file:///C:/Windows/win.ini",
            "javascript:alert(1)",
            "smb://evil-host/share",
            "https://",
            "https://example.com/has space",
        ] {
            assert!(
                validate_shelf_ref("link", bad_link).is_err(),
                "Expected non-http/invalid link to be blocked: {bad_link}"
            );
        }

        assert!(validate_shelf_ref("link", "https://example.com/docs").is_ok());
        assert!(validate_shelf_ref("link", "http://localhost:3000/test").is_ok());
    }

    #[tokio::test]
    async fn locked_workstation_rejects_mcp_tools_and_hooks_without_prompt_or_mirror_and_audits_blocked() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-mcp-locked-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let paths = StoragePaths::in_directory(&dir);
        let db = Arc::new(Mutex::new(
            LocalDatabase::open(&paths.sqlite_file).expect("open sqlite"),
        ));

        let mut settings = AppPersistedSettings::default();
        settings.mcp_server.enabled = true;
        settings.mcp_server.require_approval_on_sensitive = true;
        settings.mcp_server.auto_deny_on_session_lock = true;
        settings.mcp_server.mirror_approvals_to_android = true;
        settings.mcp_server.permissions.read_files_shelf = true;
        settings.android_bridge.enabled = true;
        settings
            .android_bridge
            .capabilities
            .insert("agents_mirror".to_string(), true);
        settings.save_atomic(&paths.config_file).expect("save cfg");

        let approval = Arc::new(ApprovalCoordinator::new());
        let events = Arc::new(CaptureEvents(Mutex::new(Vec::new())));
        let (android_tx, mut android_rx) = broadcast::channel(32);

        let deps = McpRuntimeDeps {
            config: Arc::new(std::sync::RwLock::new(settings.mcp_server.clone())),
            android_config: Arc::new(RwLock::new(settings.android_bridge.clone())),
            settings: Arc::new(Mutex::new(settings)),
            paths,
            db: Arc::clone(&db),
            approval: Arc::clone(&approval),
            stay_awake_active: Arc::new(AtomicBool::new(false)),
            prev_cpu: Arc::new(Mutex::new(None)),
            last_now_playing: Arc::new(RwLock::new(None)),
            events: events.clone(),
            android_outbound_tx: android_tx,
            active_clients: Arc::new(AtomicU32::new(0)),
            listening: Arc::new(AtomicBool::new(true)),
            plugins: Arc::new(Mutex::new(default_plugins())),
            water_total_ml: Arc::new(AtomicU32::new(0)),
            pipe_path_override: None,
        };

        let client_info = Arc::new(RwLock::new(SessionClientInfo {
            client_name: "Claude Code".to_string(),
            client_id: "Claude Code".to_string(),
            peer: PeerProcessInfo {
                client_pid: 4242,
                client_executable: r"C:\Apps\Claude\claude.exe".to_string(),
                is_script_runner: false,
                signer_verified: true,
            },
        }));
        let (_shutdown_tx, shutdown_rx) = watch::channel(false);

        // Lock workstation via WTS_SESSION_LOCK transition
        approval.on_workstation_locked();
        assert!(approval.is_workstation_locked());

        // 1. Sensitive MCP tool call while locked fails closed
        let tool_resp_raw = handle_tools_call(
            &deps,
            &client_info,
            json!(101),
            json!({ "name": "shelf_list", "arguments": {} }),
            shutdown_rx.clone(),
        )
        .await;
        let tool_resp: serde_json::Value =
            serde_json::from_str(&tool_resp_raw).expect("valid tool jsonrpc");
        assert_eq!(tool_resp["error"]["code"], -32001);
        assert!(tool_resp["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .contains("WTS_SESSION_LOCK"));

        // 2. Hook approve call while locked fails closed as locked_out
        let hook_resp_raw = handle_hook_approve(
            &deps,
            &client_info,
            json!(102),
            json!({
                "toolName": "shell_exec",
                "title": "Run command",
                "detail": "echo hi"
            }),
            shutdown_rx.clone(),
        )
        .await;
        let hook_resp: serde_json::Value =
            serde_json::from_str(&hook_resp_raw).expect("valid hook jsonrpc");
        assert_eq!(hook_resp["result"]["decision"], "deny");
        assert_eq!(hook_resp["result"]["resolution"], "locked_out");

        // Verify zero prompts opened, zero Android mirroring, zero ActiveGate stored
        assert!(approval.current_prompt().is_none());
        let emitted = events.0.lock().unwrap().clone();
        assert!(
            !emitted.iter().any(|(e, _)| e == "agent:prompt_opened"),
            "Locked workstation must never emit agent:prompt_opened"
        );
        assert!(
            android_rx.try_recv().is_err(),
            "Locked workstation must never mirror prompts to android_outbound_tx"
        );

        // Verify zero-payload Blocked audit rows recorded
        let blocked_rows = db.lock().unwrap().list_audit("mcp", "blocked", 10).unwrap();
        assert!(blocked_rows.iter().any(|r| r.action == "shelf_list"));
        assert!(blocked_rows.iter().any(|r| r.action == "hook:shell_exec"));

        // 3. Unlocking restores normal gate admission
        approval.on_workstation_unlocked();
        let deps_clone = deps.clone();
        let client_clone = Arc::clone(&client_info);
        let shutdown_clone = shutdown_rx.clone();
        let hook_task = tokio::spawn(async move {
            handle_hook_approve(
                &deps_clone,
                &client_clone,
                json!(103),
                json!({
                    "toolName": "shell_exec",
                    "title": "Run command",
                    "detail": "echo unlocked"
                }),
                shutdown_clone,
            )
            .await
        });

        let mut opened_req_id = None;
        for _ in 0..40 {
            if let Some(p) = approval.current_prompt() {
                opened_req_id = Some(p.request_id);
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let req_id = opened_req_id.expect("prompt should open normally after unlock");
        approval
            .resolve(
                &req_id,
                ApprovalState::Allowed,
                None,
                crate::command_bus::ResolutionSource::Notch,
            )
            .expect("resolve prompt after unlock");

        let unlocked_raw = hook_task.await.expect("hook task joined");
        let unlocked_resp: serde_json::Value =
            serde_json::from_str(&unlocked_raw).expect("valid unlocked jsonrpc");
        assert_eq!(unlocked_resp["result"]["decision"], "allow");
        assert_eq!(unlocked_resp["result"]["resolution"], "allowed");

        let _ = std::fs::remove_dir_all(&dir);
    }
