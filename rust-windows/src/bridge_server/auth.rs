use super::*;

pub(super) const AUTH_REJECT_AUDIT_WINDOW: Duration = Duration::from_secs(5);
pub(super) const AUTH_REJECT_AUDIT_BURST: u32 = 3;

pub(super) const AUTH_RATE_LIMIT_MAX_PEERS: usize = 256;
pub(super) const AUTH_RATE_LIMIT_IDLE_TTL: Duration = Duration::from_secs(300);
pub(super) const AUTH_RATE_LIMIT_FAILURE_THRESHOLD: u32 = 5;
pub(super) const AUTH_RATE_LIMIT_BASE_BACKOFF: Duration = Duration::from_secs(2);
pub(super) const AUTH_RATE_LIMIT_MAX_BACKOFF: Duration = Duration::from_secs(300);

#[derive(Debug, Clone)]
struct PeerAuthState {
    consecutive_failures: u32,
    locked_until: Option<Instant>,
    last_seen: Instant,
}

/// Bounded per-peer authentication rate limiter enforcing exponential backoff and temporary
/// lockouts after consecutive invalid token attempts (separate from `AuthRejectAuditLimiter`).
#[derive(Debug)]
pub struct AuthRateLimiter {
    peers: HashMap<String, PeerAuthState>,
    max_peers: usize,
    idle_ttl: Duration,
    failure_threshold: u32,
    base_backoff: Duration,
    max_backoff: Duration,
}

impl Default for AuthRateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthRateLimiter {
    pub fn new() -> Self {
        Self::with_config(
            AUTH_RATE_LIMIT_MAX_PEERS,
            AUTH_RATE_LIMIT_IDLE_TTL,
            AUTH_RATE_LIMIT_FAILURE_THRESHOLD,
            AUTH_RATE_LIMIT_BASE_BACKOFF,
            AUTH_RATE_LIMIT_MAX_BACKOFF,
        )
    }

    pub fn with_config(
        max_peers: usize,
        idle_ttl: Duration,
        failure_threshold: u32,
        base_backoff: Duration,
        max_backoff: Duration,
    ) -> Self {
        Self {
            peers: HashMap::new(),
            max_peers: max_peers.max(1),
            idle_ttl,
            failure_threshold: failure_threshold.max(1),
            base_backoff,
            max_backoff: max_backoff.max(base_backoff),
        }
    }

    fn evict_expired(&mut self, now: Instant) {
        let idle_ttl = self.idle_ttl;
        self.peers.retain(|_, state| {
            let locked = state.locked_until.is_some_and(|until| now < until);
            let idle = now.saturating_duration_since(state.last_seen) >= idle_ttl;
            locked || !idle
        });
    }

    fn ensure_capacity_for(&mut self, peer_key: &str, now: Instant) {
        if self.peers.contains_key(peer_key) || self.peers.len() < self.max_peers {
            return;
        }
        self.evict_expired(now);
        if self.peers.len() < self.max_peers {
            return;
        }
        // Prefer evicting the oldest unlocked entry; fall back to oldest entry overall.
        let victim = self
            .peers
            .iter()
            .filter(|(_, s)| s.locked_until.is_none_or(|until| now >= until))
            .min_by_key(|(_, s)| s.last_seen)
            .or_else(|| self.peers.iter().min_by_key(|(_, s)| s.last_seen))
            .map(|(k, _)| k.clone());
        if let Some(key) = victim {
            self.peers.remove(&key);
        }
    }

    /// Checks whether `peer_key` is currently allowed to attempt authentication.
    /// Returns `Err(retry_after)` while the peer is within an active lockout window.
    pub fn check_allowed(&mut self, peer_key: &str, now: Instant) -> Result<(), Duration> {
        if let Some(state) = self.peers.get_mut(peer_key) {
            if let Some(until) = state.locked_until {
                if now < until {
                    state.last_seen = now;
                    return Err(until.saturating_duration_since(now));
                }
                state.locked_until = None;
            }
            if now.saturating_duration_since(state.last_seen) >= self.idle_ttl {
                self.peers.remove(peer_key);
            }
        }
        Ok(())
    }

    /// Records a failed authentication attempt for `peer_key`.
    /// Returns `Some(backoff)` if this failure triggered or extended a lockout window.
    pub fn record_failure(&mut self, peer_key: &str, now: Instant) -> Option<Duration> {
        self.ensure_capacity_for(peer_key, now);
        let entry = self
            .peers
            .entry(peer_key.to_string())
            .or_insert_with(|| PeerAuthState {
                consecutive_failures: 0,
                locked_until: None,
                last_seen: now,
            });
        if now.saturating_duration_since(entry.last_seen) >= self.idle_ttl
            && entry.locked_until.is_none_or(|until| now >= until)
        {
            entry.consecutive_failures = 0;
            entry.locked_until = None;
        }
        entry.last_seen = now;
        entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);

        if entry.consecutive_failures >= self.failure_threshold {
            let exp = (entry.consecutive_failures - self.failure_threshold).min(16);
            let factor = 1u32.checked_shl(exp).unwrap_or(u32::MAX);
            let backoff = self
                .base_backoff
                .saturating_mul(factor)
                .min(self.max_backoff);
            entry.locked_until = Some(now + backoff);
            Some(backoff)
        } else {
            None
        }
    }

    /// Resets failure state for `peer_key` upon successful authentication.
    pub fn record_success(&mut self, peer_key: &str) {
        self.peers.remove(peer_key);
    }

    #[cfg(test)]
    pub(super) fn tracked_peers(&self) -> usize {
        self.peers.len()
    }
}

pub(super) fn retry_after_secs(duration: Duration) -> u64 {
    let secs = duration.as_secs();
    let rounded = if duration.subsec_nanos() > 0 {
        secs.saturating_add(1)
    } else {
        secs
    };
    rounded.max(1)
}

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

pub(super) fn rate_limited_response(retry_after: Duration) -> Response {
    let secs = retry_after_secs(retry_after);
    let mut resp = (
        StatusCode::TOO_MANY_REQUESTS,
        Json(BridgeErrorBody {
            ok: false,
            code: "RateLimited",
            message: format!("Too many failed authentication attempts. Retry after {secs}s."),
        }),
    )
        .into_response();
    if let Ok(val) = axum::http::HeaderValue::from_str(&secs.to_string()) {
        resp.headers_mut().insert(axum::http::header::RETRY_AFTER, val);
    }
    resp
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

#[derive(Debug)]
pub(super) struct AuthorizedBridgeRequest {
    pub(super) persisted: PersistedAndroidBridgeConfig,
    pub(super) auth: BridgeAuthContext,
}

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

pub(super) fn is_allowed_lan_peer_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => v4.is_loopback() || v4.is_private() || v4.is_link_local(),
        std::net::IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                mapped.is_loopback() || mapped.is_private() || mapped.is_link_local()
            } else {
                v6.is_loopback()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        }
    }
}

pub(super) async fn authorize_http_request(
    deps: &BridgeRuntimeDeps,
    headers: &HeaderMap,
    uri: &Uri,
    is_tls: bool,
    peer_ip: Option<IpAddr>,
) -> Result<AuthorizedBridgeRequest, Response> {
    let persisted = deps.config.read().await.clone();
    let cfg = deps.current_android_config(&persisted);
    let now = Instant::now();

    if !cfg.enabled {
        let (_, code) = BridgeGuardError::BridgeDisabled.http_status_and_code();
        deps.record_auth_rejected_audit("DeskDeck-HTTP", code, now);
        return Err(guard_error_response(BridgeGuardError::BridgeDisabled));
    }

    if cfg.transport == AndroidTransportMode::WifiLanWss {
        if let Some(ip) = peer_ip {
            if !is_allowed_lan_peer_ip(ip) {
                let (_, code) = BridgeGuardError::HostNotAllowed.http_status_and_code();
                deps.record_auth_rejected_audit("DeskDeck-HTTP", code, now);
                return Err(guard_error_response(BridgeGuardError::HostNotAllowed));
            }
        }
    }

    let peer_key = match peer_ip {
        Some(ip) => format!("http:{ip}"),
        None => "http:unknown".to_string(),
    };
    if let Err(retry_after) = deps.check_auth_rate_limit(&peer_key, now) {
        deps.record_auth_rejected_audit("DeskDeck-HTTP", "RateLimited", now);
        return Err(rate_limited_response(retry_after));
    }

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
            if err == BridgeGuardError::Unauthorized {
                deps.record_auth_failure(&peer_key, now);
            }
            let (_, code) = err.http_status_and_code();
            deps.record_auth_rejected_audit("DeskDeck-HTTP", code, now);
            return Err(guard_error_response(err));
        }
    };

    match authenticate_bearer_token(deps, &persisted, provided_token) {
        Ok(auth_ctx) => {
            deps.record_auth_success(&peer_key);
            Ok(AuthorizedBridgeRequest {
                persisted,
                auth: auth_ctx,
            })
        }
        Err(err) => {
            deps.record_auth_failure(&peer_key, now);
            let (_, code) = err.http_status_and_code();
            let audit_code = if provided_token.starts_with(DEVICE_TOKEN_PREFIX) {
                "RevokedOrUnknownDeviceToken"
            } else {
                code
            };
            deps.record_auth_rejected_audit("DeskDeck-HTTP", audit_code, now);
            Err(guard_error_response(err))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_reject_audit_limiter_enforces_burst_suppression_and_window_rollover() {
        let mut limiter = AuthRejectAuditLimiter::new();
        let t0 = Instant::now();

        for i in 0..AUTH_REJECT_AUDIT_BURST {
            assert_eq!(
                limiter.check_and_record("Unauthorized", t0 + Duration::from_millis(i as u64 * 10)),
                Some("auth_rejected:Unauthorized".to_string())
            );
        }

        assert_eq!(
            limiter.check_and_record("Unauthorized", t0 + Duration::from_millis(500)),
            None
        );
        assert_eq!(
            limiter.check_and_record("Unauthorized", t0 + Duration::from_secs(1)),
            None
        );

        assert_eq!(
            limiter.check_and_record("BrowserOriginBlocked", t0 + Duration::from_secs(1)),
            Some("auth_rejected:BrowserOriginBlocked".to_string())
        );

        let after_window = t0 + AUTH_REJECT_AUDIT_WINDOW + Duration::from_millis(1);
        assert_eq!(
            limiter.check_and_record("Unauthorized", after_window),
            Some("auth_rejected:Unauthorized (+2 suppressed)".to_string())
        );
        assert_eq!(
            limiter.check_and_record("Unauthorized", after_window + AUTH_REJECT_AUDIT_WINDOW),
            Some("auth_rejected:Unauthorized".to_string())
        );
    }

    #[tokio::test]
    async fn guard_error_response_maps_all_variants_to_expected_http_status_and_code() {
        let cases = [
            (BridgeGuardError::BridgeDisabled, StatusCode::SERVICE_UNAVAILABLE, "BridgeDisabled"),
            (BridgeGuardError::BrowserOriginBlocked, StatusCode::FORBIDDEN, "BrowserOriginBlocked"),
            (BridgeGuardError::QueryTokenForbidden, StatusCode::FORBIDDEN, "QueryTokenForbidden"),
            (BridgeGuardError::HostNotAllowed, StatusCode::FORBIDDEN, "HostNotAllowed"),
            (BridgeGuardError::LanRequiresTls, StatusCode::FORBIDDEN, "LanRequiresTls"),
            (BridgeGuardError::Unauthorized, StatusCode::UNAUTHORIZED, "Unauthorized"),
            (BridgeGuardError::QrSessionExpired, StatusCode::FORBIDDEN, "QrSessionExpired"),
        ];

        for (err, expected_status, expected_code) in cases {
            let resp = guard_error_response(err);
            assert_eq!(resp.status(), expected_status);
            let body_bytes = axum::body::to_bytes(resp.into_body(), 4096).await.unwrap();
            let val: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
            assert_eq!(val["ok"], false);
            assert_eq!(val["code"], expected_code);
            assert!(!val["message"].as_str().unwrap_or("").is_empty());
        }
    }

    #[tokio::test]
    async fn authorize_http_request_accepts_valid_loopback_and_rejects_bad_token_or_origin() {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-bridge-auth-unit-{}-{}",
            std::process::id(),
            unix_timestamp_ms()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let (deps, _events) = super::super::tests::make_test_deps(&dir, "tok-123");

        let mut headers = HeaderMap::new();
        headers.insert("host", "127.0.0.1:8765".parse().unwrap());
        headers.insert("authorization", "Bearer tok-123".parse().unwrap());
        let uri: Uri = "/api/health".parse().unwrap();

        let ok = authorize_http_request(&deps, &headers, &uri, false, None).await;
        assert!(ok.is_ok());

        let mut bad_origin = headers.clone();
        bad_origin.insert("origin", "https://evil.example".parse().unwrap());
        let resp_origin = authorize_http_request(&deps, &bad_origin, &uri, false, None)
            .await
            .unwrap_err();
        assert_eq!(resp_origin.status(), StatusCode::FORBIDDEN);

        let bad_uri: Uri = "/api/health?token=tok-123".parse().unwrap();
        let resp_query = authorize_http_request(&deps, &headers, &bad_uri, false, None)
            .await
            .unwrap_err();
        assert_eq!(resp_query.status(), StatusCode::FORBIDDEN);

        let mut bad_auth = headers.clone();
        bad_auth.insert("authorization", "Bearer wrong".parse().unwrap());
        let resp_auth = authorize_http_request(&deps, &bad_auth, &uri, false, None)
            .await
            .unwrap_err();
        assert_eq!(resp_auth.status(), StatusCode::UNAUTHORIZED);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
