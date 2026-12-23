use super::*;

/// Extension injected ONLY by the live TLS 1.3 acceptor (`WifiLanWss`) so plain TCP
/// listeners and direct router calls always report `is_tls = false` (`AB-05`).
#[derive(Clone, Copy, Debug)]
pub struct TlsConnectionTag(pub bool);

/// Extension injected per-connection by live TCP/TLS listeners with the remote peer's IP.
/// Direct router calls in unit tests without this extension fall back to a default peer key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeerIpTag(pub IpAddr);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PomodoroStateSnapshot {
    pub is_running: bool,
    pub remaining_seconds: u32,
    pub total_seconds: u32,
    pub mode_label: String,
}

impl Default for PomodoroStateSnapshot {
    fn default() -> Self {
        Self {
            is_running: false,
            remaining_seconds: 25 * 60,
            total_seconds: 25 * 60,
            mode_label: "Focus".to_string(),
        }
    }
}

use std::sync::atomic::AtomicU64;

struct RegisteredSession {
    device_id: Option<String>,
    shutdown_tx: oneshot::Sender<()>,
}

/// Thread-safe registry mapping each active WebSocket or Bluetooth RFCOMM session to its
/// authenticated `device_id` and a oneshot shutdown signal for immediate per-device revocation.
#[derive(Default)]
pub struct ActiveSessionRegistry {
    next_session_id: AtomicU64,
    sessions: Mutex<HashMap<u64, RegisteredSession>>,
}

impl ActiveSessionRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&self, device_id: Option<String>) -> (u64, oneshot::Receiver<()>) {
        let session_id = self.next_session_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (shutdown_tx, shutdown_rx) = oneshot::channel();
        if let Ok(mut guard) = self.sessions.lock() {
            guard.insert(
                session_id,
                RegisteredSession {
                    device_id,
                    shutdown_tx,
                },
            );
        }
        (session_id, shutdown_rx)
    }

    pub fn bind_device(&self, session_id: u64, device_id: String) {
        if let Ok(mut guard) = self.sessions.lock() {
            if let Some(entry) = guard.get_mut(&session_id) {
                entry.device_id = Some(device_id);
            }
        }
    }

    pub fn unregister(&self, session_id: u64) {
        if let Ok(mut guard) = self.sessions.lock() {
            guard.remove(&session_id);
        }
    }

    /// Signals all live sessions belonging to `device_id` to terminate immediately without
    /// affecting sibling devices or restarting the listener.
    pub fn disconnect_device(&self, device_id: &str) -> usize {
        let target = device_id.trim();
        if target.is_empty() {
            return 0;
        }
        let mut to_close = Vec::new();
        if let Ok(mut guard) = self.sessions.lock() {
            let matching_ids: Vec<u64> = guard
                .iter()
                .filter_map(|(&sid, reg)| {
                    if reg.device_id.as_deref() == Some(target) {
                        Some(sid)
                    } else {
                        None
                    }
                })
                .collect();
            for sid in matching_ids {
                if let Some(reg) = guard.remove(&sid) {
                    to_close.push(reg.shutdown_tx);
                }
            }
        }
        let closed = to_close.len();
        for tx in to_close {
            let _ = tx.send(());
        }
        closed
    }

    /// Signals all live sessions across all devices to terminate (used on bridge shutdown).
    pub fn disconnect_all(&self) -> usize {
        let mut to_close = Vec::new();
        if let Ok(mut guard) = self.sessions.lock() {
            for (_, reg) in guard.drain() {
                to_close.push(reg.shutdown_tx);
            }
        }
        let closed = to_close.len();
        for tx in to_close {
            let _ = tx.send(());
        }
        closed
    }

    pub fn active_count_for_device(&self, device_id: &str) -> usize {
        self.sessions
            .lock()
            .ok()
            .map(|guard| {
                guard
                    .values()
                    .filter(|reg| reg.device_id.as_deref() == Some(device_id))
                    .count()
            })
            .unwrap_or(0)
    }
}

#[derive(Clone)]
pub struct BridgeRuntimeDeps {
    pub config: Arc<RwLock<PersistedAndroidBridgeConfig>>,
    pub shell_style: Arc<RwLock<String>>,
    pub db: Arc<Mutex<LocalDatabase>>,
    pub approval: Arc<ApprovalCoordinator>,
    pub auto_deny_on_session_lock: Arc<AtomicBool>,
    pub outbound_tx: broadcast::Sender<String>,
    pub stay_awake_active: Arc<AtomicBool>,
    pub stay_awake_manager: StayAwakeManager,
    pub media_service: MediaServiceHandle,
    pub pomodoro_state: Arc<Mutex<PomodoroStateSnapshot>>,
    pub prev_cpu: Arc<Mutex<Option<CpuTimesSample>>>,
    pub active_clients: Arc<AtomicU32>,
    pub listening: Arc<AtomicBool>,
    pub last_now_playing: Arc<RwLock<Option<GsmtcNowPlayingDto>>>,
    pub events: Arc<dyn BridgeEventSink>,
    pub token_reader: Arc<dyn Fn() -> Option<Zeroizing<String>> + Send + Sync>,
    pub hmac_key_reader: Arc<dyn Fn() -> Option<Zeroizing<Vec<u8>>> + Send + Sync>,
    pub session_registry: Arc<ActiveSessionRegistry>,
    pub on_device_paired: Option<Arc<dyn Fn(PairedAndroidDeviceRecord) + Send + Sync>>,
    pub certs_dir: PathBuf,
    pub qr_session: Arc<Mutex<Option<ActiveQrSession>>>,
    pub auth_reject_limiter: Arc<Mutex<AuthRejectAuditLimiter>>,
    pub auth_rate_limiter: Arc<Mutex<AuthRateLimiter>>,
}

impl BridgeRuntimeDeps {
    pub fn dpapi_token_reader() -> Arc<dyn Fn() -> Option<Zeroizing<String>> + Send + Sync> {
        Arc::new(vault::read_bridge_token_optional)
    }

    pub fn dpapi_hmac_key_reader() -> Arc<dyn Fn() -> Option<Zeroizing<Vec<u8>>> + Send + Sync> {
        Arc::new(vault::read_or_create_bridge_hmac_key)
    }

    /// Resolves the master HMAC key from DPAPI (`luixiang/deskdeck_hmac_key`), falling back
    /// to a domain-separated key derived from the DPAPI bootstrap token when running in
    /// non-Windows or test environments.
    pub(super) fn resolve_hmac_key(&self) -> Option<Zeroizing<Vec<u8>>> {
        if let Some(key) = (self.hmac_key_reader)() {
            if !key.is_empty() {
                return Some(key);
            }
        }
        (self.token_reader)()
            .filter(|tok| !tok.is_empty())
            .map(|tok| derive_fallback_hmac_key(tok.as_bytes()))
    }

    pub(super) fn current_android_config(&self, cfg: &PersistedAndroidBridgeConfig) -> AndroidBridgeConfig {
        AndroidBridgeConfig {
            enabled: cfg.enabled,
            auto_start_with_notch: cfg.auto_start_with_notch,
            transport: cfg.transport,
            port: cfg.port,
            require_notch_confirm_for_power_and_kill: cfg.require_notch_confirm_for_power_and_kill,
        }
    }

    pub(super) fn record_audit(&self, client: &str, action: &str, outcome: AuditOutcome) {
        if let Ok(db) = self.db.lock() {
            if let Ok(entry) = db.append_audit(CommandChannel::Android, client, action, outcome) {
                self.events
                    .emit_json("audit:entry_appended", serde_json::json!({ "entry": entry }));
            }
        }
    }

    pub(super) fn record_auth_rejected_audit(&self, client: &str, code: &str, now: Instant) {
        let action_opt = self
            .auth_reject_limiter
            .lock()
            .ok()
            .and_then(|mut limiter| limiter.check_and_record(code, now));
        if let Some(action) = action_opt {
            self.record_audit(client, &action, AuditOutcome::Blocked);
        }
    }

    pub(super) fn check_auth_rate_limit(&self, peer_key: &str, now: Instant) -> Result<(), Duration> {
        match self.auth_rate_limiter.lock() {
            Ok(mut limiter) => limiter.check_allowed(peer_key, now),
            Err(_) => Ok(()),
        }
    }

    pub(super) fn record_auth_failure(&self, peer_key: &str, now: Instant) -> Option<Duration> {
        self.auth_rate_limiter
            .lock()
            .ok()
            .and_then(|mut limiter| limiter.record_failure(peer_key, now))
    }

    pub(super) fn record_auth_success(&self, peer_key: &str) {
        if let Ok(mut limiter) = self.auth_rate_limiter.lock() {
            limiter.record_success(peer_key);
        }
    }

    pub(super) fn emit_status(&self, transport: AndroidTransportMode, port: u16, error: Option<&str>) {
        self.events.emit_json(
            "bridge:status_changed",
            serde_json::json!({
                "listening": self.listening.load(Ordering::Acquire),
                "transport": transport,
                "activeClients": self.active_clients.load(Ordering::Acquire),
                "port": port,
                "error": error,
            }),
        );
    }
}
