//! Live Opt-In HTTP + WebSocket Android Companion Bridge (`127.0.0.1:8765`, DeskDeck v1.1/v1.2)
//!
//! Security & lifecycle guarantees:
//! - Opens zero sockets when `enabled == false`.
//! - Every `/api/health`, `/api/metrics`, and `/ws` request passes `validate_bridge_request`
//!   with constant-time Bearer token comparison from Windows DPAPI (`luixiang/deskdeck_bridge_token`).
//! - Never accepts `Origin` headers (anti-CSWSH), `?token=` query params, public hosts, or plaintext LAN.
//! - Reconciles bind state idempotently (`reconcile`) so rapid UI toggles never leak ports.
//! - Routes `system_power` and `process_kill` through `command_bus.rs` 120s Notch gate when guarded.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::Serialize;
use tokio::sync::{broadcast, oneshot, RwLock, Semaphore};
use tower::ServiceExt as _;
use zeroize::Zeroizing;

use crate::android_bridge::{
    build_hello_ack, compute_device_token_hash, derive_fallback_hmac_key,
    generate_unique_device_id, mint_device_token, normalize_power_profile,
    query_contains_token_param, validate_bridge_transport_and_extract_bearer, verify_device_token,
    ActiveQrSession, AndroidBridgeConfig, AndroidTransportMode, BluetoothAdapterStatusDto,
    BridgeAck, BridgeGuardError, BridgeInboundMessage, QrPairingSessionDto, DEVICE_TOKEN_PREFIX,
};
use crate::bridge_mdns::{
    detect_lan_host_hint, detect_primary_lan_ipv4, local_mdns_hostname, MdnsAdvertiserHandle,
};
use crate::bridge_tls::{ensure_lan_tls_material, fingerprint_short_prefix};
use crate::command_bus::{
    emit_prompt_resolved, emit_prompt_tick, format_agent_prompt_resolved_ws_json,
    ApprovalCoordinator, ApprovalState, AuditOutcome, CommandChannel, PendingApproval,
    ResolutionSource, ResolveError, TickResult,
};
use crate::hardware_audio::{
    sample_windows_telemetry, set_display_brightness, CpuTimesSample, GsmtcNowPlayingDto,
    StayAwakeManager, StayAwakeStateSnapshot, WindowsTelemetrySnapshot,
};
use crate::media_service::{
    build_audio_mixer_ws_json, build_media_position_tick_ws_json, build_media_ws_json,
    build_media_ws_value, classify_media_change, MediaEmissionKind, MediaServiceHandle,
};
use crate::storage::{
    unix_timestamp_ms, LocalDatabase, PairedAndroidDeviceRecord, PersistedAndroidBridgeConfig,
    StoredNote, StoredShelfItem,
};
use crate::vault;

pub use crate::command_bus::RuntimeEventSink as BridgeEventSink;

mod auth;
mod bt_rfcomm;
mod deps;
mod dispatcher;
mod gate;
mod http_routes;
mod macro_exec;
mod manager;
mod ws;

#[cfg(test)]
mod tests;

pub use auth::{AuthRateLimiter, AuthRejectAuditLimiter};
pub use bt_rfcomm::{query_local_bluetooth_adapter, BtRfcommListenerHandle};
pub use deps::{
    ActiveSessionRegistry, BridgeRuntimeDeps, PeerIpTag, PomodoroStateSnapshot, TlsConnectionTag,
};
pub use http_routes::{
    build_brightness_ws_json, build_devops_ws_json, build_notify_ws_json, build_obs_ws_json,
    build_power_profile_ws_json, DevOpsStatusSnapshot,
};
pub use manager::BridgeServerManager;

use auth::{authorize_http_request, retry_after_secs, BridgeAuthContext, BridgeErrorBody};
use dispatcher::process_inbound_message;
use gate::{push_ack, queue_critical_notch_gate};
use http_routes::{
    build_pomodoro_ws_json, build_stay_awake_ws_json, collect_system_snapshot_json, handle_health,
    handle_metrics, handle_rest_shelf_push, persist_and_emit_shelf_push,
};
use ws::{handle_ws_upgrade, InboundProcessResult, WsClientSessionState};

#[cfg(test)]
use auth::{
    AUTH_RATE_LIMIT_BASE_BACKOFF, AUTH_RATE_LIMIT_FAILURE_THRESHOLD, AUTH_RATE_LIMIT_IDLE_TTL,
    AUTH_RATE_LIMIT_MAX_BACKOFF, AUTH_RATE_LIMIT_MAX_PEERS, AUTH_REJECT_AUDIT_BURST,
    AUTH_REJECT_AUDIT_WINDOW,
};
#[cfg(test)]
use dispatcher::inbound_request_meta;
#[cfg(test)]
use http_routes::build_system_snapshot_json;
#[cfg(test)]
use ws::required_capability_for_outbound_type;
#[cfg(test)]
use manager::{
    PerIpConnectionTracker, HTTP_HEADER_READ_TIMEOUT, MAX_CONCURRENT_LAN_CONNECTIONS_PER_IP,
};

pub fn build_bridge_router(deps: BridgeRuntimeDeps) -> Router {
    Router::new()
        .route("/api/health", get(handle_health))
        .route("/api/metrics", get(handle_metrics))
        .route("/api/shelf/push", post(handle_rest_shelf_push))
        .route("/ws", get(handle_ws_upgrade))
        .layer(axum::extract::DefaultBodyLimit::max(64 * 1024))
        .with_state(deps)
}
