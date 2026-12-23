//! Native Windows Bluetooth Classic RFCOMM (SPP) transport for DeskDeck Bridge v1.2.
//!
//! Security & lifecycle guarantees:
//! - Opens zero Bluetooth sockets and publishes zero SDP records unless enabled with
//!   `AndroidTransportMode::BluetoothRfcomm`.
//! - Uses Win32 Winsock2 `AF_BTH` / `BTHPROTO_RFCOMM` + `WSASetServiceW` (SDP) with zero
//!   Windows Firewall rules or TCP ports required.
//! - Enforces mandatory link-layer authentication (`SO_BTH_AUTHENTICATE`) and encryption
//!   (`SO_BTH_ENCRYPT`) in fail-closed mode before `bind`, `listen`, and `WSASetServiceW`.
//! - Wraps each accepted client socket in a reference-counted `SharedSocket` (`Arc`) that runs
//!   `shutdown(SD_BOTH)` at most once and invokes `closesocket` only inside `Drop`.
//! - Enforces NDJSON framing (max 64 KiB per line) and a mandatory first-frame Bearer token
//!   handshake (`{"type":"auth","token":"..."}`) verified in constant time against DPAPI
//!   within 5 seconds before dispatching any DeskDeck v1.2 commands.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, mpsc, Semaphore};

use crate::android_bridge::{
    BluetoothAdapterStatusDto, BridgeAck, BridgeInboundMessage, DESKDECK_BT_SERVICE_NAME,
    DESKDECK_BT_SERVICE_UUID,
};
use crate::storage::unix_timestamp_ms;

use super::auth::authenticate_bearer_token;
use super::dispatcher::process_inbound_message;
use super::ws::{
    collect_live_tick_frames, required_capability_for_outbound_type, WsClientSessionState,
};
use super::BridgeRuntimeDeps;

pub const MAX_RFCOMM_LINE_BYTES: usize = 64 * 1024;
const RFCOMM_AUTH_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_CONCURRENT_BT_CLIENTS: usize = 4;

#[cfg_attr(not(windows), allow(dead_code))]
const SOL_RFCOMM_LEVEL: i32 = 3;
#[cfg_attr(not(windows), allow(dead_code))]
const SO_BTH_AUTHENTICATE_OPT: i32 = 0x8000_0001_u32 as i32;
#[cfg_attr(not(windows), allow(dead_code))]
const SO_BTH_ENCRYPT_OPT: i32 = 2;

/// Enables mandatory Winsock Bluetooth link authentication (`SO_BTH_AUTHENTICATE`) and
/// encryption (`SO_BTH_ENCRYPT`) in fail-closed mode before `bind`/`listen`/`WSASetServiceW`.
#[cfg_attr(not(windows), allow(dead_code))]
fn configure_rfcomm_link_security<F>(mut apply_opt: F) -> Result<(), String>
where
    F: FnMut(i32, i32, &[u8]) -> Result<(), i32>,
{
    let enable_opt = 1u32.to_ne_bytes();
    apply_opt(SOL_RFCOMM_LEVEL, SO_BTH_AUTHENTICATE_OPT, &enable_opt).map_err(|code| {
        format!(
            "BRIDGE_BT_SECURITY_ERROR: No se pudo habilitar SO_BTH_AUTHENTICATE en RFCOMM (WSA {code})."
        )
    })?;
    apply_opt(SOL_RFCOMM_LEVEL, SO_BTH_ENCRYPT_OPT, &enable_opt).map_err(|code| {
        format!(
            "BRIDGE_BT_SECURITY_ERROR: No se pudo habilitar SO_BTH_ENCRYPT en RFCOMM (WSA {code})."
        )
    })?;
    Ok(())
}

/// Low-level socket lifecycle operations abstracted for deterministic unit testing.
#[cfg_attr(not(windows), allow(dead_code))]
trait SocketOps {
    type Handle: Copy + Send + Sync;
    fn shutdown_both(handle: Self::Handle);
    fn close(handle: Self::Handle);
}

/// Reference-counted socket owner that runs `shutdown(SD_BOTH)` at most once and invokes
/// `closesocket` strictly inside `Drop` after all sharing threads drop their `Arc` clones.
#[cfg_attr(not(windows), allow(dead_code))]
struct SharedSocket<O: SocketOps> {
    handle: O::Handle,
    shutdown_called: AtomicBool,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl<O: SocketOps> SharedSocket<O> {
    fn new(handle: O::Handle) -> Arc<Self> {
        Arc::new(Self {
            handle,
            shutdown_called: AtomicBool::new(false),
        })
    }

    fn handle(&self) -> O::Handle {
        self.handle
    }

    fn shutdown_once(&self) {
        if !self.shutdown_called.swap(true, Ordering::AcqRel) {
            O::shutdown_both(self.handle);
        }
    }

    fn is_shutdown(&self) -> bool {
        self.shutdown_called.load(Ordering::Acquire)
    }
}

impl<O: SocketOps> Drop for SharedSocket<O> {
    fn drop(&mut self) {
        self.shutdown_once();
        O::close(self.handle);
    }
}

/// Formats a Windows `BLUETOOTH_ADDRESS.ullLong` (48-bit little-endian) into `AA:BB:CC:DD:EE:FF`.
pub fn format_bt_mac(ull: u64) -> String {
    let b = ull.to_le_bytes();
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        b[5], b[4], b[3], b[2], b[1], b[0]
    )
}

/// Extracts complete `\n`-delimited NDJSON frames from `pending`, enforcing `MAX_RFCOMM_LINE_BYTES`.
pub fn drain_ndjson_lines(pending: &mut Vec<u8>, chunk: &[u8]) -> Result<Vec<String>, &'static str> {
    let mut lines = Vec::new();
    for &byte in chunk {
        if byte == b'\n' {
            let trimmed = if pending.last() == Some(&b'\r') {
                &pending[..pending.len() - 1]
            } else {
                &pending[..]
            };
            let line = std::str::from_utf8(trimmed)
                .map_err(|_| "INVALID_UTF8")?
                .trim()
                .to_string();
            pending.clear();
            if !line.is_empty() {
                lines.push(line);
            }
        } else {
            if pending.len() >= MAX_RFCOMM_LINE_BYTES {
                pending.clear();
                return Err("FRAME_TOO_LARGE");
            }
            pending.push(byte);
        }
    }
    Ok(lines)
}

/// Queries the first local Bluetooth radio on Windows via `BluetoothFindFirstRadio`.
pub fn query_local_bluetooth_adapter(active_channel: Option<u32>) -> BluetoothAdapterStatusDto {
    #[cfg(windows)]
    {
        use std::mem::size_of;
        use windows::Win32::Devices::Bluetooth::{
            BluetoothFindFirstRadio, BluetoothFindRadioClose, BluetoothGetRadioInfo,
            BLUETOOTH_FIND_RADIO_PARAMS, BLUETOOTH_RADIO_INFO,
        };
        use windows::Win32::Foundation::{CloseHandle, HANDLE};

        unsafe {
            let params = BLUETOOTH_FIND_RADIO_PARAMS {
                dwSize: size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
            };
            let mut radio_handle = HANDLE::default();
            let Ok(find_handle) = BluetoothFindFirstRadio(&params, &mut radio_handle) else {
                return BluetoothAdapterStatusDto {
                    available: false,
                    adapter_name: None,
                    address: None,
                    service_uuid: DESKDECK_BT_SERVICE_UUID.to_string(),
                    rfcomm_channel: active_channel,
                };
            };

            let mut info = BLUETOOTH_RADIO_INFO {
                dwSize: size_of::<BLUETOOTH_RADIO_INFO>() as u32,
                ..Default::default()
            };
            let status = BluetoothGetRadioInfo(radio_handle, &mut info);
            let _ = CloseHandle(radio_handle);
            let _ = BluetoothFindRadioClose(find_handle);

            if status == 0 {
                let end = info
                    .szName
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(info.szName.len());
                let name = String::from_utf16_lossy(&info.szName[..end])
                    .trim()
                    .to_string();
                let mac = format_bt_mac(info.address.Anonymous.ullLong);
                return BluetoothAdapterStatusDto {
                    available: true,
                    adapter_name: if name.is_empty() { None } else { Some(name) },
                    address: Some(mac),
                    service_uuid: DESKDECK_BT_SERVICE_UUID.to_string(),
                    rfcomm_channel: active_channel,
                };
            }

            BluetoothAdapterStatusDto {
                available: true,
                adapter_name: None,
                address: None,
                service_uuid: DESKDECK_BT_SERVICE_UUID.to_string(),
                rfcomm_channel: active_channel,
            }
        }
    }

    #[cfg(not(windows))]
    {
        BluetoothAdapterStatusDto {
            available: false,
            adapter_name: None,
            address: None,
            service_uuid: DESKDECK_BT_SERVICE_UUID.to_string(),
            rfcomm_channel: active_channel,
        }
    }
}

struct BtClientCountGuard {
    deps: BridgeRuntimeDeps,
    session_id: u64,
}

impl Drop for BtClientCountGuard {
    fn drop(&mut self) {
        self.deps.session_registry.unregister(self.session_id);
        self.deps.active_clients.fetch_sub(1, Ordering::AcqRel);
        if let Ok(cfg) = self.deps.config.try_read() {
            self.deps.emit_status(cfg.transport, cfg.port, None);
        }
    }
}

/// Core async DeskDeck v1.2 session loop over NDJSON channels (shared by live RFCOMM sockets
/// and deterministic unit tests).
pub(super) async fn run_rfcomm_session(
    mut inbound_rx: mpsc::Receiver<String>,
    outbound_tx: mpsc::Sender<String>,
    deps: BridgeRuntimeDeps,
    peer_key: String,
) {
    // 0. Check per-peer auth rate limit before accepting an auth handshake
    let now = Instant::now();
    if let Err(retry_after) = deps.check_auth_rate_limit(&peer_key, now) {
        let retry_secs = super::retry_after_secs(retry_after);
        let _ = outbound_tx
            .send(
                serde_json::json!({
                    "type": "auth_ack",
                    "ok": false,
                    "error": "RATE_LIMITED",
                    "retryAfterSecs": retry_secs,
                })
                .to_string(),
            )
            .await;
        deps.record_auth_rejected_audit("DeskDeck-BT", "BT_RATE_LIMITED", now);
        return;
    }

    // 1. Mandatory first-frame Bearer token handshake within RFCOMM_AUTH_TIMEOUT
    let first_line = match tokio::time::timeout(RFCOMM_AUTH_TIMEOUT, inbound_rx.recv()).await {
        Ok(Some(line)) => line,
        _ => {
            let now = Instant::now();
            deps.record_auth_failure(&peer_key, now);
            deps.record_auth_rejected_audit("DeskDeck-BT", "BT_AUTH_TIMEOUT", now);
            return;
        }
    };

    let auth_val = match serde_json::from_str::<serde_json::Value>(&first_line) {
        Ok(v) => v,
        Err(_) => {
            let now = Instant::now();
            deps.record_auth_failure(&peer_key, now);
            let _ = outbound_tx
                .send(
                    serde_json::json!({
                        "type": "auth_ack",
                        "ok": false,
                        "error": "INVALID_AUTH_JSON"
                    })
                    .to_string(),
                )
                .await;
            deps.record_auth_rejected_audit("DeskDeck-BT", "BT_INVALID_AUTH_JSON", now);
            return;
        }
    };

    let is_auth_type = auth_val.get("type").and_then(|v| v.as_str()) == Some("auth");
    let provided_token = auth_val
        .get("token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let persisted = deps.config.read().await.clone();
    // SEC-M9: Fail closed if Bridge was disabled or switched away from Bluetooth during pre-auth window.
    if !persisted.enabled
        || persisted.transport != crate::android_bridge::AndroidTransportMode::BluetoothRfcomm
    {
        let _ = outbound_tx
            .send(
                serde_json::json!({
                    "type": "auth_ack",
                    "ok": false,
                    "error": "BRIDGE_DISABLED"
                })
                .to_string(),
            )
            .await;
        return;
    }
    let auth_ctx = if is_auth_type {
        authenticate_bearer_token(&deps, &persisted, provided_token).ok()
    } else {
        None
    };

    let Some(auth_ctx) = auth_ctx else {
        let now = Instant::now();
        deps.record_auth_failure(&peer_key, now);
        let _ = outbound_tx
            .send(
                serde_json::json!({
                    "type": "auth_ack",
                    "ok": false,
                    "error": "UNAUTHORIZED"
                })
                .to_string(),
            )
            .await;
        deps.record_auth_rejected_audit("DeskDeck-BT", "BT_UNAUTHORIZED", now);
        return;
    };

    deps.record_auth_success(&peer_key);

    if outbound_tx
        .send(
            serde_json::json!({
                "type": "auth_ack",
                "ok": true,
                "protocolVersion": "1.2",
                "bindMode": "bluetooth_rfcomm",
                "timestampMs": unix_timestamp_ms().max(0) as u64,
            })
            .to_string(),
        )
        .await
        .is_err()
    {
        return;
    }

    // 2. Authenticated session — register in session registry, count active client, and run loop
    let (session_id, mut shutdown_rx) = deps
        .session_registry
        .register(auth_ctx.device_id().map(str::to_string));
    deps.active_clients.fetch_add(1, Ordering::AcqRel);
    let current_cfg = deps.config.read().await.clone();
    deps.emit_status(current_cfg.transport, current_cfg.port, None);
    let _guard = BtClientCountGuard {
        deps: deps.clone(),
        session_id,
    };

    let mut session = WsClientSessionState::new(session_id, &auth_ctx);
    let mut broadcast_rx = deps.outbound_tx.subscribe();
    let mut broadcast_open = true;

    let mut metrics_ticker = tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_millis(800),
        Duration::from_millis(session.metrics_interval_ms),
    );
    metrics_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = &mut shutdown_rx => {
                let _ = outbound_tx
                    .send(
                        serde_json::json!({
                            "type": "session_revoked",
                            "reason": "device_revoked",
                        })
                        .to_string(),
                    )
                    .await;
                break;
            }
            maybe_line = inbound_rx.recv() => {
                let Some(text) = maybe_line else {
                    break;
                };

                // Lightweight RFCOMM heartbeat (`{"type":"ping"}` -> `{"type":"pong"}`)
                if let Ok(raw) = serde_json::from_str::<serde_json::Value>(&text) {
                    if raw.get("type").and_then(|v| v.as_str()) == Some("ping") {
                        let pong = serde_json::json!({
                            "type": "pong",
                            "timestampMs": unix_timestamp_ms().max(0) as u64,
                        })
                        .to_string();
                        if outbound_tx.send(pong).await.is_err() {
                            return;
                        }
                        continue;
                    }
                }

                let parsed: BridgeInboundMessage = match serde_json::from_str(&text) {
                    Ok(msg) => msg,
                    Err(err) => {
                        let ack = BridgeAck::failure(
                            "unknown",
                            "parse_error",
                            format!("Invalid message JSON: {err}"),
                            unix_timestamp_ms().max(0) as u64,
                        );
                        if let Ok(json) = serde_json::to_string(&ack) {
                            let _ = outbound_tx.send(json).await;
                        }
                        continue;
                    }
                };

                let result = process_inbound_message(&deps, &mut session, parsed).await;
                if result.interval_changed {
                    metrics_ticker = tokio::time::interval_at(
                        tokio::time::Instant::now() + Duration::from_millis(session.metrics_interval_ms),
                        Duration::from_millis(session.metrics_interval_ms),
                    );
                    metrics_ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                }
                for reply in result.outbound_json {
                    if outbound_tx.send(reply).await.is_err() {
                        return;
                    }
                }
            }
            recv_res = broadcast_rx.recv(), if broadcast_open => {
                match recv_res {
                    Ok(msg) => {
                        let cfg = deps.config.read().await.clone();
                        let parsed_val = serde_json::from_str::<serde_json::Value>(&msg).ok();
                        let msg_type = parsed_val
                            .as_ref()
                            .and_then(|v| v.get("type"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");

                        let required_cap = required_capability_for_outbound_type(msg_type);
                        if let Some(cap) = required_cap {
                            if !session.allows(&cfg, cap) {
                                continue;
                            }
                        } else if !session.hello_negotiated {
                            continue;
                        }

                        if msg_type == "agent_prompt_resolved" {
                            if let Some(pid) = parsed_val
                                .as_ref()
                                .and_then(|v| v.get("promptId"))
                                .and_then(|v| v.as_str())
                            {
                                if session.locally_sent_resolved.remove(pid) {
                                    continue;
                                }
                            }
                        }
                        if msg_type == "media" {
                            session.last_media_snapshot = Some(deps.media_service.now_playing());
                        } else if msg_type == "audio" {
                            session.last_audio_json = Some(msg.clone());
                        }
                        if outbound_tx.send(msg).await.is_err() {
                            return;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => {
                        broadcast_open = false;
                    }
                }
            }
            _ = metrics_ticker.tick() => {
                for frame in collect_live_tick_frames(&deps, &mut session).await {
                    if outbound_tx.send(frame).await.is_err() {
                        return;
                    }
                }
            }
        }
    }
}

pub struct BtRfcommListenerHandle {
    channel: u32,
    stop_flag: Arc<AtomicBool>,
    listener_socket_raw: Arc<AtomicUsize>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl BtRfcommListenerHandle {
    pub fn channel(&self) -> u32 {
        self.channel
    }

    pub fn is_finished(&self) -> bool {
        self.join_handle
            .as_ref()
            .map(|h| h.is_finished())
            .unwrap_or(true)
    }

    #[cfg(windows)]
    pub fn start(
        runtime: tokio::runtime::Handle,
        deps: BridgeRuntimeDeps,
    ) -> Result<Self, String> {
        use std::mem::size_of;
        use std::sync::OnceLock;
        use windows::core::{GUID, PWSTR};
        use windows::Win32::Devices::Bluetooth::{
            SOL_RFCOMM, SO_BTH_AUTHENTICATE, SO_BTH_ENCRYPT,
        };
        use windows::Win32::Networking::WinSock::{
            accept, bind, closesocket, getsockname, listen, recv, send, setsockopt, shutdown,
            socket, WSAGetLastError, WSASetServiceW, WSAStartup, CSADDR_INFO, INVALID_SOCKET,
            RNRSERVICE_DELETE, RNRSERVICE_REGISTER, SD_BOTH, SEND_RECV_FLAGS, SOCKADDR, SOCKET,
            SOCKET_ADDRESS, SOCKET_ERROR, SOCK_STREAM, WSADATA, WSAQUERYSETW,
        };

        const _: () = assert!(SOL_RFCOMM as i32 == SOL_RFCOMM_LEVEL);
        const _: () = assert!(SO_BTH_AUTHENTICATE as i32 == SO_BTH_AUTHENTICATE_OPT);
        const _: () = assert!(SO_BTH_ENCRYPT as i32 == SO_BTH_ENCRYPT_OPT);

        struct WinSockOps;
        impl SocketOps for WinSockOps {
            type Handle = SOCKET;

            fn shutdown_both(handle: Self::Handle) {
                unsafe {
                    let _ = shutdown(handle, SD_BOTH);
                }
            }

            fn close(handle: Self::Handle) {
                unsafe {
                    let _ = closesocket(handle);
                }
            }
        }

        const AF_BTH: i32 = 32;
        const BTHPROTO_RFCOMM: i32 = 3;
        const NS_BTH: u32 = 16;
        const BT_PORT_ANY: u32 = 0xFFFF_FFFF;

        /// Exact 30-byte Win32 `SOCKADDR_BTH` layout (`ws2bth.h`).
        #[repr(C, packed)]
        #[derive(Clone, Copy)]
        struct SockAddrBth {
            address_family: u16,
            bt_addr: u64,
            service_class_id: GUID,
            port: u32,
        }

        const LUIXIANG_BT_GUID: GUID = GUID::from_values(
            0x94f3_9d29,
            0x7d6d,
            0x437d,
            [0x97, 0x3b, 0xfb, 0xa3, 0x9e, 0x49, 0xd4, 0xee],
        );

        static WSA_INIT: OnceLock<Result<(), i32>> = OnceLock::new();
        let wsa_res = WSA_INIT.get_or_init(|| unsafe {
            let mut data = WSADATA::default();
            let code = WSAStartup(0x0202, &mut data);
            if code == 0 {
                Ok(())
            } else {
                Err(code)
            }
        });
        if let Err(code) = wsa_res {
            return Err(format!("BRIDGE_BT_WSA_ERROR: WSAStartup failed ({code})"));
        }

        // Helper to register/delete the SDP record for `local_addr`.
        unsafe fn set_sdp_service(local_addr: &SockAddrBth, register: bool) -> Result<(), i32> {
            let mut addr_copy = *local_addr;
            let mut guid = LUIXIANG_BT_GUID;
            let mut instance_name: Vec<u16> = DESKDECK_BT_SERVICE_NAME
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut csaddr = CSADDR_INFO {
                LocalAddr: SOCKET_ADDRESS {
                    lpSockaddr: (&mut addr_copy as *mut SockAddrBth).cast::<SOCKADDR>(),
                    iSockaddrLength: size_of::<SockAddrBth>() as i32,
                },
                RemoteAddr: SOCKET_ADDRESS::default(),
                iSocketType: SOCK_STREAM.0 as i32,
                iProtocol: BTHPROTO_RFCOMM,
            };
            let query = WSAQUERYSETW {
                dwSize: size_of::<WSAQUERYSETW>() as u32,
                lpszServiceInstanceName: PWSTR(instance_name.as_mut_ptr()),
                lpServiceClassId: &mut guid,
                dwNameSpace: NS_BTH,
                dwNumberOfCsAddrs: 1,
                lpcsaBuffer: &mut csaddr,
                ..Default::default()
            };
            let op = if register {
                RNRSERVICE_REGISTER
            } else {
                RNRSERVICE_DELETE
            };
            let res = WSASetServiceW(&query, op, 0);
            if res == SOCKET_ERROR {
                Err(WSAGetLastError().0)
            } else {
                Ok(())
            }
        }

        let (listen_sock, local_addr, assigned_channel) = unsafe {
            let sock = socket(AF_BTH, SOCK_STREAM, BTHPROTO_RFCOMM).map_err(|e| {
                format!(
                    "BRIDGE_BT_UNAVAILABLE: No se pudo crear socket Bluetooth RFCOMM ({e}). Verifica que el Bluetooth de Windows esté encendido."
                )
            })?;

            // Fail closed: require Bluetooth link-layer authentication and encryption
            // before binding, listening, or publishing the SDP record.
            if let Err(err) = configure_rfcomm_link_security(|level, optname, optval| {
                if setsockopt(sock, level, optname, Some(optval)) == SOCKET_ERROR {
                    Err(WSAGetLastError().0)
                } else {
                    Ok(())
                }
            }) {
                let _ = closesocket(sock);
                return Err(err);
            }

            let bind_addr = SockAddrBth {
                address_family: AF_BTH as u16,
                bt_addr: 0,
                service_class_id: GUID::zeroed(),
                port: BT_PORT_ANY,
            };
            if bind(
                sock,
                (&bind_addr as *const SockAddrBth).cast::<SOCKADDR>(),
                size_of::<SockAddrBth>() as i32,
            ) == SOCKET_ERROR
            {
                let code = WSAGetLastError().0;
                let _ = closesocket(sock);
                return Err(format!(
                    "BRIDGE_BT_BIND_ERROR: No se pudo enlazar RFCOMM (WSA {code})."
                ));
            }

            let mut bound_addr = bind_addr;
            let mut bound_len = size_of::<SockAddrBth>() as i32;
            if getsockname(
                sock,
                (&mut bound_addr as *mut SockAddrBth).cast::<SOCKADDR>(),
                &mut bound_len,
            ) == SOCKET_ERROR
            {
                let code = WSAGetLastError().0;
                let _ = closesocket(sock);
                return Err(format!(
                    "BRIDGE_BT_BIND_ERROR: getsockname RFCOMM falló (WSA {code})."
                ));
            }

            if listen(sock, 4) == SOCKET_ERROR {
                let code = WSAGetLastError().0;
                let _ = closesocket(sock);
                return Err(format!(
                    "BRIDGE_BT_LISTEN_ERROR: listen RFCOMM falló (WSA {code})."
                ));
            }

            if let Err(code) = set_sdp_service(&bound_addr, true) {
                let _ = closesocket(sock);
                return Err(format!(
                    "BRIDGE_BT_SDP_ERROR: No se pudo publicar el servicio SDP de Bluetooth (WSA {code})."
                ));
            }

            let ch = bound_addr.port;
            (sock, bound_addr, ch)
        };

        let stop_flag = Arc::new(AtomicBool::new(false));
        let listener_socket_raw = Arc::new(AtomicUsize::new(listen_sock.0));
        let stop_bg = Arc::clone(&stop_flag);
        let raw_bg = Arc::clone(&listener_socket_raw);
        let deps_bg = deps.clone();
        let conn_semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_BT_CLIENTS));

        let join_handle = std::thread::Builder::new()
            .name("luixiang-bt-rfcomm-accept".to_string())
            .spawn(move || {
                loop {
                    if stop_bg.load(Ordering::Acquire) {
                        break;
                    }
                    let mut remote_addr = SockAddrBth {
                        address_family: AF_BTH as u16,
                        bt_addr: 0,
                        service_class_id: GUID::zeroed(),
                        port: 0,
                    };
                    let mut remote_len = size_of::<SockAddrBth>() as i32;
                    let client_sock = match unsafe {
                        accept(
                            listen_sock,
                            Some((&mut remote_addr as *mut SockAddrBth).cast::<SOCKADDR>()),
                            Some(&mut remote_len),
                        )
                    } {
                        Ok(s) if s != INVALID_SOCKET => s,
                        _ => {
                            if stop_bg.load(Ordering::Acquire) {
                                break;
                            }
                            std::thread::sleep(Duration::from_millis(80));
                            continue;
                        }
                    };

                    let bt_addr_raw = { remote_addr.bt_addr };
                    let peer_key = if bt_addr_raw != 0 {
                        format!("bt:{}", format_bt_mac(bt_addr_raw))
                    } else {
                        "bt:unknown".to_string()
                    };

                    let shared_sock = SharedSocket::<WinSockOps>::new(client_sock);
                    let Ok(permit) = conn_semaphore.clone().try_acquire_owned() else {
                        drop(shared_sock);
                        continue;
                    };

                    let (in_tx, in_rx) = mpsc::channel::<String>(128);
                    let (out_tx, mut out_rx) = mpsc::channel::<String>(128);
                    let rx_sock = Arc::clone(&shared_sock);
                    let tx_sock = Arc::clone(&shared_sock);
                    let session_sock = shared_sock;

                    // Blocking reader thread -> NDJSON lines into `in_tx`
                    let _ = std::thread::Builder::new()
                        .name("luixiang-bt-rfcomm-rx".to_string())
                        .spawn(move || {
                            let mut buf = [0u8; 4096];
                            let mut pending = Vec::with_capacity(1024);
                            loop {
                                if rx_sock.is_shutdown() {
                                    break;
                                }
                                let n =
                                    unsafe { recv(rx_sock.handle(), &mut buf, SEND_RECV_FLAGS(0)) };
                                if n <= 0 {
                                    break;
                                }
                                match drain_ndjson_lines(&mut pending, &buf[..n as usize]) {
                                    Ok(lines) => {
                                        for line in lines {
                                            if in_tx.blocking_send(line).is_err() {
                                                rx_sock.shutdown_once();
                                                break;
                                            }
                                        }
                                    }
                                    Err(_) => {
                                        rx_sock.shutdown_once();
                                        break;
                                    }
                                }
                            }
                            rx_sock.shutdown_once();
                        });

                    // Blocking writer thread <- JSON lines from `out_rx`
                    let _ = std::thread::Builder::new()
                        .name("luixiang-bt-rfcomm-tx".to_string())
                        .spawn(move || {
                            while let Some(mut line) = out_rx.blocking_recv() {
                                if tx_sock.is_shutdown() {
                                    break;
                                }
                                line.push('\n');
                                let bytes = line.as_bytes();
                                let mut written = 0usize;
                                while written < bytes.len() {
                                    let n = unsafe {
                                        send(
                                            tx_sock.handle(),
                                            &bytes[written..],
                                            SEND_RECV_FLAGS(0),
                                        )
                                    };
                                    if n <= 0 {
                                        tx_sock.shutdown_once();
                                        break;
                                    }
                                    written += n as usize;
                                }
                                if tx_sock.is_shutdown() {
                                    break;
                                }
                            }
                            tx_sock.shutdown_once();
                        });

                    let session_deps = deps_bg.clone();
                    runtime.spawn(async move {
                        let _permit = permit;
                        run_rfcomm_session(in_rx, out_tx, session_deps, peer_key).await;
                        session_sock.shutdown_once();
                    });
                }

                // Cleanup SDP record & listener socket on exit
                unsafe {
                    let _ = set_sdp_service(&local_addr, false);
                    let raw = raw_bg.swap(INVALID_SOCKET.0, Ordering::AcqRel);
                    if raw != INVALID_SOCKET.0 {
                        let _ = closesocket(SOCKET(raw));
                    }
                }
                deps_bg.listening.store(false, Ordering::Release);
                deps_bg.active_clients.store(0, Ordering::Release);
            })
            .map_err(|e| format!("BRIDGE_BT_THREAD_ERROR: {e}"))?;

        Ok(Self {
            channel: assigned_channel,
            stop_flag,
            listener_socket_raw,
            join_handle: Some(join_handle),
        })
    }

    #[cfg(not(windows))]
    pub fn start(
        _runtime: tokio::runtime::Handle,
        _deps: BridgeRuntimeDeps,
    ) -> Result<Self, String> {
        Err("BRIDGE_BT_UNAVAILABLE: Bluetooth RFCOMM solo está disponible en Windows.".to_string())
    }

    pub fn shutdown(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        #[cfg(windows)]
        {
            use windows::Win32::Networking::WinSock::{closesocket, INVALID_SOCKET, SOCKET};
            let raw = self
                .listener_socket_raw
                .swap(INVALID_SOCKET.0, Ordering::AcqRel);
            if raw != INVALID_SOCKET.0 {
                unsafe {
                    let _ = closesocket(SOCKET(raw));
                }
            }
        }
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for BtRfcommListenerHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::android_bridge::AndroidTransportMode;
    use crate::command_bus::{ApprovalCoordinator, RuntimeEventSink};
    use crate::hardware_audio::StayAwakeManager;
    use crate::media_service::MediaServiceHandle;
    use crate::storage::{LocalDatabase, PersistedAndroidBridgeConfig};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, AtomicU64};
    use std::sync::Mutex;
    use tokio::sync::RwLock;
    use zeroize::Zeroizing;

    struct NoopEventSink;
    impl RuntimeEventSink for NoopEventSink {
        fn emit_json(&self, _event: &str, _payload: serde_json::Value) {}
    }

    static TEST_DB_SEQ: AtomicU64 = AtomicU64::new(1);

    fn make_bt_test_deps(token: &str) -> BridgeRuntimeDeps {
        let mut cfg = PersistedAndroidBridgeConfig::default();
        cfg.enabled = true;
        cfg.transport = AndroidTransportMode::BluetoothRfcomm;
        let seq = TEST_DB_SEQ.fetch_add(1, Ordering::Relaxed);
        let db_path = std::env::temp_dir().join(format!("luixiang_bt_test_{}_{}.db", std::process::id(), seq));
        let _ = std::fs::remove_file(&db_path);
        let db = LocalDatabase::open(&db_path).expect("sqlite test db");
        let (outbound_tx, _) = broadcast::channel(64);
        let tok = token.to_string();
        let stay_awake_active = Arc::new(AtomicBool::new(false));
        BridgeRuntimeDeps {
            config: Arc::new(RwLock::new(cfg)),
            shell_style: Arc::new(RwLock::new("notch".to_string())),
            db: Arc::new(Mutex::new(db)),
            approval: Arc::new(ApprovalCoordinator::new()),
            auto_deny_on_session_lock: Arc::new(AtomicBool::new(true)),
            outbound_tx,
            stay_awake_active: Arc::clone(&stay_awake_active),
            stay_awake_manager: StayAwakeManager::mock_for_tests(stay_awake_active),
            media_service: MediaServiceHandle::mock_for_tests(Default::default()),
            pomodoro_state: Arc::new(Mutex::new(Default::default())),
            prev_cpu: Arc::new(Mutex::new(None)),
            active_clients: Arc::new(AtomicU32::new(0)),
            listening: Arc::new(AtomicBool::new(true)),
            last_now_playing: Arc::new(RwLock::new(None)),
            events: Arc::new(NoopEventSink),
            token_reader: Arc::new(move || Some(Zeroizing::new(tok.clone()))),
            hmac_key_reader: Arc::new(|| Some(Zeroizing::new(b"bt-test-master-hmac-key-32bytes!".to_vec()))),
            session_registry: Arc::new(super::super::ActiveSessionRegistry::new()),
            on_device_paired: None,
            certs_dir: PathBuf::from("."),
            qr_session: Arc::new(Mutex::new(None)),
            auth_reject_limiter: Arc::new(Mutex::new(super::super::AuthRejectAuditLimiter::new())),
            auth_rate_limiter: Arc::new(Mutex::new(super::super::AuthRateLimiter::new())),
        }
    }

    #[test]
    fn format_bt_mac_formats_little_endian_u64() {
        assert_eq!(format_bt_mac(0x0000_AABB_CCDD_EEFF), "AA:BB:CC:DD:EE:FF");
    }

    #[test]
    fn ndjson_framing_splits_and_rejects_oversized_line() {
        let mut pending = Vec::new();
        let l1 = drain_ndjson_lines(&mut pending, b"{\"type\":\"ping\"}\r\n{\"type\":\"he")
            .expect("valid partial");
        assert_eq!(l1, vec!["{\"type\":\"ping\"}"]);
        let l2 = drain_ndjson_lines(&mut pending, b"llo\"}\n").expect("valid completion");
        assert_eq!(l2, vec!["{\"type\":\"hello\"}"]);

        let oversized = vec![b'a'; MAX_RFCOMM_LINE_BYTES + 1];
        assert_eq!(
            drain_ndjson_lines(&mut pending, &oversized),
            Err("FRAME_TOO_LARGE")
        );
    }

    #[tokio::test]
    async fn rfcomm_auth_hello_and_ping_roundtrip() {
        let deps = make_bt_test_deps("bt-secret-token-123");
        let (in_tx, in_rx) = mpsc::channel(16);
        let (out_tx, mut out_rx) = mpsc::channel(16);

        let task = tokio::spawn(run_rfcomm_session(
            in_rx,
            out_tx,
            deps,
            "bt:AA:BB:CC:DD:EE:01".to_string(),
        ));

        in_tx
            .send(r#"{"type":"auth","token":"bt-secret-token-123"}"#.to_string())
            .await
            .unwrap();
        let auth_ack: serde_json::Value =
            serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(auth_ack["type"], "auth_ack");
        assert_eq!(auth_ack["ok"], true);
        assert_eq!(auth_ack["bindMode"], "bluetooth_rfcomm");

        in_tx.send(r#"{"type":"ping"}"#.to_string()).await.unwrap();
        let pong: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(pong["type"], "pong");

        in_tx
            .send(
                r#"{"type":"hello","client":"DeskDeck-Android","protocolVersion":"1.2","capabilities":["system_stats","media_lyrics"]}"#
                    .to_string(),
            )
            .await
            .unwrap();
        let hello_ack: serde_json::Value =
            serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(hello_ack["type"], "hello_ack");
        assert_eq!(hello_ack["bindMode"], "bluetooth_rfcomm");

        drop(in_tx);
        task.await.unwrap();
    }

    #[tokio::test]
    async fn rfcomm_rejects_invalid_token_and_closes() {
        let deps = make_bt_test_deps("correct-token");
        let (in_tx, in_rx) = mpsc::channel(16);
        let (out_tx, mut out_rx) = mpsc::channel(16);

        let task = tokio::spawn(run_rfcomm_session(
            in_rx,
            out_tx,
            deps,
            "bt:AA:BB:CC:DD:EE:02".to_string(),
        ));
        in_tx
            .send(r#"{"type":"auth","token":"wrong-token"}"#.to_string())
            .await
            .unwrap();

        let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(resp["type"], "auth_ack");
        assert_eq!(resp["ok"], false);
        assert_eq!(resp["error"], "UNAUTHORIZED");

        task.await.unwrap();
    }

    #[tokio::test]
    async fn rfcomm_rejects_command_before_auth() {
        let deps = make_bt_test_deps("correct-token");
        let (in_tx, in_rx) = mpsc::channel(16);
        let (out_tx, mut out_rx) = mpsc::channel(16);

        let task = tokio::spawn(run_rfcomm_session(
            in_rx,
            out_tx,
            deps,
            "bt:AA:BB:CC:DD:EE:03".to_string(),
        ));
        in_tx
            .send(r#"{"type":"hello","client":"Intruder","protocolVersion":"1.2"}"#.to_string())
            .await
            .unwrap();

        let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(resp["type"], "auth_ack");
        assert_eq!(resp["ok"], false);
        assert_eq!(resp["error"], "UNAUTHORIZED");

        task.await.unwrap();
    }

    fn mock_socket_registry() -> &'static Mutex<std::collections::HashMap<usize, (usize, usize)>> {
        static REGISTRY: std::sync::OnceLock<
            Mutex<std::collections::HashMap<usize, (usize, usize)>>,
        > = std::sync::OnceLock::new();
        REGISTRY.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
    }

    fn next_mock_socket_id() -> usize {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        mock_socket_registry()
            .lock()
            .unwrap()
            .insert(id, (0, 0));
        id
    }

    fn mock_socket_counts(id: usize) -> (usize, usize) {
        *mock_socket_registry()
            .lock()
            .unwrap()
            .get(&id)
            .expect("registered mock socket id")
    }

    struct MockSocketOps;
    impl SocketOps for MockSocketOps {
        type Handle = usize;

        fn shutdown_both(handle: Self::Handle) {
            if let Some(entry) = mock_socket_registry().lock().unwrap().get_mut(&handle) {
                entry.0 += 1;
            }
        }

        fn close(handle: Self::Handle) {
            if let Some(entry) = mock_socket_registry().lock().unwrap().get_mut(&handle) {
                entry.1 += 1;
            }
        }
    }

    #[test]
    fn shared_socket_shuts_down_idempotently_and_closes_once_on_last_drop() {
        let id = next_mock_socket_id();
        let rx_sock = SharedSocket::<MockSocketOps>::new(id);
        let tx_sock = Arc::clone(&rx_sock);
        let session_sock = Arc::clone(&rx_sock);

        assert_eq!(rx_sock.handle(), id);
        assert!(!rx_sock.is_shutdown());
        assert_eq!(mock_socket_counts(id), (0, 0));

        // Multiple shutdown calls across clones execute shutdown_both only once and never close.
        session_sock.shutdown_once();
        tx_sock.shutdown_once();
        rx_sock.shutdown_once();
        assert!(rx_sock.is_shutdown());
        assert_eq!(mock_socket_counts(id), (1, 0));

        // Dropping non-final clones must not invoke close.
        drop(session_sock);
        assert_eq!(mock_socket_counts(id), (1, 0));
        drop(tx_sock);
        assert_eq!(mock_socket_counts(id), (1, 0));

        // Dropping the last reference invokes close exactly once without re-running shutdown.
        drop(rx_sock);
        assert_eq!(mock_socket_counts(id), (1, 1));
    }

    #[test]
    fn shared_socket_drop_shuts_down_and_closes_once_without_explicit_shutdown() {
        let id = next_mock_socket_id();
        let sock = SharedSocket::<MockSocketOps>::new(id);
        assert_eq!(mock_socket_counts(id), (0, 0));

        drop(sock);
        assert_eq!(mock_socket_counts(id), (1, 1));
    }

    #[test]
    fn shared_socket_concurrent_threads_shutdown_once_and_close_once() {
        let id = next_mock_socket_id();
        let sock = SharedSocket::<MockSocketOps>::new(id);
        let barrier = Arc::new(std::sync::Barrier::new(3));

        let mut handles = Vec::new();
        for _ in 0..3 {
            let s = Arc::clone(&sock);
            let b = Arc::clone(&barrier);
            handles.push(std::thread::spawn(move || {
                b.wait();
                s.shutdown_once();
                s.shutdown_once();
            }));
        }
        drop(sock);

        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(mock_socket_counts(id), (1, 1));
    }

    #[test]
    fn configure_rfcomm_link_security_enables_auth_and_encrypt_in_order() {
        let mut calls = Vec::new();
        let res = configure_rfcomm_link_security(|level, optname, optval| {
            calls.push((level, optname, optval.to_vec()));
            Ok(())
        });
        assert!(res.is_ok());
        assert_eq!(
            calls,
            vec![
                (
                    SOL_RFCOMM_LEVEL,
                    SO_BTH_AUTHENTICATE_OPT,
                    1u32.to_ne_bytes().to_vec()
                ),
                (
                    SOL_RFCOMM_LEVEL,
                    SO_BTH_ENCRYPT_OPT,
                    1u32.to_ne_bytes().to_vec()
                ),
            ]
        );
    }

    #[test]
    fn configure_rfcomm_link_security_fails_closed_on_auth_or_encrypt_error() {
        let mut calls_on_auth_err = 0usize;
        let auth_err = configure_rfcomm_link_security(|_, optname, _| {
            calls_on_auth_err += 1;
            if optname == SO_BTH_AUTHENTICATE_OPT {
                Err(10042)
            } else {
                Ok(())
            }
        })
        .expect_err("must fail closed when SO_BTH_AUTHENTICATE fails");
        assert_eq!(calls_on_auth_err, 1);
        assert!(auth_err.contains("BRIDGE_BT_SECURITY_ERROR"));
        assert!(auth_err.contains("SO_BTH_AUTHENTICATE"));

        let mut calls_on_enc_err = 0usize;
        let enc_err = configure_rfcomm_link_security(|_, optname, _| {
            calls_on_enc_err += 1;
            if optname == SO_BTH_ENCRYPT_OPT {
                Err(10042)
            } else {
                Ok(())
            }
        })
        .expect_err("must fail closed when SO_BTH_ENCRYPT fails");
        assert_eq!(calls_on_enc_err, 2);
        assert!(enc_err.contains("BRIDGE_BT_SECURITY_ERROR"));
        assert!(enc_err.contains("SO_BTH_ENCRYPT"));
    }

    #[tokio::test]
    async fn rfcomm_rate_limits_repeated_failures_per_peer_without_blocking_other_peers() {
        let deps = make_bt_test_deps("correct-bt-token");
        let attacker = "bt:11:22:33:44:55:66".to_string();
        let legit = "bt:AA:BB:CC:DD:EE:FF".to_string();

        for _ in 0..super::super::AUTH_RATE_LIMIT_FAILURE_THRESHOLD {
            let (in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), attacker.clone()));
            in_tx
                .send(r#"{"type":"auth","token":"bad-guess"}"#.to_string())
                .await
                .unwrap();
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["type"], "auth_ack");
            assert_eq!(resp["ok"], false);
            assert_eq!(resp["error"], "UNAUTHORIZED");
            task.await.unwrap();
        }

        {
            let (_in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), attacker.clone()));
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["type"], "auth_ack");
            assert_eq!(resp["ok"], false);
            assert_eq!(resp["error"], "RATE_LIMITED");
            assert!(resp["retryAfterSecs"].as_u64().unwrap_or(0) >= 1);
            task.await.unwrap();
        }

        {
            let (in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), legit.clone()));
            in_tx
                .send(r#"{"type":"auth","token":"correct-bt-token"}"#.to_string())
                .await
                .unwrap();
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["type"], "auth_ack");
            assert_eq!(resp["ok"], true);
            drop(in_tx);
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn rfcomm_successful_auth_resets_failure_counter() {
        let deps = make_bt_test_deps("good-bt-token");
        let peer = "bt:AA:00:00:00:00:01".to_string();

        for _ in 0..(super::super::AUTH_RATE_LIMIT_FAILURE_THRESHOLD - 1) {
            let (in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), peer.clone()));
            in_tx
                .send(r#"{"type":"auth","token":"typo-token"}"#.to_string())
                .await
                .unwrap();
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["error"], "UNAUTHORIZED");
            task.await.unwrap();
        }

        {
            let (in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), peer.clone()));
            in_tx
                .send(r#"{"type":"auth","token":"good-bt-token"}"#.to_string())
                .await
                .unwrap();
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["ok"], true);
            drop(in_tx);
            task.await.unwrap();
        }

        {
            let (in_tx, in_rx) = mpsc::channel(16);
            let (out_tx, mut out_rx) = mpsc::channel(16);
            let task = tokio::spawn(run_rfcomm_session(in_rx, out_tx, deps.clone(), peer.clone()));
            in_tx
                .send(r#"{"type":"auth","token":"typo-again"}"#.to_string())
                .await
                .unwrap();
            let resp: serde_json::Value = serde_json::from_str(&out_rx.recv().await.unwrap()).unwrap();
            assert_eq!(resp["error"], "UNAUTHORIZED");
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn rfcomm_revoking_device_terminates_target_session_immediately_and_preserves_sibling() {
        let deps = make_bt_test_deps("bt-bootstrap-secret");

        let (in_a_tx, in_a_rx) = mpsc::channel(16);
        let (out_a_tx, mut out_a_rx) = mpsc::channel(16);
        let task_a = tokio::spawn(run_rfcomm_session(in_a_rx, out_a_tx, deps.clone(), "bt:AA:00:00:00:00:10".to_string()));
        in_a_tx
            .send(r#"{"type":"auth","token":"bt-bootstrap-secret"}"#.to_string())
            .await
            .unwrap();
        let _ = out_a_rx.recv().await.unwrap();
        in_a_tx
            .send(r#"{"type":"hello","client":"Phone-A","protocolVersion":"1.2","capabilities":["system_stats"]}"#.to_string())
            .await
            .unwrap();
        let hello_a: serde_json::Value = serde_json::from_str(&out_a_rx.recv().await.unwrap()).unwrap();
        let dev_a_id = hello_a["deviceId"].as_str().expect("dev_a_id").to_string();
        let dev_a_tok = hello_a["deviceToken"].as_str().expect("dev_a_tok").to_string();

        let (in_b_tx, in_b_rx) = mpsc::channel(16);
        let (out_b_tx, mut out_b_rx) = mpsc::channel(16);
        let task_b = tokio::spawn(run_rfcomm_session(in_b_rx, out_b_tx, deps.clone(), "bt:AA:00:00:00:00:20".to_string()));
        in_b_tx
            .send(r#"{"type":"auth","token":"bt-bootstrap-secret"}"#.to_string())
            .await
            .unwrap();
        let _ = out_b_rx.recv().await.unwrap();
        in_b_tx
            .send(r#"{"type":"hello","client":"Tablet-B","protocolVersion":"1.2","capabilities":["system_stats"]}"#.to_string())
            .await
            .unwrap();
        let hello_b: serde_json::Value = serde_json::from_str(&out_b_rx.recv().await.unwrap()).unwrap();
        let dev_b_id = hello_b["deviceId"].as_str().expect("dev_b_id").to_string();
        let dev_b_tok = hello_b["deviceToken"].as_str().expect("dev_b_tok").to_string();

        assert_ne!(dev_a_id, dev_b_id);
        assert_ne!(dev_a_tok, dev_b_tok);
        assert_eq!(deps.active_clients.load(Ordering::Acquire), 2);

        {
            let mut cfg = deps.config.write().await;
            cfg.paired_devices.retain(|d| d.id != dev_a_id);
        }
        let closed = deps.session_registry.disconnect_device(&dev_a_id);
        assert_eq!(closed, 1);

        let revoked_frame: serde_json::Value = serde_json::from_str(
            &tokio::time::timeout(Duration::from_secs(1), out_a_rx.recv())
                .await
                .expect("revoked frame timeout")
                .expect("revoked frame"),
        )
        .unwrap();
        assert_eq!(revoked_frame["type"], "session_revoked");
        assert_eq!(revoked_frame["reason"], "device_revoked");
        tokio::time::timeout(Duration::from_secs(1), task_a)
            .await
            .expect("task A must exit immediately")
            .unwrap();
        assert_eq!(deps.active_clients.load(Ordering::Acquire), 1);

        let (re_in_tx, re_in_rx) = mpsc::channel(16);
        let (re_out_tx, mut re_out_rx) = mpsc::channel(16);
        let re_task = tokio::spawn(run_rfcomm_session(re_in_rx, re_out_tx, deps.clone(), "bt:AA:00:00:00:00:10".to_string()));
        re_in_tx
            .send(format!(r#"{{"type":"auth","token":"{dev_a_tok}"}}"#))
            .await
            .unwrap();
        let re_resp: serde_json::Value = serde_json::from_str(&re_out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(re_resp["type"], "auth_ack");
        assert_eq!(re_resp["ok"], false);
        assert_eq!(re_resp["error"], "UNAUTHORIZED");
        re_task.await.unwrap();

        let audit_rows = deps.db.lock().unwrap().list_audit("all", "all", 50).unwrap();
        assert!(audit_rows.iter().any(|r| r.action.contains("BT_UNAUTHORIZED")));

        in_b_tx.send(r#"{"type":"ping"}"#.to_string()).await.unwrap();
        let pong: serde_json::Value = serde_json::from_str(&out_b_rx.recv().await.unwrap()).unwrap();
        assert_eq!(pong["type"], "pong");

        let (b2_in_tx, b2_in_rx) = mpsc::channel(16);
        let (b2_out_tx, mut b2_out_rx) = mpsc::channel(16);
        let b2_task = tokio::spawn(run_rfcomm_session(b2_in_rx, b2_out_tx, deps.clone(), "bt:AA:00:00:00:00:21".to_string()));
        b2_in_tx
            .send(format!(r#"{{"type":"auth","token":"{dev_b_tok}"}}"#))
            .await
            .unwrap();
        let b2_ack: serde_json::Value = serde_json::from_str(&b2_out_rx.recv().await.unwrap()).unwrap();
        assert_eq!(b2_ack["ok"], true);
        drop(b2_in_tx);
        b2_task.await.unwrap();

        drop(in_b_tx);
        task_b.await.unwrap();
        assert_eq!(deps.active_clients.load(Ordering::Acquire), 0);
    }
}
