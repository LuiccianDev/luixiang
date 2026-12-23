use super::*;

#[derive(Clone)]
pub struct McpRuntimeDeps {
    pub config: Arc<std::sync::RwLock<PersistedMcpServerConfig>>,
    pub android_config: Arc<RwLock<PersistedAndroidBridgeConfig>>,
    pub settings: Arc<Mutex<AppPersistedSettings>>,
    pub paths: StoragePaths,
    pub db: Arc<Mutex<LocalDatabase>>,
    pub approval: Arc<ApprovalCoordinator>,
    pub hello_unlock_lease: Arc<crate::vault::HelloUnlockLease>,
    pub stay_awake_active: Arc<AtomicBool>,
    pub prev_cpu: Arc<Mutex<Option<CpuTimesSample>>>,
    pub last_now_playing: Arc<RwLock<Option<GsmtcNowPlayingDto>>>,
    pub events: Arc<dyn RuntimeEventSink>,
    pub android_outbound_tx: broadcast::Sender<String>,
    pub active_clients: Arc<AtomicU32>,
    pub listening: Arc<AtomicBool>,
    pub plugins: Arc<Mutex<Vec<McpPluginEntry>>>,
    pub water_total_ml: Arc<AtomicU32>,
    pub pipe_path_override: Option<String>,
}

impl McpRuntimeDeps {
    pub fn read_config(&self) -> PersistedMcpServerConfig {
        self.config
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn resolved_pipe_path(&self) -> String {
        self.pipe_path_override
            .clone()
            .unwrap_or_else(default_user_pipe_path)
    }

    pub(super) fn record_audit(&self, client: &str, action: &str, outcome: AuditOutcome) {
        if let Ok(db) = self.db.lock() {
            if let Ok(entry) = db.append_audit(CommandChannel::Mcp, client, action, outcome) {
                self.events
                    .emit_json("audit:entry_appended", json!({ "entry": entry }));
            }
        }
    }
}

struct RunningPipeServer {
    pipe_path: String,
    shutdown_tx: Option<oneshot::Sender<()>>,
    session_shutdown_tx: watch::Sender<bool>,
    handle: tokio::task::JoinHandle<()>,
}

struct ManagedRuntime(Option<tokio::runtime::Runtime>);

impl ManagedRuntime {
    fn uninitialized() -> Self {
        Self(None)
    }

    fn is_initialized(&self) -> bool {
        self.0.is_some()
    }

    fn get_or_init_handle(&mut self) -> Result<tokio::runtime::Handle, String> {
        if self.0.is_none() {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .map_err(|e| format!("Failed to initialize Tokio runtime for MCP: {e}"))?;
            self.0 = Some(runtime);
        }
        Ok(self.0.as_ref().expect("runtime alive").handle().clone())
    }
}

impl Drop for ManagedRuntime {
    fn drop(&mut self) {
        if let Some(rt) = self.0.take() {
            if tokio::runtime::Handle::try_current().is_ok() {
                rt.shutdown_background();
            } else {
                drop(rt);
            }
        }
    }
}

/// Idempotent lifecycle owner for the local Windows Named Pipe MCP server.
pub struct McpServerManager {
    runtime: Mutex<ManagedRuntime>,
    deps: McpRuntimeDeps,
    sessions: Arc<Mutex<HashMap<u64, mpsc::UnboundedSender<String>>>>,
    running: Mutex<Option<RunningPipeServer>>,
}

impl McpServerManager {
    pub fn new(deps: McpRuntimeDeps) -> Result<Self, String> {
        Ok(Self {
            runtime: Mutex::new(ManagedRuntime::uninitialized()),
            deps,
            sessions: Arc::new(Mutex::new(HashMap::new())),
            running: Mutex::new(None),
        })
    }

    pub fn is_runtime_initialized(&self) -> bool {
        self.runtime
            .lock()
            .map(|rt| rt.is_initialized())
            .unwrap_or(false)
    }

    #[cfg(windows)]
    fn get_or_init_runtime_handle(&self) -> Result<tokio::runtime::Handle, String> {
        let mut rt = self
            .runtime
            .lock()
            .map_err(|_| "McpServerManager runtime lock poisoned".to_string())?;
        rt.get_or_init_handle()
    }

    pub fn pipe_path(&self) -> String {
        self.deps.resolved_pipe_path()
    }

    pub fn is_listening(&self) -> bool {
        self.deps.listening.load(Ordering::Acquire)
    }

    pub fn active_clients(&self) -> u32 {
        self.deps.active_clients.load(Ordering::Acquire)
    }

    /// Reconciles the Named Pipe server with `cfg`:
    /// - `enabled == false`: shuts down listener + active pipe sessions (0 instances open).
    /// - `enabled == true`: creates the User-SID-DACL Named Pipe if not already listening;
    ///   if already running, notifies open sessions with `notifications/tools/list_changed`.
    pub fn reconcile(&self, cfg: &PersistedMcpServerConfig) -> Result<(), String> {
        let mut sanitized = cfg.clone();
        sanitized.permissions.enforce_invariants();

        if let Ok(mut w) = self.deps.config.write() {
            *w = sanitized.clone();
        }

        let mut guard = self
            .running
            .lock()
            .map_err(|_| "McpServerManager lock poisoned".to_string())?;

        if !sanitized.enabled {
            self.stop_locked(&mut guard);
            return Ok(());
        }

        let pipe_path = self.deps.resolved_pipe_path();
        if let Some(existing) = guard.as_ref() {
            if existing.pipe_path == pipe_path && !existing.handle.is_finished() {
                self.notify_tools_changed();
                return Ok(());
            }
        }

        self.stop_locked(&mut guard);

        #[cfg(windows)]
        {
            let rt_handle = self.get_or_init_runtime_handle()?;
            let user_sid = current_user_sid();
            let sddl = build_user_sid_sddl(&user_sid);
            let initial_server = {
                let _rt = rt_handle.enter();
                create_secure_pipe_instance(&pipe_path, &sddl, true)?
            };

            let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
            let (session_shutdown_tx, session_shutdown_rx) = watch::channel(false);
            let deps_bg = self.deps.clone();
            let sessions_bg = Arc::clone(&self.sessions);
            let pipe_path_bg = pipe_path.clone();

            deps_bg.listening.store(true, Ordering::Release);

            let handle = rt_handle.spawn(async move {
                run_pipe_accept_loop(
                    initial_server,
                    pipe_path_bg,
                    sddl,
                    deps_bg,
                    sessions_bg,
                    shutdown_rx,
                    session_shutdown_rx,
                )
                .await;
            });

            *guard = Some(RunningPipeServer {
                pipe_path,
                shutdown_tx: Some(shutdown_tx),
                session_shutdown_tx,
                handle,
            });
            Ok(())
        }

        #[cfg(not(windows))]
        {
            Err("Windows Named Pipes are only supported on Windows".to_string())
        }
    }

    pub fn update_permissions_and_notify(&self, cfg: &PersistedMcpServerConfig) {
        let mut sanitized = cfg.clone();
        sanitized.permissions.enforce_invariants();
        if let Ok(mut w) = self.deps.config.write() {
            *w = sanitized;
        }
        self.notify_tools_changed();
    }

    pub fn notify_tools_changed(&self) {
        let Ok(payload) = serde_json::to_string(&json!({
            "jsonrpc": "2.0",
            "method": "notifications/tools/list_changed"
        })) else {
            return;
        };

        if let Ok(mut guard) = self.sessions.lock() {
            guard.retain(|_, tx| tx.send(payload.clone()).is_ok());
        }
    }

    pub fn shutdown(&self) {
        if let Ok(mut guard) = self.running.lock() {
            self.stop_locked(&mut guard);
        }
    }

    fn stop_locked(&self, guard: &mut Option<RunningPipeServer>) {
        if let Some(mut old) = guard.take() {
            let _ = old.session_shutdown_tx.send(true);
            if let Some(tx) = old.shutdown_tx.take() {
                let _ = tx.send(());
            }
            old.handle.abort();
        }
        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.clear();
        }
        self.deps.listening.store(false, Ordering::Release);
        self.deps.active_clients.store(0, Ordering::Release);
    }
}

impl Drop for McpServerManager {
    fn drop(&mut self) {
        self.shutdown();
    }
}
