use super::*;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

const TLS_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
pub(super) const HTTP_HEADER_READ_TIMEOUT: Duration = Duration::from_secs(5);
pub(super) const HTTP_PRE_UPGRADE_IDLE_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_CONCURRENT_LAN_CONNECTIONS: usize = 32;
pub(super) const MAX_CONCURRENT_LAN_CONNECTIONS_PER_IP: usize = 4;

/// Tracks active LAN connections per remote IP and enforces a strict per-IP cap using RAII guards.
#[derive(Clone, Debug)]
pub(super) struct PerIpConnectionTracker {
    counts: Arc<Mutex<HashMap<IpAddr, usize>>>,
    max_per_ip: usize,
}

#[derive(Debug)]
pub(super) struct PerIpConnectionGuard {
    counts: Arc<Mutex<HashMap<IpAddr, usize>>>,
    ip: IpAddr,
}

impl Drop for PerIpConnectionGuard {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.counts.lock() {
            if let Some(count) = guard.get_mut(&self.ip) {
                if *count <= 1 {
                    guard.remove(&self.ip);
                } else {
                    *count -= 1;
                }
            }
        }
    }
}

impl PerIpConnectionTracker {
    pub(super) fn new(max_per_ip: usize) -> Self {
        Self {
            counts: Arc::new(Mutex::new(HashMap::new())),
            max_per_ip: max_per_ip.max(1),
        }
    }

    pub(super) fn try_acquire(&self, ip: IpAddr) -> Option<PerIpConnectionGuard> {
        let mut guard = self.counts.lock().ok()?;
        let current = guard.get(&ip).copied().unwrap_or(0);
        if current >= self.max_per_ip {
            return None;
        }
        guard.insert(ip, current + 1);
        Some(PerIpConnectionGuard {
            counts: Arc::clone(&self.counts),
            ip,
        })
    }

    #[cfg(test)]
    pub(super) fn active_for(&self, ip: IpAddr) -> usize {
        self.counts
            .lock()
            .ok()
            .and_then(|g| g.get(&ip).copied())
            .unwrap_or(0)
    }
}

struct LanConnectionGuard {
    _global_permit: tokio::sync::OwnedSemaphorePermit,
    _per_ip_guard: PerIpConnectionGuard,
}

/// Wraps a stream together with its RAII connection guard so both the global semaphore permit and
/// per-IP slot remain held across HTTP/1.1 serving and upgraded WebSocket sessions until drop.
struct GuardedIo<S, G> {
    inner: S,
    _guard: G,
}

impl<S, G> GuardedIo<S, G> {
    fn new(inner: S, guard: G) -> Self {
        Self {
            inner,
            _guard: guard,
        }
    }
}

impl<S: AsyncRead + Unpin, G: Unpin> AsyncRead for GuardedIo<S, G> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_read(cx, buf)
    }
}

impl<S: AsyncWrite + Unpin, G: Unpin> AsyncWrite for GuardedIo<S, G> {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        Pin::new(&mut self.get_mut().inner).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Pin::new(&mut self.get_mut().inner).poll_shutdown(cx)
    }
}

struct RunningListener {
    transport: AndroidTransportMode,
    requested_port: u16,
    bound_port: u16,
    shutdown_tx: Option<oneshot::Sender<()>>,
    handle: Option<tokio::task::JoinHandle<()>>,
    mdns: Option<MdnsAdvertiserHandle>,
    bt_rfcomm: Option<BtRfcommListenerHandle>,
}

impl RunningListener {
    fn is_finished(&self) -> bool {
        if let Some(bt) = self.bt_rfcomm.as_ref() {
            return bt.is_finished();
        }
        self.handle
            .as_ref()
            .map(|h| h.is_finished())
            .unwrap_or(true)
    }
}

/// Idempotent lifecycle owner for the Android Bridge HTTP/WebSocket + TLS 1.3 LAN server.
pub struct BridgeServerManager {
    runtime: Mutex<Option<Arc<tokio::runtime::Runtime>>>,
    deps: BridgeRuntimeDeps,
    running: Mutex<Option<RunningListener>>,
    tls_fingerprint: Mutex<Option<String>>,
}

impl BridgeServerManager {
    pub fn new(deps: BridgeRuntimeDeps) -> Result<Self, String> {
        Ok(Self {
            runtime: Mutex::new(None),
            deps,
            running: Mutex::new(None),
            tls_fingerprint: Mutex::new(None),
        })
    }

    pub fn is_runtime_initialized(&self) -> bool {
        self.runtime
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    fn existing_runtime(&self) -> Option<Arc<tokio::runtime::Runtime>> {
        self.runtime.lock().ok().and_then(|guard| guard.clone())
    }

    fn get_or_init_runtime(&self) -> Result<Arc<tokio::runtime::Runtime>, String> {
        let mut guard = self
            .runtime
            .lock()
            .map_err(|_| "BridgeServerManager runtime lock poisoned".to_string())?;
        if let Some(existing) = guard.as_ref() {
            return Ok(Arc::clone(existing));
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|e| format!("Failed to initialize Tokio runtime for bridge: {e}"))?;
        let arc = Arc::new(runtime);
        *guard = Some(Arc::clone(&arc));
        Ok(arc)
    }

    fn run_on_runtime<F, R>(runtime: &tokio::runtime::Runtime, fut: F) -> R
    where
        F: std::future::Future<Output = R> + Send,
        R: Send,
    {
        if tokio::runtime::Handle::try_current().is_ok() {
            std::thread::scope(|s| {
                s.spawn(|| runtime.block_on(fut))
                    .join()
                    .expect("bridge runtime helper thread panicked")
            })
        } else {
            runtime.block_on(fut)
        }
    }

    fn update_config_sync(&self, cfg: &PersistedAndroidBridgeConfig, shell_style: &str) {
        if tokio::runtime::Handle::try_current().is_ok() {
            std::thread::scope(|s| {
                s.spawn(|| {
                    *self.deps.config.blocking_write() = cfg.clone();
                    *self.deps.shell_style.blocking_write() = shell_style.to_string();
                })
                .join()
                .expect("bridge config write helper thread panicked")
            });
        } else {
            *self.deps.config.blocking_write() = cfg.clone();
            *self.deps.shell_style.blocking_write() = shell_style.to_string();
        }
    }

    fn read_config_sync(&self) -> PersistedAndroidBridgeConfig {
        if tokio::runtime::Handle::try_current().is_ok() {
            std::thread::scope(|s| {
                s.spawn(|| self.deps.config.blocking_read().clone())
                    .join()
                    .expect("bridge config read helper thread panicked")
            })
        } else {
            self.deps.config.blocking_read().clone()
        }
    }

    fn resolve_lan_host_and_sans(
        cfg: &PersistedAndroidBridgeConfig,
    ) -> (Option<Ipv4Addr>, String, Vec<Ipv4Addr>, Vec<String>) {
        let detected_lan = detect_primary_lan_ipv4();
        let hint_ipv4 = cfg
            .lan_host_hint
            .trim()
            .parse::<Ipv4Addr>()
            .ok()
            .filter(|ip| ip.is_private() || ip.is_loopback());

        let host_hint = detected_lan
            .map(|ip| ip.to_string())
            .or_else(|| hint_ipv4.map(|ip| ip.to_string()))
            .unwrap_or_else(detect_lan_host_hint);

        let mut san_ips = Vec::new();
        if let Some(ip) = detected_lan {
            san_ips.push(ip);
        }
        if let Some(ip) = hint_ipv4 {
            if !san_ips.contains(&ip) {
                san_ips.push(ip);
            }
        }
        if !san_ips.contains(&Ipv4Addr::LOCALHOST) {
            san_ips.push(Ipv4Addr::LOCALHOST);
        }

        let dns_names = vec![local_mdns_hostname(), "localhost".to_string()];
        (detected_lan, host_hint, san_ips, dns_names)
    }

    /// Reconciles live server state with `cfg`:
    /// - Disabled -> stops any listener and mDNS advertiser (0 sockets open).
    /// - UsbAdbLoopback -> binds `127.0.0.1:{cfg.port}` plain HTTP/WS (`is_tls = false`).
    /// - WifiLanWss -> generates/loads DPAPI-protected P-256 TLS 1.3 cert, binds `0.0.0.0:{cfg.port}`,
    ///   rotates 60 s `ActiveQrSession`, and announces `_luixiang._tcp.local.` via mDNS.
    pub fn reconcile(&self, cfg: &PersistedAndroidBridgeConfig, shell_style: &str) -> Result<(), String> {
        self.update_config_sync(cfg, shell_style);

        let mut guard = self
            .running
            .lock()
            .map_err(|_| "BridgeServerManager lock poisoned".to_string())?;

        if !cfg.enabled {
            self.stop_locked(&mut guard, cfg.transport, cfg.port, None);
            return Ok(());
        }

        // Idempotent reuse when already bound with exact same transport & requested port
        if let Some(existing) = guard.as_ref() {
            let same_port = existing.transport == AndroidTransportMode::BluetoothRfcomm
                || existing.requested_port == cfg.port;
            if existing.transport == cfg.transport && same_port && !existing.is_finished() {
                self.deps.emit_status(cfg.transport, existing.bound_port, None);
                return Ok(());
            }
        }

        // Tear down old listener / mDNS / Bluetooth RFCOMM before binding new transport or port
        self.stop_locked(&mut guard, cfg.transport, cfg.port, None);

        let runtime = self.get_or_init_runtime()?;

        if cfg.transport == AndroidTransportMode::BluetoothRfcomm {
            let bt_handle = BtRfcommListenerHandle::start(
                runtime.handle().clone(),
                self.deps.clone(),
            )
            .map_err(|e| {
                self.deps.emit_status(cfg.transport, 0, Some(&e));
                e
            })?;
            let channel_u16 = bt_handle.channel().min(u16::MAX as u32) as u16;
            self.deps.listening.store(true, Ordering::Release);
            self.deps.emit_status(cfg.transport, channel_u16, None);
            *guard = Some(RunningListener {
                transport: AndroidTransportMode::BluetoothRfcomm,
                requested_port: 0,
                bound_port: channel_u16,
                shutdown_tx: None,
                handle: None,
                mdns: None,
                bt_rfcomm: Some(bt_handle),
            });
            return Ok(());
        }

        if cfg.transport == AndroidTransportMode::UsbAdbLoopback {
            let bind_addr = format!("127.0.0.1:{}", cfg.port);
            let listener = Self::run_on_runtime(&runtime, tokio::net::TcpListener::bind(&bind_addr))
                .map_err(|e| {
                    let err_msg = format!("No se pudo abrir {bind_addr}: {e}");
                    self.deps.emit_status(cfg.transport, cfg.port, Some(&err_msg));
                    err_msg
                })?;

            let actual_port = listener
                .local_addr()
                .map(|a| a.port())
                .unwrap_or(cfg.port);
            let (shutdown_tx, shutdown_rx) = oneshot::channel::<()>();
            let router = build_bridge_router(self.deps.clone())
                .layer(Extension(TlsConnectionTag(false)))
                .layer(Extension(PeerIpTag(IpAddr::V4(Ipv4Addr::LOCALHOST))));
            let deps_bg = self.deps.clone();

            deps_bg.listening.store(true, Ordering::Release);
            deps_bg.emit_status(cfg.transport, actual_port, None);

            let handle = runtime.spawn(async move {
                let server = axum::serve(listener, router).with_graceful_shutdown(async move {
                    let _ = shutdown_rx.await;
                });
                let _ = server.await;
                deps_bg.listening.store(false, Ordering::Release);
                deps_bg.active_clients.store(0, Ordering::Release);
            });

            *guard = Some(RunningListener {
                transport: AndroidTransportMode::UsbAdbLoopback,
                requested_port: cfg.port,
                bound_port: actual_port,
                shutdown_tx: Some(shutdown_tx),
                handle: Some(handle),
                mdns: None,
                bt_rfcomm: None,
            });
            return Ok(());
        }

        // WifiLanWss — TLS 1.3 ONLY (never open a plaintext LAN socket fallback)
        let (detected_lan, host_hint, san_ips, dns_names) = Self::resolve_lan_host_and_sans(cfg);
        let tls_material = match ensure_lan_tls_material(&self.deps.certs_dir, &san_ips, &dns_names)
        {
            Ok(mat) => mat,
            Err(e) => {
                let err_msg = format!("BRIDGE_TLS_CERT_ERROR: {e}");
                self.deps.emit_status(cfg.transport, cfg.port, Some(&err_msg));
                return Err(err_msg);
            }
        };

        let bind_addr = format!("0.0.0.0:{}", cfg.port);
        let listener = Self::run_on_runtime(&runtime, tokio::net::TcpListener::bind(&bind_addr))
            .map_err(|e| {
                let err_msg = format!("No se pudo abrir {bind_addr} (TLS 1.3): {e}");
                self.deps.emit_status(cfg.transport, cfg.port, Some(&err_msg));
                err_msg
            })?;

        let actual_port = listener
            .local_addr()
            .map(|a| a.port())
            .unwrap_or(cfg.port);
        let fp = tls_material.fingerprint_sha256.clone();
        if let Ok(mut fp_guard) = self.tls_fingerprint.lock() {
            *fp_guard = Some(fp.clone());
        }
        let initial_qr = ActiveQrSession::rotate(host_hint, actual_port, fp.clone())
            .map_err(|e| format!("QR_CSPRNG_ERROR: {e}"))?;
        if let Ok(mut qr_guard) = self.deps.qr_session.lock() {
            *qr_guard = Some(initial_qr);
        }

        let mdns = detected_lan.and_then(|lan_ip| {
            MdnsAdvertiserHandle::start(
                runtime.handle(),
                actual_port,
                lan_ip,
                fingerprint_short_prefix(&fp),
            )
            .ok()
        });

        let acceptor = tokio_rustls::TlsAcceptor::from(tls_material.server_config);
        let router = build_bridge_router(self.deps.clone())
            .layer(Extension(TlsConnectionTag(true)));
        let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
        let deps_bg = self.deps.clone();

        deps_bg.listening.store(true, Ordering::Release);
        deps_bg.emit_status(cfg.transport, actual_port, None);

        let conn_semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_LAN_CONNECTIONS));
        let ip_tracker = PerIpConnectionTracker::new(MAX_CONCURRENT_LAN_CONNECTIONS_PER_IP);
        let handle = runtime.spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        break;
                    }
                    accept_res = listener.accept() => {
                        let Ok((tcp_stream, remote_addr)) = accept_res else {
                            break;
                        };
                        let peer_ip = remote_addr.ip();
                        if !super::auth::is_allowed_lan_peer_ip(peer_ip) {
                            drop(tcp_stream);
                            continue;
                        }
                        let Some(per_ip_guard) = ip_tracker.try_acquire(peer_ip) else {
                            drop(tcp_stream);
                            continue;
                        };
                        let Ok(global_permit) = conn_semaphore.clone().try_acquire_owned() else {
                            drop(per_ip_guard);
                            drop(tcp_stream);
                            continue;
                        };
                        let conn_guard = LanConnectionGuard {
                            _global_permit: global_permit,
                            _per_ip_guard: per_ip_guard,
                        };
                        let _ = tcp_stream.set_nodelay(true);
                        let acceptor = acceptor.clone();
                        let router = router.clone();
                        tokio::spawn(async move {
                            let Ok(Ok(tls_stream)) = tokio::time::timeout(
                                TLS_HANDSHAKE_TIMEOUT,
                                acceptor.accept(tcp_stream),
                            )
                            .await
                            else {
                                drop(conn_guard);
                                return;
                            };
                            let io = hyper_util::rt::TokioIo::new(GuardedIo::new(tls_stream, conn_guard));
                            let svc = router.map_request(move |mut req: axum::http::Request<hyper::body::Incoming>| {
                                req.extensions_mut().insert(PeerIpTag(peer_ip));
                                req.map(axum::body::Body::new)
                            });
                            let hyper_service = hyper_util::service::TowerToHyperService::new(svc);
                            let conn_fut = hyper::server::conn::http1::Builder::new()
                                .timer(hyper_util::rt::TokioTimer::new())
                                .header_read_timeout(HTTP_HEADER_READ_TIMEOUT)
                                .serve_connection(io, hyper_service)
                                .with_upgrades();
                            let _ = tokio::time::timeout(HTTP_PRE_UPGRADE_IDLE_TIMEOUT, conn_fut).await;
                        });
                    }
                }
            }
            deps_bg.listening.store(false, Ordering::Release);
            deps_bg.active_clients.store(0, Ordering::Release);
        });

        *guard = Some(RunningListener {
            transport: AndroidTransportMode::WifiLanWss,
            requested_port: cfg.port,
            bound_port: actual_port,
            shutdown_tx: Some(shutdown_tx),
            handle: Some(handle),
            mdns,
            bt_rfcomm: None,
        });

        Ok(())
    }

    pub fn rotate_qr(&self) -> Result<QrPairingSessionDto, String> {
        let cfg = self.read_config_sync();
        if cfg.transport != AndroidTransportMode::WifiLanWss {
            return Err("INVALID_PAYLOAD: Wi-Fi LAN (wss://) debe estar seleccionado para rotar el QR.".to_string());
        }
        if cfg.port == 0 && self.bound_port().is_none() {
            return Err("INVALID_PAYLOAD: Puerto inválido para generar el QR Wi-Fi LAN.".to_string());
        }

        let (_detected_lan, host_hint, san_ips, dns_names) = Self::resolve_lan_host_and_sans(&cfg);
        let fp = match self.tls_fingerprint() {
            Some(existing) => existing,
            None => {
                let mat = ensure_lan_tls_material(&self.deps.certs_dir, &san_ips, &dns_names)
                    .map_err(|e| format!("BRIDGE_TLS_CERT_ERROR: {e}"))?;
                if let Ok(mut fp_guard) = self.tls_fingerprint.lock() {
                    *fp_guard = Some(mat.fingerprint_sha256.clone());
                }
                mat.fingerprint_sha256
            }
        };

        let port = self.bound_port().unwrap_or(cfg.port);
        let session = ActiveQrSession::rotate(host_hint, port, fp)
            .map_err(|e| format!("QR_CSPRNG_ERROR: {e}"))?;
        let dto = session.snapshot();
        if let Ok(mut qr_guard) = self.deps.qr_session.lock() {
            *qr_guard = Some(session);
        }
        self.deps
            .record_audit("DeskDeck-Bridge", "qr_pairing_rotated", AuditOutcome::Ok);
        Ok(dto)
    }

    pub fn current_qr_session(&self) -> Option<QrPairingSessionDto> {
        self.deps
            .qr_session
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(ActiveQrSession::snapshot))
    }

    pub fn tls_fingerprint(&self) -> Option<String> {
        self.tls_fingerprint
            .lock()
            .ok()
            .and_then(|g| g.clone())
    }

    pub fn bound_port(&self) -> Option<u16> {
        self.running
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|r| r.bound_port))
    }

    pub fn bluetooth_status(&self) -> BluetoothAdapterStatusDto {
        let active_channel = self
            .running
            .lock()
            .ok()
            .and_then(|g| {
                g.as_ref()
                    .and_then(|r| r.bt_rfcomm.as_ref().map(BtRfcommListenerHandle::channel))
            });
        query_local_bluetooth_adapter(active_channel)
    }

    pub fn expire_qr_for_test(&self) {
        if let Ok(mut g) = self.deps.qr_session.lock() {
            if let Some(session) = g.as_mut() {
                session.expire_for_test();
            }
        }
    }

    /// Immediately closes all active WebSocket and Bluetooth RFCOMM sessions for `device_id`
    /// without restarting the listener or interrupting sibling devices, and records a zero-payload
    /// revocation audit entry.
    pub fn disconnect_device(&self, device_id: &str) -> usize {
        let closed = self.deps.session_registry.disconnect_device(device_id);
        self.deps
            .record_audit(device_id, "device_revoked", AuditOutcome::Ok);
        if closed > 0 {
            self.deps.events.emit_json(
                "bridge:device_presence",
                serde_json::json!({ "deviceId": device_id, "connected": false }),
            );
        }
        closed
    }

    pub fn shutdown(&self) {
        if let Ok(mut guard) = self.running.lock() {
            self.stop_locked(&mut guard, AndroidTransportMode::UsbAdbLoopback, 8765, None);
        }
    }

    pub fn is_listening(&self) -> bool {
        self.deps.listening.load(Ordering::Acquire)
    }

    pub fn active_clients(&self) -> u32 {
        self.deps.active_clients.load(Ordering::Acquire)
    }

    pub fn last_now_playing_handle(&self) -> &Arc<RwLock<Option<GsmtcNowPlayingDto>>> {
        &self.deps.last_now_playing
    }

    pub fn config_handle(&self) -> &Arc<RwLock<PersistedAndroidBridgeConfig>> {
        &self.deps.config
    }

    pub fn outbound_tx(&self) -> broadcast::Sender<String> {
        self.deps.outbound_tx.clone()
    }

    pub fn sync_pomodoro_state(&self, next: PomodoroStateSnapshot) {
        if let Ok(mut g) = self.deps.pomodoro_state.lock() {
            *g = next.clone();
        }
        if let Some(ws_json) = build_pomodoro_ws_json(&next) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    pub fn broadcast_brightness(&self, percent: u8) {
        let clamped = percent.min(100);
        crate::hardware_audio::update_cached_brightness_percent(Some(clamped));
        if let Some(ws_json) = build_brightness_ws_json(clamped) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    pub fn broadcast_power_profile(&self, profile: &str) {
        crate::hardware_audio::update_cached_power_profile(Some(profile));
        if let Some(ws_json) = build_power_profile_ws_json(profile) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    pub fn broadcast_obs_state(&self, on_air: bool, subtitle: Option<&str>) {
        if let Some(ws_json) = build_obs_ws_json(on_air, subtitle) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    pub fn broadcast_devops_status(&self, snap: &DevOpsStatusSnapshot) {
        if let Some(ws_json) = build_devops_ws_json(snap) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    pub fn broadcast_notification(&self, title: &str, body: &str, accent: &str) {
        if let Some(ws_json) = build_notify_ws_json(title, body, accent) {
            let _ = self.deps.outbound_tx.send(ws_json);
        }
    }

    fn stop_locked(
        &self,
        guard: &mut Option<RunningListener>,
        transport: AndroidTransportMode,
        port: u16,
        error: Option<&str>,
    ) {
        self.deps.session_registry.disconnect_all();
        if let Some(mut old) = guard.take() {
            if let Some(mut bt) = old.bt_rfcomm.take() {
                bt.shutdown();
            }
            if let Some(mut mdns) = old.mdns.take() {
                mdns.shutdown();
            }
            if let Some(tx) = old.shutdown_tx.take() {
                let _ = tx.send(());
            }
            if let Some(handle) = old.handle.take() {
                handle.abort();
                if let Some(runtime) = self.existing_runtime() {
                    let _ = Self::run_on_runtime(&runtime, async {
                        let _ = tokio::time::timeout(Duration::from_millis(200), handle).await;
                    });
                }
            }
        }
        if let Ok(mut qr) = self.deps.qr_session.lock() {
            *qr = None;
        }
        if let Ok(mut fp) = self.tls_fingerprint.lock() {
            *fp = None;
        }
        self.deps.listening.store(false, Ordering::Release);
        self.deps.active_clients.store(0, Ordering::Release);
        self.deps.emit_status(transport, port, error);
    }
}

impl Drop for BridgeServerManager {
    fn drop(&mut self) {
        self.shutdown();
        if let Ok(mut guard) = self.runtime.lock() {
            if let Some(rt_arc) = guard.take() {
                if let Ok(rt) = Arc::try_unwrap(rt_arc) {
                    if tokio::runtime::Handle::try_current().is_ok() {
                        rt.shutdown_background();
                    }
                }
            }
        }
    }
}
