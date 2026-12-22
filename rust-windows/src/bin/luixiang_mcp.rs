//! Lightweight Local MCP stdio & Hook CLI Relay (`luixiang-mcp.exe`)
//!
//! Modes:
//! - `--stdio` (default): JSON-RPC 2.0 NDJSON bidirectional relay between `stdin`/`stdout`
//!   and `\\.\pipe\luixiang-mcp-<USER_SID>` (30s connect timeout, 180s in-flight tool timeout,
//!   immediate stdout flush for live `notifications/tools/list_changed`).
//! - `--hook-approve`: Reads one hook approval JSON payload from `stdin`, submits `hook/approve`
//!   over the Named Pipe (180s read timeout), and writes the decision JSON to `stdout`.

use std::collections::HashMap;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::json;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};

use luixiang_desktop_notch::mcp_runtime::{
    default_user_pipe_path, read_bounded_line, BoundedLineRead, MAX_JSONRPC_LINE_BYTES,
};
use luixiang_desktop_notch::mcp_server::{MCP_STARTUP_TIMEOUT_SECS, MCP_TOOL_TIMEOUT_SECS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliMode {
    Stdio,
    HookApprove,
    Help,
}

struct CliArgs {
    mode: CliMode,
    pipe_path: String,
    startup_timeout: Duration,
    tool_timeout: Duration,
}

fn parse_args_from<I>(args: I) -> Result<CliArgs, String>
where
    I: IntoIterator<Item = String>,
{
    let mut mode = CliMode::Stdio;
    let mut pipe_path = default_user_pipe_path();
    let mut startup_secs = MCP_STARTUP_TIMEOUT_SECS as u64;
    let mut tool_secs = MCP_TOOL_TIMEOUT_SECS as u64;

    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--stdio" => mode = CliMode::Stdio,
            "--hook-approve" => mode = CliMode::HookApprove,
            "--help" | "-h" => mode = CliMode::Help,
            "--pipe" => {
                pipe_path = iter
                    .next()
                    .ok_or_else(|| "Missing path value after --pipe".to_string())?;
            }
            "--startup-timeout-sec" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "Missing seconds after --startup-timeout-sec".to_string())?;
                startup_secs = raw
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --startup-timeout-sec: {raw}"))?
                    .max(1);
            }
            "--tool-timeout-sec" => {
                let raw = iter
                    .next()
                    .ok_or_else(|| "Missing seconds after --tool-timeout-sec".to_string())?;
                tool_secs = raw
                    .parse::<u64>()
                    .map_err(|_| format!("Invalid --tool-timeout-sec: {raw}"))?
                    .max(1);
            }
            other => return Err(format!("Unknown argument: {other}")),
        }
    }

    Ok(CliArgs {
        mode,
        pipe_path,
        startup_timeout: Duration::from_secs(startup_secs),
        tool_timeout: Duration::from_secs(tool_secs),
    })
}

fn parse_args() -> Result<CliArgs, String> {
    parse_args_from(std::env::args().skip(1))
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("luixiang-mcp: {e}");
            return ExitCode::from(2);
        }
    };

    if args.mode == CliMode::Help {
        eprintln!("Usage: luixiang-mcp.exe [--stdio | --hook-approve] [--pipe <named_pipe>]");
        return ExitCode::SUCCESS;
    }

    #[cfg(windows)]
    {
        match args.mode {
            CliMode::Stdio => run_stdio_relay(&args).await,
            CliMode::HookApprove => run_hook_approve(&args).await,
            CliMode::Help => ExitCode::SUCCESS,
        }
    }

    #[cfg(not(windows))]
    {
        let _ = args;
        eprintln!("luixiang-mcp: Windows Named Pipes are only supported on Windows");
        ExitCode::from(1)
    }
}

#[cfg(windows)]
async fn connect_named_pipe_with_retry(
    pipe_path: &str,
    timeout: Duration,
) -> Result<tokio::net::windows::named_pipe::NamedPipeClient, String> {
    use std::os::windows::io::AsRawHandle;
    use tokio::net::windows::named_pipe::ClientOptions;
    use windows::Win32::Storage::FileSystem::{SECURITY_ANONYMOUS, SECURITY_SQOS_PRESENT};

    use luixiang_desktop_notch::mcp_runtime::verify_pipe_server_identity;

    const ERROR_FILE_NOT_FOUND_CODE: i32 = 2;
    const ERROR_PIPE_BUSY_CODE: i32 = 231;

    let mut options = ClientOptions::new();
    options.security_qos_flags((SECURITY_SQOS_PRESENT | SECURITY_ANONYMOUS).0);

    let deadline = Instant::now() + timeout;
    loop {
        match options.open(pipe_path) {
            Ok(client) => {
                if let Err(reason) = verify_pipe_server_identity(client.as_raw_handle() as isize) {
                    drop(client);
                    return Err(format!(
                        "Refused connection to Luixiang MCP Named Pipe ({pipe_path}): {reason}"
                    ));
                }
                return Ok(client);
            }
            Err(err) => {
                let raw = err.raw_os_error();
                let retryable = raw == Some(ERROR_PIPE_BUSY_CODE)
                    || raw == Some(ERROR_FILE_NOT_FOUND_CODE)
                    || err.kind() == std::io::ErrorKind::NotFound
                    || err.kind() == std::io::ErrorKind::WouldBlock;

                if !retryable || Instant::now() >= deadline {
                    return Err(format!(
                        "Unable to connect to Luixiang MCP Named Pipe ({pipe_path}): {err}"
                    ));
                }

                let sleep_ms = if raw == Some(ERROR_PIPE_BUSY_CODE) {
                    25
                } else {
                    100
                };
                tokio::time::sleep(Duration::from_millis(sleep_ms)).await;
            }
        }
    }
}

#[cfg(windows)]
async fn run_stdio_relay(args: &CliArgs) -> ExitCode {
    let pipe = match connect_named_pipe_with_retry(&args.pipe_path, args.startup_timeout).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("luixiang-mcp: {e}");
            return ExitCode::from(1);
        }
    };

    let (pipe_read, pipe_write) = tokio::io::split(pipe);
    relay_stdio_streams(
        tokio::io::stdin(),
        tokio::io::stdout(),
        pipe_read,
        pipe_write,
        args.tool_timeout,
    )
    .await;
    ExitCode::SUCCESS
}

async fn relay_stdio_streams<SI, SO, PR, PW>(
    stdin_in: SI,
    mut stdout_out: SO,
    pipe_read: PR,
    mut pipe_write: PW,
    tool_timeout: Duration,
) where
    SI: AsyncRead + Unpin + Send + 'static,
    SO: AsyncWrite + Unpin + Send + 'static,
    PR: AsyncRead + Unpin + Send + 'static,
    PW: AsyncWrite + Unpin + Send + 'static,
{
    let mut pipe_reader = BufReader::new(pipe_read);
    let mut stdin_reader = BufReader::new(stdin_in);
    let (stdout_tx, mut stdout_rx) = tokio::sync::mpsc::unbounded_channel::<String>();

    let pending_requests: Arc<Mutex<HashMap<String, (serde_json::Value, Instant)>>> =
        Arc::new(Mutex::new(HashMap::new()));

    // Dedicated stdout writer ensures immediate flush for responses and `list_changed` notifications.
    let stdout_task = tokio::spawn(async move {
        while let Some(line) = stdout_rx.recv().await {
            if stdout_out.write_all(line.as_bytes()).await.is_err() {
                break;
            }
            if !line.ends_with('\n') && stdout_out.write_all(b"\n").await.is_err() {
                break;
            }
            if stdout_out.flush().await.is_err() {
                break;
            }
        }
    });

    let pending_pipe = Arc::clone(&pending_requests);
    let out_tx_pipe = stdout_tx.clone();
    let pipe_to_stdout = tokio::spawn(async move {
        loop {
            match read_bounded_line(&mut pipe_reader, MAX_JSONRPC_LINE_BYTES).await {
                Ok(BoundedLineRead::Eof) | Err(_) => break,
                Ok(BoundedLineRead::TooLong) => {
                    let err_msg = serde_json::to_string(&json!({
                        "jsonrpc": "2.0",
                        "id": serde_json::Value::Null,
                        "error": {
                            "code": -32600,
                            "message": "Invalid Request: pipe response exceeds 1 MiB limit"
                        }
                    }))
                    .unwrap_or_default();
                    let _ = out_tx_pipe.send(err_msg);
                    break;
                }
                Ok(BoundedLineRead::Line(line)) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
                        if let Some(id_val) = val.get("id").filter(|v| !v.is_null()) {
                            let key = id_val.to_string();
                            if let Ok(mut guard) = pending_pipe.lock() {
                                guard.remove(&key);
                            }
                        }
                    }
                    if out_tx_pipe.send(trimmed.to_string()).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let pending_timeout = Arc::clone(&pending_requests);
    let out_tx_timeout = stdout_tx.clone();
    let timeout_watcher = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            let now = Instant::now();
            let expired: Vec<(String, serde_json::Value)> = {
                let Ok(mut guard) = pending_timeout.lock() else {
                    break;
                };
                let keys: Vec<String> = guard
                    .iter()
                    .filter_map(|(k, (_, started))| {
                        if now.duration_since(*started) >= tool_timeout {
                            Some(k.clone())
                        } else {
                            None
                        }
                    })
                    .collect();
                keys.into_iter()
                    .filter_map(|k| guard.remove(&k).map(|(id_val, _)| (k, id_val)))
                    .collect()
            };

            for (_, id_val) in expired {
                let msg = serde_json::to_string(&json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "error": {
                        "code": -32001,
                        "message": format!("MCP tool request timed out after {}s", tool_timeout.as_secs())
                    }
                }))
                .unwrap_or_default();
                if out_tx_timeout.send(msg).is_err() {
                    return;
                }
            }
        }
    });

    let pending_stdin = Arc::clone(&pending_requests);
    let out_tx_stdin = stdout_tx.clone();
    let stdin_to_pipe = tokio::spawn(async move {
        loop {
            match read_bounded_line(&mut stdin_reader, MAX_JSONRPC_LINE_BYTES).await {
                Ok(BoundedLineRead::Eof) | Err(_) => break,
                Ok(BoundedLineRead::TooLong) => {
                    let err_msg = serde_json::to_string(&json!({
                        "jsonrpc": "2.0",
                        "id": serde_json::Value::Null,
                        "error": {
                            "code": -32600,
                            "message": "Invalid Request: stdin JSON-RPC line exceeds 1 MiB limit"
                        }
                    }))
                    .unwrap_or_default();
                    let _ = out_tx_stdin.send(err_msg);
                    break;
                }
                Ok(BoundedLineRead::Line(line)) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
                        if val.get("method").is_some() {
                            if let Some(id_val) = val.get("id").filter(|v| !v.is_null()) {
                                if let Ok(mut guard) = pending_stdin.lock() {
                                    guard.insert(
                                        id_val.to_string(),
                                        (id_val.clone(), Instant::now()),
                                    );
                                }
                            }
                        }
                    }
                    if pipe_write.write_all(trimmed.as_bytes()).await.is_err() {
                        break;
                    }
                    if pipe_write.write_all(b"\n").await.is_err() {
                        break;
                    }
                    if pipe_write.flush().await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    tokio::select! {
        _ = stdin_to_pipe => {}
        _ = pipe_to_stdout => {}
    }

    timeout_watcher.abort();
    drop(stdout_tx);
    let _ = tokio::time::timeout(Duration::from_millis(250), stdout_task).await;
}

#[cfg(windows)]
async fn run_hook_approve(args: &CliArgs) -> ExitCode {
    let mut raw_input = String::new();
    let mut limited = tokio::io::stdin().take(1_048_576);
    if let Err(e) = limited.read_to_string(&mut raw_input).await {
        eprintln!("luixiang-mcp: failed to read stdin for --hook-approve: {e}");
        return ExitCode::from(1);
    }

    let params: serde_json::Value = if raw_input.trim().is_empty() {
        json!({})
    } else {
        match serde_json::from_str(raw_input.trim()) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("luixiang-mcp: invalid JSON on stdin: {e}");
                return ExitCode::from(2);
            }
        }
    };

    let pipe = match connect_named_pipe_with_retry(&args.pipe_path, args.startup_timeout).await {
        Ok(p) => p,
        Err(e) => {
            eprintln!("luixiang-mcp: {e}");
            return ExitCode::from(1);
        }
    };

    let (pipe_read, pipe_write) = tokio::io::split(pipe);
    let out_payload = match submit_hook_approve_streams(
        pipe_read,
        pipe_write,
        params,
        args.tool_timeout,
    )
    .await
    {
        Ok(val) => val,
        Err(e) => {
            eprintln!("luixiang-mcp: {e}");
            return ExitCode::from(1);
        }
    };

    let mut stdout = tokio::io::stdout();
    let line = format!(
        "{}\n",
        serde_json::to_string(&out_payload).unwrap_or_else(|_| "{}".to_string())
    );
    let _ = stdout.write_all(line.as_bytes()).await;
    let _ = stdout.flush().await;
    ExitCode::SUCCESS
}

async fn submit_hook_approve_streams<PR, PW>(
    pipe_read: PR,
    mut pipe_write: PW,
    params: serde_json::Value,
    tool_timeout: Duration,
) -> Result<serde_json::Value, String>
where
    PR: AsyncRead + Unpin,
    PW: AsyncWrite + Unpin,
{
    let mut pipe_reader = BufReader::new(pipe_read);
    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "hook/approve",
        "params": params,
    });
    let serialized = serde_json::to_string(&req).unwrap_or_default();
    if pipe_write.write_all(serialized.as_bytes()).await.is_err()
        || pipe_write.write_all(b"\n").await.is_err()
        || pipe_write.flush().await.is_err()
    {
        return Err("failed writing hook/approve request to Named Pipe".to_string());
    }

    let read_res = tokio::time::timeout(tool_timeout, async {
        loop {
            match read_bounded_line(&mut pipe_reader, MAX_JSONRPC_LINE_BYTES).await? {
                BoundedLineRead::Eof => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "pipe closed before hook/approve response",
                    ));
                }
                BoundedLineRead::TooLong => {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "hook/approve response exceeded 1 MiB limit",
                    ));
                }
                BoundedLineRead::Line(resp_line) => {
                    let trimmed = resp_line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(trimmed) {
                        if v.get("id").is_some() {
                            return Ok(v);
                        }
                    }
                }
            }
        }
    })
    .await;

    match read_res {
        Ok(Ok(rpc_resp)) => {
            if let Some(res) = rpc_resp.get("result") {
                Ok(res.clone())
            } else {
                let err_msg = rpc_resp
                    .get("error")
                    .and_then(|e| e.get("message"))
                    .and_then(|m| m.as_str())
                    .unwrap_or("Hook approval denied");
                Ok(json!({
                    "decision": "deny",
                    "choiceLabel": serde_json::Value::Null,
                    "resolution": "denied",
                    "reason": err_msg,
                }))
            }
        }
        Ok(Err(e)) => Err(format!("pipe read error during hook/approve: {e}")),
        Err(_) => Ok(json!({
            "decision": "deny",
            "choiceLabel": serde_json::Value::Null,
            "resolution": "expired",
            "reason": "Hook approval timed out",
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncBufReadExt;

    #[test]
    fn cli_parses_stdio_and_hook_approve_modes() {
        let def = parse_args_from(Vec::<String>::new()).expect("default stdio");
        assert_eq!(def.mode, CliMode::Stdio);
        assert_eq!(def.startup_timeout, Duration::from_secs(30));
        assert_eq!(def.tool_timeout, Duration::from_secs(180));

        let hook = parse_args_from(["--hook-approve".to_string()]).expect("hook mode");
        assert_eq!(hook.mode, CliMode::HookApprove);

        assert!(parse_args_from(["--bogus".to_string()]).is_err());
    }

    #[tokio::test]
    async fn stdio_relay_forwards_ndjson_and_enforces_in_flight_timeout() {
        let (stdin_client, mut stdin_feeder) = tokio::io::duplex(4096);
        let (stdout_reader, stdout_server) = tokio::io::duplex(4096);
        let (pipe_server, pipe_client) = tokio::io::duplex(4096);

        let (pipe_r, pipe_w) = tokio::io::split(pipe_client);
        let relay = tokio::spawn(relay_stdio_streams(
            stdin_client,
            stdout_server,
            pipe_r,
            pipe_w,
            Duration::from_secs(1),
        ));

        let (mut srv_r, mut srv_w) = tokio::io::split(pipe_server);
        let mut srv_lines = BufReader::new(&mut srv_r);
        let mut out_lines = BufReader::new(stdout_reader);

        // Request 1 gets an immediate reply from the pipe server
        stdin_feeder
            .write_all(br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#)
            .await
            .unwrap();
        stdin_feeder.write_all(b"\n").await.unwrap();
        stdin_feeder.flush().await.unwrap();

        let mut req1 = String::new();
        srv_lines.read_line(&mut req1).await.unwrap();
        assert!(req1.contains("\"method\":\"ping\""));

        srv_w
            .write_all(br#"{"jsonrpc":"2.0","id":1,"result":{}}"#)
            .await
            .unwrap();
        srv_w.write_all(b"\n").await.unwrap();
        srv_w.flush().await.unwrap();

        let mut out1 = String::new();
        out_lines.read_line(&mut out1).await.unwrap();
        assert!(out1.contains("\"id\":1"));

        // Server-pushed notification is flushed immediately without pending request
        srv_w
            .write_all(br#"{"jsonrpc":"2.0","method":"notifications/tools/list_changed"}"#)
            .await
            .unwrap();
        srv_w.write_all(b"\n").await.unwrap();
        srv_w.flush().await.unwrap();

        let mut notif = String::new();
        out_lines.read_line(&mut notif).await.unwrap();
        assert!(notif.contains("notifications/tools/list_changed"));

        // Request 2 receives no pipe response -> helper synthesizes timeout after 1s
        stdin_feeder
            .write_all(br#"{"jsonrpc":"2.0","id":2,"method":"tools/call"}"#)
            .await
            .unwrap();
        stdin_feeder.write_all(b"\n").await.unwrap();
        stdin_feeder.flush().await.unwrap();

        let mut out2 = String::new();
        tokio::time::timeout(Duration::from_secs(4), out_lines.read_line(&mut out2))
            .await
            .expect("timeout response wait")
            .unwrap();
        assert!(out2.contains("\"id\":2") && out2.contains("-32001"));

        drop(stdin_feeder);
        let _ = tokio::time::timeout(Duration::from_secs(2), relay).await;
    }

    #[tokio::test]
    async fn hook_approve_submits_rpc_and_decodes_result() {
        let (pipe_server, pipe_client) = tokio::io::duplex(4096);
        let (pipe_r, pipe_w) = tokio::io::split(pipe_client);

        let server_task = tokio::spawn(async move {
            let (mut srv_r, mut srv_w) = tokio::io::split(pipe_server);
            let mut lines = BufReader::new(&mut srv_r);
            let mut req = String::new();
            lines.read_line(&mut req).await.unwrap();
            assert!(req.contains("\"method\":\"hook/approve\""));
            srv_w
                .write_all(br#"{"jsonrpc":"2.0","id":1,"result":{"decision":"allow","choiceLabel":null,"resolution":"allowed"}}"#)
                .await
                .unwrap();
            srv_w.write_all(b"\n").await.unwrap();
            srv_w.flush().await.unwrap();
        });

        let out = submit_hook_approve_streams(
            pipe_r,
            pipe_w,
            json!({ "clientName": "Claude Code", "title": "Bash" }),
            Duration::from_secs(5),
        )
        .await
        .expect("hook result");
        assert_eq!(out["decision"], "allow");
        assert_eq!(out["resolution"], "allowed");
        server_task.await.unwrap();
    }

    #[tokio::test]
    async fn relay_rejects_oversized_stdin_line_and_closes_without_forwarding() {
        let (mut stdin_feeder, stdin_in) = tokio::io::duplex(64 * 1024);
        let (stdout_out, stdout_collector) = tokio::io::duplex(16 * 1024);
        let (pipe_server, pipe_client) = tokio::io::duplex(16 * 1024);
        let (pipe_r, pipe_w) = tokio::io::split(pipe_client);
        let (mut srv_r, _srv_w) = tokio::io::split(pipe_server);

        let relay = tokio::spawn(async move {
            relay_stdio_streams(stdin_in, stdout_out, pipe_r, pipe_w, Duration::from_secs(5)).await;
        });

        let feeder_task = tokio::spawn(async move {
            let chunk = vec![b'x'; 64 * 1024];
            for _ in 0..18 {
                if stdin_feeder.write_all(&chunk).await.is_err() {
                    break;
                }
            }
        });

        let mut out_lines = BufReader::new(stdout_collector);
        let mut err_line = String::new();
        tokio::time::timeout(Duration::from_secs(5), out_lines.read_line(&mut err_line))
            .await
            .expect("error line wait")
            .unwrap();
        assert!(
            err_line.contains("-32600") && err_line.contains("1 MiB"),
            "Expected -32600 error on oversized stdin line, got: {err_line}"
        );

        let _ = tokio::time::timeout(Duration::from_secs(3), relay).await;
        feeder_task.abort();

        let mut forwarded = Vec::new();
        let _ = tokio::time::timeout(Duration::from_millis(200), srv_r.read_to_end(&mut forwarded))
            .await;
        assert!(
            forwarded.is_empty(),
            "Oversized stdin line must never be forwarded to Named Pipe"
        );
    }
}
