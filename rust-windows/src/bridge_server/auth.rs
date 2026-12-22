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

pub(super) async fn authorize_http_request(
    deps: &BridgeRuntimeDeps,
    headers: &HeaderMap,
    uri: &Uri,
    is_tls: bool,
) -> Result<PersistedAndroidBridgeConfig, Response> {
    let persisted = deps.config.read().await.clone();
    let cfg = deps.current_android_config(&persisted);

    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let origin = headers.get("origin").and_then(|v| v.to_str().ok());
    let auth = headers.get("authorization").and_then(|v| v.to_str().ok());
    let query_has_token = query_contains_token_param(uri.query());

    let expected_token = (deps.token_reader)().unwrap_or_else(|| Zeroizing::new(String::new()));

    if let Err(err) = validate_bridge_request(
        &cfg,
        host,
        origin,
        query_has_token,
        is_tls,
        auth,
        expected_token.as_bytes(),
    ) {
        let (_, code) = err.http_status_and_code();
        deps.record_auth_rejected_audit("DeskDeck-HTTP", code, Instant::now());
        return Err(guard_error_response(err));
    }

    Ok(persisted)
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

        // Next two attempts within the window are suppressed
        assert_eq!(
            limiter.check_and_record("Unauthorized", t0 + Duration::from_millis(500)),
            None
        );
        assert_eq!(
            limiter.check_and_record("Unauthorized", t0 + Duration::from_secs(1)),
            None
        );

        // Distinct error code has an independent bucket
        assert_eq!(
            limiter.check_and_record("BrowserOriginBlocked", t0 + Duration::from_secs(1)),
            Some("auth_rejected:BrowserOriginBlocked".to_string())
        );

        // After window elapses, suppressed count is reported and reset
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

        let ok = authorize_http_request(&deps, &headers, &uri, false).await;
        assert!(ok.is_ok());

        // Origin header -> 403
        let mut bad_origin = headers.clone();
        bad_origin.insert("origin", "https://evil.example".parse().unwrap());
        let resp_origin = authorize_http_request(&deps, &bad_origin, &uri, false)
            .await
            .unwrap_err();
        assert_eq!(resp_origin.status(), StatusCode::FORBIDDEN);

        // Query token -> 403
        let bad_uri: Uri = "/api/health?token=tok-123".parse().unwrap();
        let resp_query = authorize_http_request(&deps, &headers, &bad_uri, false)
            .await
            .unwrap_err();
        assert_eq!(resp_query.status(), StatusCode::FORBIDDEN);

        // Wrong token -> 401
        let mut bad_auth = headers.clone();
        bad_auth.insert("authorization", "Bearer wrong".parse().unwrap());
        let resp_auth = authorize_http_request(&deps, &bad_auth, &uri, false)
            .await
            .unwrap_err();
        assert_eq!(resp_auth.status(), StatusCode::UNAUTHORIZED);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
