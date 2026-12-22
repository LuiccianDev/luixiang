//! Cross-module integration tests for `luixiang-desktop-notch` (`rust-windows`).
//!
//! Covers deterministic host workflows across `storage`, `hotkeys`, `command_bus`,
//! `bridge_server`, and `mcp_runtime` using isolated temporary SQLite databases
//! and in-memory event sinks without live Win32 windows, hardware audio, or DPAPI prompts.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex, RwLock as StdRwLock};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tokio::sync::{broadcast, RwLock};
use tower::ServiceExt as _;
use zeroize::Zeroizing;

use luixiang_desktop_notch::android_bridge::{ActiveQrSession, AndroidTransportMode};
use luixiang_desktop_notch::bridge_server::{
    build_bridge_router, AuthRejectAuditLimiter, BridgeEventSink, BridgeRuntimeDeps,
    PomodoroStateSnapshot,
};
use luixiang_desktop_notch::command_bus::{
    emit_prompt_opened, emit_prompt_resolved, ApprovalCoordinator, ApprovalState, AuditOutcome,
    CommandChannel, PendingApproval, ResolutionSource, RuntimeEventSink,
};
use luixiang_desktop_notch::hardware_audio::StayAwakeManager;
use luixiang_desktop_notch::hotkeys::{
    normalize_shortcut_combo, parse_win32_hotkey, NotchQuickActionId, QuickActionShortcutMap,
};
use luixiang_desktop_notch::mcp_runtime::{
    build_pending_approval_from_peer, build_user_sid_sddl, default_plugins,
    default_user_pipe_path, read_bounded_line, BoundedLineRead, McpRuntimeDeps, McpServerManager,
    PeerProcessInfo,
};
use luixiang_desktop_notch::media_service::{MediaRuntimeSnapshot, MediaServiceHandle};
use luixiang_desktop_notch::storage::{
    unix_timestamp_ms, AppPersistedSettings, LocalDatabase, PersistedAndroidBridgeConfig,
    PersistedMcpServerConfig, StoragePaths,
};

struct TempWorkspace {
    dir: std::path::PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-integ-{prefix}-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        Self { dir }
    }

    fn path(&self) -> &Path {
        &self.dir
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[derive(Default)]
struct RecordingSink {
    events: Mutex<Vec<(String, serde_json::Value)>>,
}

impl RuntimeEventSink for RecordingSink {
    fn emit_json(&self, event: &str, payload: serde_json::Value) {
        if let Ok(mut guard) = self.events.lock() {
            guard.push((event.to_string(), payload));
        }
    }
}

impl RecordingSink {
    fn snapshot(&self) -> Vec<(String, serde_json::Value)> {
        self.events.lock().unwrap().clone()
    }
}

fn make_shared_bridge_deps(
    root: &Path,
    db: Arc<Mutex<LocalDatabase>>,
    approval: Arc<ApprovalCoordinator>,
    outbound_tx: broadcast::Sender<String>,
    events: Arc<RecordingSink>,
    token: &str,
) -> BridgeRuntimeDeps {
    let mut cfg = PersistedAndroidBridgeConfig::default();
    cfg.enabled = true;
    cfg.transport = AndroidTransportMode::UsbAdbLoopback;
    cfg.port = 8765;
    cfg.capabilities.insert("shelf_push".to_string(), true);
    cfg.capabilities.insert("system_stats".to_string(), true);

    let tok = token.to_string();
    let bridge_events: Arc<dyn BridgeEventSink> = events;

    let stay_awake_active = Arc::new(AtomicBool::new(false));
    BridgeRuntimeDeps {
        config: Arc::new(RwLock::new(cfg)),
        shell_style: Arc::new(RwLock::new("notch".to_string())),
        db,
        approval,
        outbound_tx,
        stay_awake_active: stay_awake_active.clone(),
        stay_awake_manager: StayAwakeManager::mock_for_tests(stay_awake_active),
        media_service: MediaServiceHandle::mock_for_tests(MediaRuntimeSnapshot::default()),
        pomodoro_state: Arc::new(Mutex::new(PomodoroStateSnapshot::default())),
        prev_cpu: Arc::new(Mutex::new(None)),
        active_clients: Arc::new(AtomicU32::new(0)),
        listening: Arc::new(AtomicBool::new(true)),
        last_now_playing: Arc::new(RwLock::new(None)),
        events: bridge_events,
        token_reader: Arc::new(move || Some(Zeroizing::new(tok.clone()))),
        certs_dir: root.join("certs"),
        qr_session: Arc::new(Mutex::new(None)),
        auth_reject_limiter: Arc::new(Mutex::new(AuthRejectAuditLimiter::new())),
    }
}

#[tokio::test]
async fn bridge_http_pairing_and_shelf_push_persist_to_sqlite_with_zero_payload_audit() {
    let ws = TempWorkspace::new("bridge-shelf");
    let db = Arc::new(Mutex::new(
        LocalDatabase::open(&ws.path().join("luixiang.db")).unwrap(),
    ));
    let approval = Arc::new(ApprovalCoordinator::new());
    let (outbound_tx, _outbound_rx) = broadcast::channel::<String>(32);
    let events = Arc::new(RecordingSink::default());

    let deps = make_shared_bridge_deps(
        ws.path(),
        db.clone(),
        approval,
        outbound_tx,
        events.clone(),
        "integ-bearer-secret",
    );
    let app = build_bridge_router(deps.clone());

    // 1. Unauthorized request must return 401 and record a Blocked audit entry.
    let unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .header("host", "127.0.0.1:8765")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    // 2. Rotate one-time QR pairing session, pair once, and reject replay.
    let qr = ActiveQrSession::rotate("192.168.1.42", 8765, "sha256:0123456789abcdef").unwrap();
    let sid = qr.session_id.clone();
    *deps.qr_session.lock().unwrap() = Some(qr);

    let pair_payload = serde_json::json!({
        "sessionId": sid,
        "requestId": "pair-integ-1",
        "deviceName": "Pixel-Integ"
    })
    .to_string();

    let pair_ok = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/pair")
                .header("host", "127.0.0.1:8765")
                .header("authorization", "Bearer integ-bearer-secret")
                .body(Body::from(pair_payload.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pair_ok.status(), StatusCode::OK);

    let pair_replay = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/pair")
                .header("host", "127.0.0.1:8765")
                .header("authorization", "Bearer integ-bearer-secret")
                .body(Body::from(pair_payload))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pair_replay.status(), StatusCode::FORBIDDEN);

    // 3. Push a sensitive shelf snippet over REST and verify SQLite persistence + zero-payload audit.
    let secret_snippet = "TOP_SECRET_API_KEY_DO_NOT_AUDIT_998877";
    let push_body = serde_json::json!({
        "title": "deploy-notes.txt",
        "content": secret_snippet,
        "kind": "note"
    })
    .to_string();

    let push_resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/shelf/push")
                .header("host", "127.0.0.1:8765")
                .header("content-type", "application/json")
                .header("authorization", "Bearer integ-bearer-secret")
                .body(Body::from(push_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(push_resp.status(), StatusCode::OK);

    let (shelf_items, audits) = {
        let guard = db.lock().unwrap();
        (
            guard.list_shelf_items().unwrap(),
            guard.list_audit("all", "all", 50).unwrap(),
        )
    };
    assert_eq!(shelf_items.len(), 1);
    assert_eq!(shelf_items[0].title, "deploy-notes.txt");
    assert_eq!(shelf_items[0].ref_value, secret_snippet);

    assert!(audits
        .iter()
        .any(|e| e.action == "auth_rejected:Unauthorized" && e.outcome == "blocked"));
    assert!(audits
        .iter()
        .any(|e| e.action == "shelf_push" && e.outcome == "ok"));
    // Zero-payload audit invariant: secret content must NEVER appear in audit logs.
    assert!(audits.iter().all(|e| !e.action.contains(secret_snippet)));

    let recorded = events.snapshot();
    assert!(recorded.iter().any(|(name, _)| name == "bridge:shelf_push"));
}

#[tokio::test]
async fn mcp_peer_approval_mirrors_to_android_outbound_and_resolves_via_shared_coordinator() {
    let ws = TempWorkspace::new("mcp-android-gate");
    let db = Arc::new(Mutex::new(
        LocalDatabase::open(&ws.path().join("luixiang.db")).unwrap(),
    ));
    let approval = Arc::new(ApprovalCoordinator::new());
    let (outbound_tx, mut outbound_rx) = broadcast::channel::<String>(32);
    let events = Arc::new(RecordingSink::default());

    let peer = PeerProcessInfo {
        client_pid: 4242,
        client_executable: r"C:\Program Files\nodejs\node.exe".to_string(),
        is_script_runner: true,
        signer_verified: false,
    };

    let pending = build_pending_approval_from_peer(
        "mcp-integ-req-1",
        "node.exe",
        "Run build script",
        "Run build script in workspace",
        Some("npm run build".to_string()),
        120,
        true,
        &peer,
    );
    assert_eq!(pending.channel, CommandChannel::Mcp);
    assert!(pending.is_script_runner);
    assert!(!pending.signer_verified);
    assert!(pending.mirrored_to_android);

    // Open gate on shared ApprovalCoordinator and mirror to Android outbound channel.
    let _permit = approval.try_acquire_gate().expect("gate permit available");
    let rx = approval.open_gate(pending.clone(), "node.exe", "system_run_command", false);
    emit_prompt_opened(&*events, Some(&outbound_tx), &pending);

    let outbound_opened = outbound_rx.try_recv().expect("Android outbound opened frame");
    let opened_json: serde_json::Value = serde_json::from_str(&outbound_opened).unwrap();
    assert_eq!(opened_json["type"], "agent_prompt");
    assert_eq!(opened_json["promptId"], "mcp-integ-req-1");

    // Resolve from Android companion channel and verify coordinator + outbound + audit.
    let outcome = approval
        .resolve(
            "mcp-integ-req-1",
            ApprovalState::Allowed,
            None,
            ResolutionSource::Android,
        )
        .expect("resolution succeeds");
    assert_eq!(outcome.state, ApprovalState::Allowed);
    assert_eq!(outcome.source, ResolutionSource::Android);

    emit_prompt_resolved(&*events, Some(&outbound_tx), &outcome);
    let resolved = rx.await.expect("waiter receives resolution");
    assert_eq!(resolved.state, ApprovalState::Allowed);

    let outbound_resolved = outbound_rx
        .try_recv()
        .expect("Android outbound resolved frame");
    let resolved_json: serde_json::Value = serde_json::from_str(&outbound_resolved).unwrap();
    assert_eq!(resolved_json["type"], "agent_prompt_resolved");
    assert_eq!(resolved_json["promptId"], "mcp-integ-req-1");

    {
        let guard = db.lock().unwrap();
        guard
            .append_audit(
                CommandChannel::Mcp,
                "node.exe",
                "system_run_command",
                AuditOutcome::Ok,
            )
            .unwrap();
        let rows = guard.list_audit("mcp", "all", 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].channel, "mcp");
        assert_eq!(rows[0].action, "system_run_command");
    }

    let recorded = events.snapshot();
    assert!(recorded
        .iter()
        .any(|(name, _)| name == "agent:prompt_opened"));
    assert!(recorded
        .iter()
        .any(|(name, _)| name == "agent:prompt_resolved"));
}

#[tokio::test]
async fn hotkeys_atomic_settings_persistence_and_session_lock_coordinator_lockout() {
    let ws = TempWorkspace::new("hotkeys-settings-lock");
    let paths = StoragePaths::in_directory(ws.path());

    // 1. Default settings must keep Bridge and MCP disabled by default (opt-in security invariant).
    let mut settings = AppPersistedSettings::load_or_default(&paths.config_file).unwrap();
    assert!(!settings.android_bridge.enabled);
    assert!(!settings.mcp_server.enabled);

    // 2. Assign a colliding shortcut and verify deterministic swap + Win32 binding conversion.
    let mut map = QuickActionShortcutMap::default();
    let prev_expand = map.toggle_expand.clone();
    let prev_ring = map.open_ring.clone();
    let normalized = normalize_shortcut_combo("ctrl+shift+n").unwrap();
    assert_eq!(normalized, "Ctrl+Shift+N");
    assert!(parse_win32_hotkey(1, &normalized).is_some());

    map.assign_shortcut(NotchQuickActionId::ToggleExpand, &prev_ring)
        .unwrap();
    assert_eq!(map.toggle_expand, prev_ring);
    assert_eq!(map.open_ring, prev_expand);
    assert_eq!(map.to_win32_bindings().len(), 7);

    settings.shortcuts = map.clone();
    settings.save_atomic(&paths.config_file).unwrap();

    let reloaded = AppPersistedSettings::load_or_default(&paths.config_file).unwrap();
    assert_eq!(reloaded.shortcuts.toggle_expand, map.toggle_expand);
    assert_eq!(reloaded.shortcuts.open_ring, map.open_ring);

    // 3. Workstation lock must lock out any active approval gate and clear AlwaysAllow cache.
    let coordinator = ApprovalCoordinator::new();
    let cache_key = ("claude.exe".to_string(), "notes_write".to_string());
    let prompt_cache = PendingApproval::new_permission(
        "lock-cache-1",
        "claude.exe",
        "Write note",
        true,
        false,
        false,
    );
    let _rx1 = coordinator.open_gate(prompt_cache, "claude.exe", "notes_write", true);
    coordinator
        .resolve(
            "lock-cache-1",
            ApprovalState::AlwaysAllowed,
            None,
            ResolutionSource::Notch,
        )
        .unwrap();
    assert!(coordinator.is_always_allowed(&cache_key.0, &cache_key.1));

    let active_prompt = PendingApproval::new_permission(
        "lock-active-2",
        "claude.exe",
        "Run command",
        true,
        false,
        true,
    );
    let rx2 = coordinator.open_gate(active_prompt, "claude.exe", "system_run_command", false);

    let locked_outcome = coordinator
        .on_workstation_locked()
        .expect("active gate must be locked out");
    assert_eq!(locked_outcome.state, ApprovalState::LockedOut);
    assert_eq!(rx2.await.unwrap().state, ApprovalState::LockedOut);
    assert!(
        !coordinator.is_always_allowed(&cache_key.0, &cache_key.1),
        "AlwaysAllow cache must be cleared on Windows workstation lock"
    );
}

#[tokio::test]
async fn mcp_manager_disabled_by_default_and_transport_security_helpers_work_together() {
    let ws = TempWorkspace::new("mcp-security");
    let paths = StoragePaths::in_directory(ws.path());
    let db = Arc::new(Mutex::new(
        LocalDatabase::open(&ws.path().join("luixiang.db")).unwrap(),
    ));
    let (outbound_tx, _rx) = broadcast::channel::<String>(8);
    let events: Arc<dyn RuntimeEventSink> = Arc::new(RecordingSink::default());

    let deps = McpRuntimeDeps {
        config: Arc::new(StdRwLock::new(PersistedMcpServerConfig::default())),
        android_config: Arc::new(RwLock::new(PersistedAndroidBridgeConfig::default())),
        settings: Arc::new(Mutex::new(AppPersistedSettings::default())),
        paths,
        db,
        approval: Arc::new(ApprovalCoordinator::new()),
        stay_awake_active: Arc::new(AtomicBool::new(false)),
        prev_cpu: Arc::new(Mutex::new(None)),
        last_now_playing: Arc::new(RwLock::new(None)),
        events,
        android_outbound_tx: outbound_tx,
        active_clients: Arc::new(AtomicU32::new(0)),
        listening: Arc::new(AtomicBool::new(false)),
        plugins: Arc::new(Mutex::new(default_plugins())),
        water_total_ml: Arc::new(AtomicU32::new(0)),
        pipe_path_override: Some(r"\\.\pipe\luixiang-mcp-integ-disabled".to_string()),
    };

    let manager = McpServerManager::new(deps).expect("manager initializes");
    assert!(!manager.is_listening());
    assert_eq!(manager.active_clients(), 0);
    assert_eq!(manager.pipe_path(), r"\\.\pipe\luixiang-mcp-integ-disabled");

    // Verify SDDL and pipe path formatting invariants.
    assert_eq!(
        build_user_sid_sddl("S-1-5-21-100-200-300-1001"),
        "D:P(A;;GA;;;S-1-5-21-100-200-300-1001)"
    );
    assert!(default_user_pipe_path().starts_with(r"\\.\pipe\luixiang-mcp-"));

    // Verify bounded JSON-RPC line reader handles normal lines, oversized lines, and EOF.
    let mut reader = tokio::io::BufReader::new(&b"{\"jsonrpc\":\"2.0\"}\n"[..]);
    assert_eq!(
        read_bounded_line(&mut reader, 64).await.unwrap(),
        BoundedLineRead::Line("{\"jsonrpc\":\"2.0\"}\n".to_string())
    );
    assert_eq!(
        read_bounded_line(&mut reader, 64).await.unwrap(),
        BoundedLineRead::Eof
    );

    let mut oversized = tokio::io::BufReader::new(&b"0123456789abcdef\n"[..]);
    assert_eq!(
        read_bounded_line(&mut oversized, 8).await.unwrap(),
        BoundedLineRead::TooLong
    );
}
