use super::*;

pub(super) const AUTH_REJECT_AUDIT_WINDOW: Duration = Duration::from_secs(5);
pub(super) const AUTH_REJECT_AUDIT_BURST: u32 = 3;

#[derive(Debug, Clone)]
struct AuthRejectBucket {
    window_start: Instant,
    logged_in_window: u32,
    suppressed: u32,
}

/// Rate-limits and coalesces `auth_rejected:*` audit writes so an unauthenticated LAN flood
/// cannot evict the 500-row FIFO audit history or contend on the SQLite mutex.
#[derive(Debug, Default)]
pub struct AuthRejectAuditLimiter {
    buckets: HashMap<String, AuthRejectBucket>,
}

impl AuthRejectAuditLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `Some(action_label)` when the event should be persisted to SQLite, or `None`
    /// when suppressed within the active rate-limit window.
    pub fn check_and_record(&mut self, code: &str, now: Instant) -> Option<String> {
        let entry = self
            .buckets
            .entry(code.to_string())
            .or_insert_with(|| AuthRejectBucket {
                window_start: now,
                logged_in_window: 0,
                suppressed: 0,
            });

        if now.saturating_duration_since(entry.window_start) >= AUTH_REJECT_AUDIT_WINDOW {
            let carried_suppressed = entry.suppressed;
            entry.window_start = now;
            entry.logged_in_window = 1;
            entry.suppressed = 0;
            return if carried_suppressed > 0 {
                Some(format!("auth_rejected:{code} (+{carried_suppressed} suppressed)"))
            } else {
                Some(format!("auth_rejected:{code}"))
            };
        }

        if entry.logged_in_window < AUTH_REJECT_AUDIT_BURST {
            entry.logged_in_window += 1;
            Some(format!("auth_rejected:{code}"))
        } else {
            entry.suppressed = entry.suppressed.saturating_add(1);
            None
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct BridgeErrorBody {
    pub(super) ok: bool,
    pub(super) code: &'static str,
    pub(super) message: String,
}

pub(super) fn guard_error_response(err: BridgeGuardError) -> Response {
    let (status_u16, code) = err.http_status_and_code();
    let status = StatusCode::from_u16(status_u16).unwrap_or(StatusCode::FORBIDDEN);
    let msg = match err {
        BridgeGuardError::BridgeDisabled => "Android Bridge is disabled.",
        BridgeGuardError::BrowserOriginBlocked => "Origin header is forbidden (anti-CSWSH).",
        BridgeGuardError::QueryTokenForbidden => "Token in URL query string is forbidden.",
        BridgeGuardError::HostNotAllowed => "Host is not allowed by transport policy.",
        BridgeGuardError::LanRequiresTls => "Wi-Fi LAN bridge requires TLS 1.3 (wss://).",
        BridgeGuardError::Unauthorized => "Missing or invalid Bearer token.",
        BridgeGuardError::QrSessionExpired => "QR pairing session is missing or expired (60s TTL).",
    };
    (
        status,
        Json(BridgeErrorBody {
            ok: false,
            code,
            message: msg.to_string(),
        }),
    )
        .into_response()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum BridgeAuthContext {
    Device { device_id: String },
    BootstrapToken,
}

impl BridgeAuthContext {
    pub(super) fn device_id(&self) -> Option<&str> {
        match self {
            Self::Device { device_id } => Some(device_id.as_str()),
            Self::BootstrapToken => None,
        }
    }

    pub(super) fn is_bootstrap(&self) -> bool {
        matches!(self, Self::BootstrapToken)
    }
}

pub(super) struct AuthorizedBridgeRequest {
    pub(super) persisted: PersistedAndroidBridgeConfig,
    pub(super) auth: BridgeAuthContext,
}

/// Constant-time bearer token authentication shared by HTTP, WebSocket, and Bluetooth RFCOMM:
/// 1. Validates against active `paired_devices` keyed HMAC-SHA256 digests (`verify_device_token`).
/// 2. Falls back to the DPAPI bootstrap/legacy shared token for initial pairing or one-time upgrade.
pub(super) fn authenticate_bearer_token(
    deps: &BridgeRuntimeDeps,
    persisted: &PersistedAndroidBridgeConfig,
    provided_token: &str,
) -> Result<BridgeAuthContext, BridgeGuardError> {
    let candidate = provided_token.trim();
    if candidate.is_empty() {
        return Err(BridgeGuardError::Unauthorized);
    }

    if let Some(hmac_key) = deps.resolve_hmac_key() {
        if let Some(device_id) = verify_device_token(&hmac_key, &persisted.paired_devices, candidate)
        {
            return Ok(BridgeAuthContext::Device { device_id });
        }
    }

    let expected_bootstrap = (deps.token_reader)().unwrap_or_else(|| Zeroizing::new(String::new()));
    if !expected_bootstrap.is_empty()
        && crate::command_bus::constant_time_eq(candidate.as_bytes(), expected_bootstrap.as_bytes())
    {
        return Ok(BridgeAuthContext::BootstrapToken);
    }

    Err(BridgeGuardError::Unauthorized)
}

pub(super) async fn authorize_http_request(
    deps: &BridgeRuntimeDeps,
    headers: &HeaderMap,
    uri: &Uri,
    is_tls: bool,
) -> Result<AuthorizedBridgeRequest, Response> {
    let persisted = deps.config.read().await.clone();
    let cfg = deps.current_android_config(&persisted);

    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let origin = headers.get("origin").and_then(|v| v.to_str().ok());
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
    let query_has_token = query_contains_token_param(uri.query());

    let provided_token = match validate_bridge_transport_and_extract_bearer(
        &cfg,
        host,
        origin,
        query_has_token,
        is_tls,
        auth,
    ) {
        Ok(tok) => tok,
        Err(err) => {
            let (_, code) = err.http_status_and_code();
            deps.record_auth_rejected_audit("DeskDeck-HTTP", code, Instant::now());
            return Err(guard_error_response(err));
        }
    };

    match authenticate_bearer_token(deps, &persisted, provided_token) {
        Ok(auth_ctx) => Ok(AuthorizedBridgeRequest {
            persisted,
            auth: auth_ctx,
        }),
        Err(err) => {
            let (_, code) = err.http_status_and_code();
            let audit_code = if provided_token.starts_with(DEVICE_TOKEN_PREFIX) {
                "RevokedOrUnknownDeviceToken"
            } else {
                code
            };
            deps.record_auth_rejected_audit("DeskDeck-HTTP", audit_code, Instant::now());
            Err(guard_error_response(err))
        }
    }
}
