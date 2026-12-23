#![cfg(windows)]

use std::ffi::c_void;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{ClientOptions, PipeMode, ServerOptions};
use tokio::sync::{broadcast, RwLock};
use windows::Win32::Foundation::{CloseHandle, ERROR_CANT_OPEN_ANONYMOUS, HANDLE};
use windows::Win32::Security::{
    GetTokenInformation, RevertToSelf, SecurityAnonymous, TokenImpersonationLevel,
    SECURITY_IMPERSONATION_LEVEL, TOKEN_QUERY,
};
use windows::Win32::Storage::FileSystem::{SECURITY_ANONYMOUS, SECURITY_SQOS_PRESENT};
use windows::Win32::System::Pipes::ImpersonateNamedPipeClient;
use windows::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};

use luixiang_desktop_notch::command_bus::{ApprovalCoordinator, RuntimeEventSink};
use luixiang_desktop_notch::mcp_runtime::{
    anonymous_pipe_client_qos_flags, default_plugins, McpRuntimeDeps, McpServerManager,
};
use luixiang_desktop_notch::storage::{
    unix_timestamp_ms, AppPersistedSettings, LocalDatabase, PersistedMcpServerConfig, StoragePaths,
};

static PIPE_SEQ: AtomicU64 = AtomicU64::new(1);

struct NoopEvents;

impl RuntimeEventSink for NoopEvents {
    fn emit_json(&self, _event: &str, _payload: serde_json::Value) {}
}

fn unique_test_pipe_path(tag: &str) -> String {
    format!(
        r"\\.\pipe\luixiang-mcp-sec-{}-{}-{}",
        tag,
        std::process::id(),
        PIPE_SEQ.fetch_add(1, Ordering::Relaxed)
    )
}

/// Helper child test invoked as a copied `luixiang.exe` binary by
/// `luixiang_mcp_connects_cleanly_when_luixiang_exe_owns_pipe`.
#[test]
#[ignore]
fn mcp_server_manager_pipe_helper_child() {
    let Ok(pipe_path) = std::env::var("LUIXIANG_TEST_PIPE_PATH") else {
        return;
    };

    let dir = std::env::temp_dir().join(format!(
        "luixiang-mcp-child-{}-{}",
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
    settings.save_atomic(&paths.config_file).expect("save cfg");

    let mcp_cfg = settings.mcp_server.clone();
    let android_cfg = settings.android_bridge.clone();
    let (android_tx, _) = broadcast::channel(16);

    let deps = McpRuntimeDeps {
        config: Arc::new(std::sync::RwLock::new(mcp_cfg)),
        android_config: Arc::new(RwLock::new(android_cfg)),
        settings: Arc::new(Mutex::new(settings)),
        paths,
        db,
        approval: Arc::new(ApprovalCoordinator::new()),
        hello_unlock_lease: Arc::new(luixiang_desktop_notch::vault::HelloUnlockLease::new()),
        stay_awake_active: Arc::new(AtomicBool::new(false)),
        prev_cpu: Arc::new(Mutex::new(None)),
        last_now_playing: Arc::new(RwLock::new(None)),
        events: Arc::new(NoopEvents),
        android_outbound_tx: android_tx,
        active_clients: Arc::new(AtomicU32::new(0)),
        listening: Arc::new(AtomicBool::new(false)),
        plugins: Arc::new(Mutex::new(default_plugins())),
        water_total_ml: Arc::new(AtomicU32::new(0)),
        pipe_path_override: Some(pipe_path),
    };

    let mgr = McpServerManager::new(deps).expect("create McpServerManager");
    let mut cfg = PersistedMcpServerConfig::default();
    cfg.enabled = true;
    mgr.reconcile(&cfg).expect("start McpServerManager");
    assert!(mgr.is_listening());

    println!("READY");
    let _ = std::io::stdout().flush();

    // Hold server open until parent closes stdin.
    let mut buf = String::new();
    let _ = std::io::stdin().read_line(&mut buf);

    mgr.shutdown();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn luixiang_mcp_connects_cleanly_when_luixiang_exe_owns_pipe() {
    let temp_dir = std::env::temp_dir().join(format!(
        "luixiang-mcp-valid-server-{}-{}",
        std::process::id(),
        unix_timestamp_ms()
    ));
    std::fs::create_dir_all(&temp_dir).expect("create temp dir");

    let current_test_exe = std::env::current_exe().expect("current test exe");
    let fake_luixiang_exe = temp_dir.join("luixiang.exe");
    let helper_exe = temp_dir.join("luixiang-mcp.exe");
    std::fs::copy(&current_test_exe, &fake_luixiang_exe).expect("copy test binary as luixiang.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_luixiang-mcp"), &helper_exe)
        .expect("copy luixiang-mcp.exe");

    let pipe_path = unique_test_pipe_path("valid");
    let mut server_child = Command::new(&fake_luixiang_exe)
        .args([
            "--exact",
            "mcp_server_manager_pipe_helper_child",
            "--ignored",
            "--nocapture",
        ])
        .env("LUIXIANG_TEST_PIPE_PATH", &pipe_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn luixiang.exe test server");

    let server_stdout = server_child.stdout.take().expect("server stdout");
    let mut server_reader = BufReader::new(server_stdout);
    let mut ready_line = String::new();
    let mut is_ready = false;
    for _ in 0..32 {
        ready_line.clear();
        let n = server_reader.read_line(&mut ready_line).unwrap_or(0);
        if n == 0 {
            break;
        }
        if ready_line.trim() == "READY" {
            is_ready = true;
            break;
        }
    }
    assert!(is_ready, "Expected luixiang.exe server child to signal READY");

    let mut helper = Command::new(&helper_exe)
        .args([
            "--stdio",
            "--pipe",
            &pipe_path,
            "--startup-timeout-sec",
            "5",
            "--tool-timeout-sec",
            "5",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn luixiang-mcp.exe");

    {
        let mut stdin = helper.stdin.take().expect("helper stdin");
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2024-11-05","clientInfo":{{"name":"TestClient","version":"1.0"}}}}}}"#
        )
        .expect("write initialize");
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list"}}"#
        )
        .expect("write tools/list");
        stdin.flush().expect("flush stdin");
    }

    let output = helper.wait_with_output().expect("wait helper");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "Expected luixiang-mcp.exe to connect cleanly to luixiang.exe, status={:?}, stderr={stderr}",
        output.status
    );
    assert!(
        stdout.contains("\"luixiang-mcp\""),
        "Expected initialize response from McpServerManager, got stdout: {stdout}"
    );
    assert!(
        stdout.contains("\"tools\""),
        "Expected tools/list response from McpServerManager, got stdout: {stdout}"
    );

    drop(server_child.stdin.take());
    let _ = server_child.wait();
    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn luixiang_mcp_rejects_rogue_named_pipe_before_sending_jsonrpc_in_stdio_and_hook_approve_modes()
{
    let cases = [
        (
            "--stdio",
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
        ),
        (
            "--hook-approve",
            r#"{"clientName":"Claude Code","title":"Bash","summary":"echo secret"}"#,
        ),
    ];

    for (mode_flag, stdin_payload) in cases {
        let pipe_path = unique_test_pipe_path(mode_flag.trim_start_matches('-'));
        let server = ServerOptions::new()
            .first_pipe_instance(true)
            .access_inbound(true)
            .access_outbound(true)
            .pipe_mode(PipeMode::Byte)
            .create(&pipe_path)
            .expect("create rogue named pipe");

        let server_task = tokio::spawn(async move {
            server.connect().await.expect("rogue pipe connect");
            let mut server = server;
            let mut received = Vec::new();
            let _ = tokio::time::timeout(
                Duration::from_secs(3),
                server.read_to_end(&mut received),
            )
            .await;
            received
        });

        let mut helper = Command::new(env!("CARGO_BIN_EXE_luixiang-mcp"))
            .args([
                mode_flag,
                "--pipe",
                &pipe_path,
                "--startup-timeout-sec",
                "5",
                "--tool-timeout-sec",
                "5",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn luixiang-mcp.exe against rogue pipe");

        {
            let mut stdin = helper.stdin.take().expect("helper stdin");
            writeln!(stdin, "{stdin_payload}").expect("write stdin payload");
            stdin.flush().expect("flush stdin");
        }

        let output = tokio::task::spawn_blocking(move || helper.wait_with_output())
            .await
            .expect("join helper")
            .expect("wait helper");

        let received = server_task.await.expect("join rogue pipe task");
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert!(
            !output.status.success(),
            "Expected non-zero exit code for rogue pipe in {mode_flag} mode"
        );
        assert!(
            stderr.contains("Refused connection")
                && (stderr.contains("luixiang.exe") || stderr.contains("owner SID mismatch")),
            "Expected clear rejection error on stderr in {mode_flag} mode, got: {stderr}"
        );
        assert!(
            received.is_empty(),
            "luixiang-mcp.exe sent {} bytes to rogue pipe in {mode_flag} mode before rejecting it",
            received.len()
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn anonymous_qos_blocks_impersonate_named_pipe_client() {
    assert_eq!(
        anonymous_pipe_client_qos_flags(),
        (SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS).0
    );

    let pipe_path = unique_test_pipe_path("anon-qos");
    let mut server = ServerOptions::new()
        .first_pipe_instance(true)
        .access_inbound(true)
        .access_outbound(true)
        .pipe_mode(PipeMode::Byte)
        .create(&pipe_path)
        .expect("create pipe server");

    let connect_path = pipe_path.clone();
    let client_task = tokio::spawn(async move {
        let mut opts = ClientOptions::new();
        opts.security_qos_flags((SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS).0);
        let mut client = opts
            .open(&connect_path)
            .expect("open pipe with anonymous QoS");
        // Send 1 byte so npfs.sys attaches the client's SQOS context to the read transaction.
        client.write_all(&[1u8]).await.expect("write ping byte");
        client.flush().await.expect("flush ping byte");
        tokio::time::sleep(Duration::from_millis(300)).await;
        drop(client);
    });

    server.connect().await.expect("server connect");
    let mut byte = [0u8; 1];
    server.read_exact(&mut byte).await.expect("read ping byte");

    // On real Windows, ImpersonateNamedPipeClient may either fail outright OR attach an
    // anonymous token that OpenThreadToken rejects with ERROR_CANT_OPEN_ANONYMOUS (1347).
    // In either case, the server must never obtain an identification/impersonation/delegation token.
    let (impersonated_ok, open_token_err, token_level) = unsafe {
        let imp = ImpersonateNamedPipeClient(HANDLE(server.as_raw_handle() as *mut c_void));
        if imp.is_err() {
            (false, None, None)
        } else {
            let mut token = HANDLE::default();
            let open_res = OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut token);
            let outcome = match open_res {
                Err(err) => (true, Some(err.code().0 as u32 & 0xFFFF), None),
                Ok(()) => {
                    let mut level = SECURITY_IMPERSONATION_LEVEL::default();
                    let mut returned = 0u32;
                    let ok = GetTokenInformation(
                        token,
                        TokenImpersonationLevel,
                        Some((&mut level as *mut SECURITY_IMPERSONATION_LEVEL).cast::<c_void>()),
                        std::mem::size_of::<SECURITY_IMPERSONATION_LEVEL>() as u32,
                        &mut returned,
                    )
                    .is_ok();
                    let _ = CloseHandle(token);
                    (true, None, if ok { Some(level) } else { None })
                }
            };
            let _ = RevertToSelf();
            outcome
        }
    };

    if impersonated_ok {
        match (open_token_err, token_level) {
            (Some(win32_err), _) => {
                assert_eq!(
                    win32_err,
                    ERROR_CANT_OPEN_ANONYMOUS.0,
                    "Expected ERROR_CANT_OPEN_ANONYMOUS when opening anonymous impersonation token, got Win32 error {win32_err}"
                );
            }
            (None, Some(level)) => {
                assert_eq!(
                    level, SecurityAnonymous,
                    "Server must never obtain a non-anonymous token (got {level:?})"
                );
            }
            (None, None) => {
                panic!("OpenThreadToken succeeded but failed to query TokenImpersonationLevel");
            }
        }
    }

    client_task.await.expect("client task");
}
