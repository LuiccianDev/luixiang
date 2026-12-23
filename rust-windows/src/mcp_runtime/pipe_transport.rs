use super::*;

#[derive(Debug, PartialEq, Eq)]
pub enum BoundedLineRead {
    Eof,
    Line(String),
    TooLong,
}

/// Reads a single UTF-8 NDJSON line capped at `max_bytes`.
/// Stops immediately without unbounded draining when `max_bytes` is exceeded so callers
/// can return JSON-RPC `-32600` and close the stream safely.
pub async fn read_bounded_line<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    max_bytes: usize,
) -> std::io::Result<BoundedLineRead> {
    let mut buf: Vec<u8> = Vec::new();
    loop {
        let available = reader.fill_buf().await?;
        if available.is_empty() {
            if buf.is_empty() {
                return Ok(BoundedLineRead::Eof);
            }
            let s = String::from_utf8(buf)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            return Ok(BoundedLineRead::Line(s));
        }

        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            let chunk_len = pos + 1;
            if buf.len().saturating_add(chunk_len) > max_bytes {
                reader.consume(chunk_len);
                return Ok(BoundedLineRead::TooLong);
            }
            buf.extend_from_slice(&available[..chunk_len]);
            reader.consume(chunk_len);
            let s = String::from_utf8(buf)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            return Ok(BoundedLineRead::Line(s));
        }

        let avail_len = available.len();
        if buf.len().saturating_add(avail_len) > max_bytes {
            return Ok(BoundedLineRead::TooLong);
        }
        buf.extend_from_slice(available);
        reader.consume(avail_len);
    }
}

#[cfg(windows)]
struct OwnedSecurityDescriptor(windows::Win32::Security::PSECURITY_DESCRIPTOR);

#[cfg(windows)]
impl Drop for OwnedSecurityDescriptor {
    fn drop(&mut self) {
        use windows::Win32::Foundation::{LocalFree, HLOCAL};
        if !self.0 .0.is_null() {
            unsafe {
                let _ = LocalFree(HLOCAL(self.0 .0));
            }
        }
    }
}

#[cfg(windows)]
pub(super) fn create_secure_pipe_instance(
    pipe_path: &str,
    sddl: &str,
    first_instance: bool,
) -> Result<tokio::net::windows::named_pipe::NamedPipeServer, String> {
    use tokio::net::windows::named_pipe::{PipeMode, ServerOptions};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::BOOL;
    use windows::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};

    let wide_sddl: Vec<u16> = sddl.encode_utf16().chain(Some(0)).collect();
    let mut sd = PSECURITY_DESCRIPTOR::default();

    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut sd,
            None,
        )
        .map_err(|e| format!("ConvertStringSecurityDescriptorToSecurityDescriptorW failed: {e}"))?;
    }
    let _sd_guard = OwnedSecurityDescriptor(sd);

    let mut sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: sd.0,
        bInheritHandle: BOOL(0),
    };

    let mut opts = ServerOptions::new();
    opts.first_pipe_instance(first_instance)
        .access_inbound(true)
        .access_outbound(true)
        .pipe_mode(PipeMode::Byte)
        .reject_remote_clients(true)
        .in_buffer_size(65_536)
        .out_buffer_size(65_536);

    unsafe {
        opts.create_with_security_attributes_raw(pipe_path, &mut sa as *mut _ as *mut c_void)
            .map_err(|e| format!("Failed to create Windows Named Pipe {pipe_path}: {e}"))
    }
}

#[cfg(windows)]
pub(super) async fn run_pipe_accept_loop(
    mut server: tokio::net::windows::named_pipe::NamedPipeServer,
    pipe_path: String,
    sddl: String,
    deps: McpRuntimeDeps,
    sessions: Arc<Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>>,
    mut shutdown_rx: oneshot::Receiver<()>,
    session_shutdown_rx: watch::Receiver<bool>,
) {
    let session_semaphore = Arc::new(Semaphore::new(16));
    loop {
        tokio::select! {
            _ = &mut shutdown_rx => {
                break;
            }
            connect_res = server.connect() => {
                match connect_res {
                    Ok(()) => {
                        let connected = server;
                        match create_secure_pipe_instance(&pipe_path, &sddl, false) {
                            Ok(next_server) => {
                                server = next_server;
                            }
                            Err(_) => {
                                handle_pipe_client(
                                    connected,
                                    deps.clone(),
                                    Arc::clone(&sessions),
                                    session_shutdown_rx.clone(),
                                )
                                .await;
                                break;
                            }
                        }

                        // SEC-M5: Cap concurrent Named Pipe sessions to bound shared gate contention.
                        let Ok(session_permit) = session_semaphore.clone().try_acquire_owned() else {
                            drop(connected);
                            continue;
                        };
                        let deps_c = deps.clone();
                        let sessions_c = Arc::clone(&sessions);
                        let shutdown_c = session_shutdown_rx.clone();
                        tokio::spawn(async move {
                            let _session_permit = session_permit;
                            handle_pipe_client(connected, deps_c, sessions_c, shutdown_c).await;
                        });
                    }
                    Err(_) => {
                        break;
                    }
                }
            }
        }
    }

    deps.listening.store(false, Ordering::Release);
}

#[cfg(windows)]
struct SessionRegistrationGuard {
    session_id: u64,
    sessions: Arc<Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>>,
    active_clients: Arc<AtomicU32>,
}

#[cfg(windows)]
impl Drop for SessionRegistrationGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.sessions.lock() {
            guard.remove(&self.session_id);
        }
        self.active_clients.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(windows)]
#[derive(Debug, Clone)]
pub(super) struct SessionClientInfo {
    pub(super) client_name: String,
    pub(super) client_id: String,
    pub(super) peer: PeerProcessInfo,
}

#[cfg(windows)]
async fn handle_pipe_client(
    pipe: tokio::net::windows::named_pipe::NamedPipeServer,
    deps: McpRuntimeDeps,
    sessions: Arc<Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>>,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    use std::os::windows::io::AsRawHandle;

    let peer = inspect_pipe_peer(pipe.as_raw_handle() as isize);
    let default_name = peer
        .client_executable
        .rsplit(['\\', '/'])
        .next()
        .filter(|s| !s.is_empty())
        .map(|s| s.strip_suffix(".exe").unwrap_or(s).to_string())
        .unwrap_or_else(|| "mcp-client".to_string());

    let client_info = Arc::new(RwLock::new(SessionClientInfo {
        client_name: default_name.clone(),
        client_id: default_name,
        peer,
    }));

    let session_id = SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
    let (out_tx, mut out_rx) = mpsc::unbounded_channel::<String>();

    if let Ok(mut guard) = sessions.lock() {
        guard.insert(session_id, out_tx.clone());
    }
    deps.active_clients.fetch_add(1, Ordering::AcqRel);
    let _reg_guard = SessionRegistrationGuard {
        session_id,
        sessions: Arc::clone(&sessions),
        active_clients: Arc::clone(&deps.active_clients),
    };

    let (read_half, mut write_half) = tokio::io::split(pipe);
    let mut reader = BufReader::new(read_half);
    let mut writer_shutdown = shutdown_rx.clone();

    let writer_task = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = writer_shutdown.changed() => {
                    if *writer_shutdown.borrow() {
                        break;
                    }
                }
                maybe_line = out_rx.recv() => {
                    let Some(line) = maybe_line else {
                        break;
                    };
                    if write_half.write_all(line.as_bytes()).await.is_err() {
                        break;
                    }
                    if !line.ends_with('\n') && write_half.write_all(b"\n").await.is_err() {
                        break;
                    }
                    if write_half.flush().await.is_err() {
                        break;
                    }
                }
            }
        }
    });

    let (disconnect_tx, disconnect_rx) = watch::channel(false);
    let mut server_shut_forward = shutdown_rx.clone();
    let disconnect_tx_fwd = disconnect_tx.clone();
    let shutdown_forward_task = tokio::spawn(async move {
        if *server_shut_forward.borrow() {
            let _ = disconnect_tx_fwd.send(true);
            return;
        }
        while server_shut_forward.changed().await.is_ok() {
            if *server_shut_forward.borrow() {
                let _ = disconnect_tx_fwd.send(true);
                break;
            }
        }
    });

    let inflight_semaphore = Arc::new(Semaphore::new(MAX_INFLIGHT_RPC_PER_SESSION));
    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    break;
                }
            }
            read_res = read_bounded_line(&mut reader, MAX_JSONRPC_LINE_BYTES) => {
                match read_res {
                    Ok(BoundedLineRead::Eof) | Err(_) => break,
                    Ok(BoundedLineRead::TooLong) => {
                        let resp = jsonrpc_error(
                            None,
                            -32600,
                            "Invalid Request: JSON-RPC line exceeds 1 MiB limit",
                        );
                        let _ = out_tx.send(resp);
                        break;
                    }
                    Ok(BoundedLineRead::Line(line_buf)) => {
                        let trimmed = line_buf.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        match serde_json::from_str::<JsonRpcRequest>(trimmed) {
                            Ok(req) => {
                                if req.method == "initialize" || req.method == "notifications/initialized" || req.method == "ping" || req.method == "tools/list" {
                                    if let Some(resp) = handle_fast_rpc(&deps, &client_info, req).await {
                                        let _ = out_tx.send(resp);
                                    }
                                } else {
                                    let Ok(permit) = inflight_semaphore.clone().try_acquire_owned() else {
                                        if req.id.is_some() {
                                            let resp = jsonrpc_error(
                                                req.id,
                                                -32029,
                                                "Too many concurrent MCP requests for this session",
                                            );
                                            let _ = out_tx.send(resp);
                                        }
                                        continue;
                                    };
                                    let deps_c = deps.clone();
                                    let info_c = Arc::clone(&client_info);
                                    let tx_c = out_tx.clone();
                                    // SEC-M5: Pass per-session disconnect signal so orphaned RPC tasks cancel immediately.
                                    let shut_c = disconnect_rx.clone();
                                    tokio::spawn(async move {
                                        let _permit = permit;
                                        if let Some(resp) = handle_async_rpc(&deps_c, &info_c, req, shut_c).await {
                                            let _ = tx_c.send(resp);
                                        }
                                    });
                                }
                            }
                            Err(err) => {
                                let resp = jsonrpc_error(None, -32700, &format!("Parse error: {err}"));
                                let _ = out_tx.send(resp);
                            }
                        }
                    }
                }
            }
        }
    }

    let _ = disconnect_tx.send(true);
    shutdown_forward_task.abort();
    drop(out_tx);
    let _ = tokio::time::timeout(Duration::from_millis(200), writer_task).await;
}
