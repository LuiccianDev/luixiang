//! Opt-in Android Companion Bridge compatible with DeskDeck Bridge Protocol v1.1 + v1.2 (Notch Edition)
//!
//! Security guarantees:
//! - Disabled by default (`enabled: false`): opens zero listening sockets until user enables it.
//! - Default transport is USB loopback (`127.0.0.1:8765` via `adb reverse`).
//! - Rejects browser `Origin` headers (anti-CSWSH), query-string tokens, and public hosts.
//! - Wi-Fi LAN mode requires TLS 1.3 (`wss://`) with QR-pinned SHA-256 certificate fingerprint.
//! - Bearer token is stored in Windows Credential Manager (DPAPI) slot `luixiang/deskdeck_bridge_token`.

use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::command_bus::constant_time_eq;
use crate::storage::PairedAndroidDeviceRecord;

pub const DESKDECK_DEFAULT_PORT: u16 = 8765;
pub const DESKDECK_VAULT_TARGET: &str = "luixiang/deskdeck_bridge_token";
pub const DEVICE_TOKEN_PREFIX: &str = "lxdev_";
pub const DESKDECK_PROTOCOL_V1_1: &str = "1.1";
pub const DESKDECK_PROTOCOL_V1_2: &str = "1.2";
pub const QR_PAIRING_TTL_SECS: u64 = 60;
pub const DESKDECK_BT_SERVICE_UUID: &str = "94f39d29-7d6d-437d-973b-fba39e49d4ee";
pub const DESKDECK_BT_SERVICE_NAME: &str = "Luixiang DeskDeck Bridge v1.2";

static QR_SESSION_SEQ: AtomicU64 = AtomicU64::new(1000);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AndroidTransportMode {
    #[serde(rename = "usb_adb", alias = "usb_adb_loopback")]
    UsbAdbLoopback,
    #[serde(rename = "wifi_wss", alias = "wifi_lan_wss")]
    WifiLanWss,
    #[serde(rename = "bluetooth_rfcomm", alias = "bluetooth")]
    BluetoothRfcomm,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BluetoothAdapterStatusDto {
    pub available: bool,
    pub adapter_name: Option<String>,
    pub address: Option<String>,
    pub service_uuid: String,
    pub rfcomm_channel: Option<u32>,
}

impl Default for BluetoothAdapterStatusDto {
    fn default() -> Self {
        Self {
            available: false,
            adapter_name: None,
            address: None,
            service_uuid: DESKDECK_BT_SERVICE_UUID.to_string(),
            rfcomm_channel: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidBridgeConfig {
    pub enabled: bool,
    pub auto_start_with_notch: bool,
    pub transport: AndroidTransportMode,
    pub port: u16,
    pub require_notch_confirm_for_power_and_kill: bool,
}

impl Default for AndroidBridgeConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_start_with_notch: false,
            transport: AndroidTransportMode::UsbAdbLoopback,
            port: DESKDECK_DEFAULT_PORT,
            require_notch_confirm_for_power_and_kill: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeAck {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub request_id: String,
    pub command_type: String,
    pub ok: bool,
    pub message: String,
    pub timestamp_ms: u64,
}

impl BridgeAck {
    pub fn success(
        request_id: impl Into<String>,
        command_type: impl Into<String>,
        message: impl Into<String>,
        timestamp_ms: u64,
    ) -> Self {
        Self {
            msg_type: "ack".to_string(),
            request_id: request_id.into(),
            command_type: command_type.into(),
            ok: true,
            message: message.into(),
            timestamp_ms,
        }
    }

    pub fn failure(
        request_id: impl Into<String>,
        command_type: impl Into<String>,
        message: impl Into<String>,
        timestamp_ms: u64,
    ) -> Self {
        Self {
            msg_type: "ack".to_string(),
            request_id: request_id.into(),
            command_type: command_type.into(),
            ok: false,
            message: message.into(),
            timestamp_ms,
        }
    }
}

/// Typed inbound DeskDeck v1.1 + v1.2 WebSocket/REST payloads.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BridgeInboundMessage {
    Hello {
        #[serde(rename = "requestId", default)]
        request_id: String,
        client: String,
        #[serde(rename = "protocolVersion")]
        protocol_version: String,
        #[serde(default)]
        mode: String,
        #[serde(default)]
        capabilities: Vec<String>,
        #[serde(rename = "pairingSessionId", default)]
        pairing_session_id: Option<String>,
        #[serde(rename = "deviceId", default)]
        device_id: Option<String>,
    },
    SubscribeMetrics {
        #[serde(rename = "intervalMs", default)]
        interval_ms: Option<u64>,
    },
    Audio {
        #[serde(rename = "requestId")]
        request_id: String,
        target: String,
        #[serde(rename = "channelId", default)]
        channel_id: Option<String>,
        #[serde(default)]
        volume: u8,
        #[serde(rename = "isMuted", default)]
        is_muted: bool,
        #[serde(rename = "outputDevice", default)]
        output_device: Option<String>,
    },
    Media {
        #[serde(rename = "requestId")]
        request_id: String,
        command: String,
        value: Option<i32>,
    },
    SystemBrightness {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "brightnessPercent")]
        brightness_percent: u8,
    },
    Brightness {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "brightnessPercent")]
        brightness_percent: u8,
    },
    SystemPower {
        #[serde(rename = "requestId")]
        request_id: String,
        action: String,
    },
    ProcessKill {
        #[serde(rename = "requestId")]
        request_id: String,
        pid: u32,
        name: String,
    },
    /// v1.2 Notch Extension: Android answers an Agent Deny/Allow or Codex multi-choice card.
    AgentReply {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "promptId")]
        prompt_id: String,
        decision: String,
        #[serde(rename = "choiceLabel")]
        choice_label: Option<String>,
    },
    /// v1.2 Notch Extension: Bidirectional note upsert or deletion from Android to Notch.
    NoteUpsert {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "noteId")]
        note_id: String,
        #[serde(default)]
        title: String,
        #[serde(default)]
        body: String,
        #[serde(default)]
        pinned: bool,
        #[serde(default)]
        deleted: bool,
    },
    /// v1.2 Notch Extension: Keep PC awake or control Pomodoro from the sofa.
    StayAwakeSet {
        #[serde(rename = "requestId")]
        request_id: String,
        enabled: bool,
        #[serde(rename = "durationMinutes")]
        duration_minutes: u32,
    },
    /// v1.2 Notch Extension: Remote Pomodoro focus session control.
    PomodoroControl {
        #[serde(rename = "requestId")]
        request_id: String,
        command: String,
        #[serde(rename = "durationMinutes")]
        duration_minutes: Option<u32>,
    },
    /// v1.2 Notch Extension: Open/collapse a Notch view or trigger SMART dictation.
    NotchControl {
        #[serde(rename = "requestId")]
        request_id: String,
        action: String,
        #[serde(rename = "viewId")]
        view_id: Option<String>,
    },
    /// v1.2 Notch Extension: Android Share Sheet -> File Tray / Shelf.
    ShelfPush {
        #[serde(rename = "requestId")]
        request_id: String,
        kind: String,
        title: String,
        content: String,
    },
    /// v1.2 Notch Extension: Phone battery presence reported over WS.
    PhoneStatus {
        #[serde(rename = "requestId", default)]
        request_id: Option<String>,
        #[serde(rename = "deviceId", default)]
        device_id: Option<String>,
        #[serde(rename = "batteryPercent")]
        battery_percent: u8,
        #[serde(rename = "isCharging")]
        is_charging: bool,
    },
    /// v1.2 DeskDeck macro button action dispatch.
    Action {
        #[serde(rename = "requestId")]
        request_id: String,
        id: String,
        label: String,
        #[serde(rename = "actionType")]
        action_type: String,
        #[serde(default)]
        payload: String,
    },
    /// v1.2 DeskDeck OBS On Air toggle.
    Obs {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "onAir")]
        on_air: bool,
    },
    /// v1.2 DeskDeck automation rule toggle.
    Rule {
        #[serde(rename = "requestId")]
        request_id: String,
        #[serde(rename = "ruleId")]
        rule_id: String,
        active: bool,
    },
    /// v1.2 DeskDeck Windows power profile preset.
    PowerProfile {
        #[serde(rename = "requestId")]
        request_id: String,
        profile: String,
    },
}

/// Validates and normalizes a DeskDeck power profile wire value (`gaming` | `silent` | `performance`).
pub fn normalize_power_profile(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "gaming" => Some("gaming"),
        "silent" => Some("silent"),
        "performance" => Some("performance"),
        _ => None,
    }
}

/// Handshake response payload (`hello_ack`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeHelloAck {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub server_name: String,
    pub version: String,
    pub protocol_version: String,
    pub bind_mode: String,
    pub notch_style: String,
    pub enabled_capabilities: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_token: Option<String>,
}

/// Negotiates protocol version (`1.2` with fallback to `1.1`) and enabled capabilities.
pub fn build_hello_ack(
    requested_version: &str,
    requested_capabilities: &[String],
    enabled_capabilities_map: &std::collections::BTreeMap<String, bool>,
    bind_mode: &str,
    notch_style: &str,
) -> BridgeHelloAck {
    let negotiated = if requested_version.trim() == DESKDECK_PROTOCOL_V1_2 {
        DESKDECK_PROTOCOL_V1_2
    } else {
        DESKDECK_PROTOCOL_V1_1
    };

    let enabled_capabilities: Vec<String> = if negotiated == DESKDECK_PROTOCOL_V1_1 {
        Vec::new()
    } else if requested_capabilities.is_empty() {
        enabled_capabilities_map
            .iter()
            .filter_map(|(k, v)| if *v { Some(k.clone()) } else { None })
            .collect()
    } else {
        requested_capabilities
            .iter()
            .filter(|cap| enabled_capabilities_map.get(cap.as_str()).copied().unwrap_or(false))
            .cloned()
            .collect()
    };

    let server_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "LUIXIANG-PC".to_string());
    BridgeHelloAck {
        msg_type: "hello_ack".to_string(),
        server_name,
        version: env!("CARGO_PKG_VERSION").to_string(),
        protocol_version: negotiated.to_string(),
        bind_mode: bind_mode.to_string(),
        notch_style: notch_style.to_string(),
        enabled_capabilities,
        device_id: None,
        device_token: None,
    }
}

/// Mints a fresh 256-bit cryptographically random per-device Bearer token (`lxdev_<base64url>`).
pub fn mint_device_token() -> Result<Zeroizing<String>, String> {
    let mut rnd = [0u8; 32];
    SystemRandom::new()
        .fill(&mut rnd)
        .map_err(|_| "CSPRNG failure generating per-device Bearer token".to_string())?;
    let encoded = URL_SAFE_NO_PAD.encode(rnd);
    Ok(Zeroizing::new(format!("{DEVICE_TOKEN_PREFIX}{encoded}")))
}

/// Derives a domain-separated 32-byte HMAC key from the DPAPI bootstrap secret when a dedicated
/// `luixiang/deskdeck_hmac_key` DPAPI slot is not available (e.g. non-Windows tests).
pub fn derive_fallback_hmac_key(bootstrap_secret: &[u8]) -> Zeroizing<Vec<u8>> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, bootstrap_secret);
    let tag = hmac::sign(&key, b"luixiang:deskdeck:device-token-hmac-v1");
    Zeroizing::new(tag.as_ref().to_vec())
}

/// Computes a keyed HMAC-SHA256 hex digest binding `device_id` and `raw_token` to `hmac_key`.
pub fn compute_device_token_hash(hmac_key: &[u8], device_id: &str, raw_token: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, hmac_key);
    let mut ctx = hmac::Context::with_key(&key);
    ctx.update(device_id.as_bytes());
    ctx.update(&[0u8]);
    ctx.update(raw_token.as_bytes());
    let tag = ctx.sign();
    let mut hex = String::with_capacity(tag.as_ref().len() * 2);
    for b in tag.as_ref() {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

/// Validates `provided_token` in constant time against all active `paired_devices` token hashes.
/// Iterates every device entry without early return to avoid position-based timing side channels.
pub fn verify_device_token(
    hmac_key: &[u8],
    paired_devices: &[PairedAndroidDeviceRecord],
    provided_token: &str,
) -> Option<String> {
    let candidate = provided_token.trim();
    if hmac_key.is_empty() || candidate.is_empty() {
        return None;
    }
    let mut matched_id: Option<String> = None;
    for dev in paired_devices {
        let Some(stored_hash) = dev.token_hash.as_deref() else {
            continue;
        };
        if stored_hash.is_empty() {
            continue;
        }
        let computed = compute_device_token_hash(hmac_key, &dev.id, candidate);
        if constant_time_eq(computed.as_bytes(), stored_hash.as_bytes()) {
            matched_id = Some(dev.id.clone());
        }
    }
    matched_id
}

/// Generates a unique device ID with a 32-bit CSPRNG suffix so multiple devices with the same
/// display name never collide.
pub fn generate_unique_device_id(client_name: &str) -> String {
    let slug: String = client_name
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .chars()
        .take(24)
        .collect();
    let base = if slug.is_empty() { "android" } else { &slug };
    let mut rnd = [0u8; 4];
    let _ = SystemRandom::new().fill(&mut rnd);
    format!(
        "dev-{base}-{:02x}{:02x}{:02x}{:02x}",
        rnd[0], rnd[1], rnd[2], rnd[3]
    )
}

/// Ephemeral 60 s Wi-Fi LAN pairing QR payload (zero Bearer tokens).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QrPairingSessionDto {
    pub session_id: String,
    pub host_hint: String,
    pub port: u16,
    pub fingerprint_sha256: String,
    pub vault_slot: String,
    pub remaining_sec: u64,
    pub expired: bool,
}

/// Authoritative server-side 60 s ephemeral QR pairing session state machine (`SEC-05`).
#[derive(Debug, Clone)]
pub struct ActiveQrSession {
    pub session_id: String,
    pub host_hint: String,
    pub port: u16,
    pub fingerprint_sha256: String,
    pub vault_slot: String,
    pub created_at: Instant,
    pub ttl: Duration,
}

impl ActiveQrSession {
    pub fn rotate(
        host_hint: impl Into<String>,
        port: u16,
        fingerprint_sha256: impl Into<String>,
    ) -> Result<Self, String> {
        let seq = QR_SESSION_SEQ.fetch_add(1, Ordering::Relaxed);
        let mut rnd = [0u8; 16];
        SystemRandom::new()
            .fill(&mut rnd)
            .map_err(|_| "CSPRNG failure generating 128-bit QR pairing session".to_string())?;
        let mut hex = String::with_capacity(32);
        for b in rnd {
            use std::fmt::Write as _;
            let _ = write!(&mut hex, "{b:02x}");
        }
        let session_id = format!("pair-{seq}-{hex}");
        Ok(Self {
            session_id,
            host_hint: host_hint.into(),
            port,
            fingerprint_sha256: fingerprint_sha256.into(),
            vault_slot: DESKDECK_VAULT_TARGET.to_string(),
            created_at: Instant::now(),
            ttl: Duration::from_secs(QR_PAIRING_TTL_SECS),
        })
    }

    pub fn snapshot(&self) -> QrPairingSessionDto {
        self.snapshot_at(Instant::now())
    }

    pub fn snapshot_at(&self, now: Instant) -> QrPairingSessionDto {
        let elapsed = now.saturating_duration_since(self.created_at);
        let (remaining_sec, expired) = if elapsed >= self.ttl {
            (0, true)
        } else {
            let rem = self.ttl.saturating_sub(elapsed);
            let secs_ceil = (rem.as_millis().saturating_add(999) / 1000) as u64;
            (secs_ceil.min(QR_PAIRING_TTL_SECS), false)
        };
        QrPairingSessionDto {
            session_id: self.session_id.clone(),
            host_hint: self.host_hint.clone(),
            port: self.port,
            fingerprint_sha256: self.fingerprint_sha256.clone(),
            vault_slot: self.vault_slot.clone(),
            remaining_sec,
            expired,
        }
    }

    pub fn expire_for_test(&mut self) {
        self.ttl = Duration::ZERO;
    }

    pub fn validate_pairing_attempt(
        &self,
        session_id: &str,
        now: Instant,
    ) -> Result<(), BridgeGuardError> {
        let elapsed = now.saturating_duration_since(self.created_at);
        if elapsed >= self.ttl {
            return Err(BridgeGuardError::QrSessionExpired);
        }
        let candidate = session_id.trim();
        if candidate.is_empty() || !constant_time_eq(candidate.as_bytes(), self.session_id.as_bytes())
        {
            return Err(BridgeGuardError::QrSessionExpired);
        }
        Ok(())
    }
}

/// Request payload for `POST /api/pair`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairRequest {
    #[serde(default)]
    pub request_id: String,
    pub session_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeGuardError {
    BridgeDisabled,
    BrowserOriginBlocked,
    QueryTokenForbidden,
    HostNotAllowed,
    LanRequiresTls,
    Unauthorized,
    QrSessionExpired,
}

impl BridgeGuardError {
    pub const fn http_status_and_code(self) -> (u16, &'static str) {
        match self {
            Self::BridgeDisabled => (503, "BridgeDisabled"),
            Self::BrowserOriginBlocked => (403, "BrowserOriginBlocked"),
            Self::QueryTokenForbidden => (403, "QueryTokenForbidden"),
            Self::HostNotAllowed => (403, "HostNotAllowed"),
            Self::LanRequiresTls => (403, "LanRequiresTls"),
            Self::Unauthorized => (401, "Unauthorized"),
            Self::QrSessionExpired => (403, "QrSessionExpired"),
        }
    }
}

/// Checks whether a raw URL query string contains a forbidden `token=` parameter.
pub fn query_contains_token_param(query: Option<&str>) -> bool {
    let Some(q) = query else {
        return false;
    };
    q.split('&').any(|pair| {
        let key = pair.split('=').next().unwrap_or("").trim();
        key.eq_ignore_ascii_case("token") || key.eq_ignore_ascii_case("access_token")
    })
}

fn strip_host_port(raw_host: &str) -> Option<String> {
    let trimmed = raw_host.trim().to_ascii_lowercase();
    if trimmed.is_empty()
        || trimmed.contains("://")
        || trimmed.contains('/')
        || trimmed.contains('@')
        || trimmed.chars().any(char::is_whitespace)
    {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('[') {
        let end = rest.find(']')?;
        return Some(rest[..end].to_string());
    }
    let colon_count = trimmed.matches(':').count();
    if colon_count == 1 {
        Some(trimmed.split(':').next().unwrap_or("").to_string())
    } else {
        Some(trimmed)
    }
}

fn is_valid_mdns_local_host(host: &str) -> bool {
    let Some(prefix) = host.strip_suffix(".local") else {
        return false;
    };
    !prefix.is_empty()
        && prefix.split('.').all(|label| {
            !label.is_empty()
                && label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
}

/// Enforces all transport guards (enabled, anti-CSWSH Origin, query-token, host allowlist,
/// TLS 1.3 LAN) and extracts the trimmed `Authorization: Bearer <token>` value.
pub fn validate_bridge_transport_and_extract_bearer<'a>(
    config: &AndroidBridgeConfig,
    host_header: &str,
    origin_header: Option<&str>,
    query_has_token: bool,
    is_tls: bool,
    auth_header: Option<&'a str>,
) -> Result<&'a str, BridgeGuardError> {
    if !config.enabled {
        return Err(BridgeGuardError::BridgeDisabled);
    }
    if origin_header.is_some_and(|o| !o.trim().is_empty()) {
        return Err(BridgeGuardError::BrowserOriginBlocked);
    }
    if query_has_token {
        return Err(BridgeGuardError::QueryTokenForbidden);
    }

    let Some(host_only) = strip_host_port(host_header) else {
        return Err(BridgeGuardError::HostNotAllowed);
    };
    let parsed_ipv4 = host_only.parse::<Ipv4Addr>().ok();
    let is_loopback = host_only == "127.0.0.1"
        || host_only == "localhost"
        || host_only == "::1"
        || parsed_ipv4.is_some_and(|ip| ip.octets()[0] == 127);
    let is_private_lan = is_valid_mdns_local_host(&host_only)
        || parsed_ipv4.is_some_and(|ip| {
            let [a, b, ..] = ip.octets();
            a == 10 || (a == 172 && (16..=31).contains(&b)) || (a == 192 && b == 168) || (a == 169 && b == 254)
        });

    match config.transport {
        AndroidTransportMode::UsbAdbLoopback => {
            if !is_loopback {
                return Err(BridgeGuardError::HostNotAllowed);
            }
        }
        AndroidTransportMode::WifiLanWss => {
            if !(is_loopback || is_private_lan) {
                return Err(BridgeGuardError::HostNotAllowed);
            }
            if !is_tls {
                return Err(BridgeGuardError::LanRequiresTls);
            }
        }
        AndroidTransportMode::BluetoothRfcomm => {
            return Err(BridgeGuardError::HostNotAllowed);
        }
    }

    let provided = auth_header
        .and_then(|h| h.strip_prefix("Bearer "))
        .map(str::trim)
        .unwrap_or("");
    if provided.is_empty() {
        return Err(BridgeGuardError::Unauthorized);
    }

    Ok(provided)
}

/// Enforces all transport & auth invariants before upgrading `/ws` or serving `/api/*`.
pub fn validate_bridge_request(
    config: &AndroidBridgeConfig,
    host_header: &str,
    origin_header: Option<&str>,
    query_has_token: bool,
    is_tls: bool,
    auth_header: Option<&str>,
    expected_dpapi_token: &[u8],
) -> Result<(), BridgeGuardError> {
    let provided = validate_bridge_transport_and_extract_bearer(
        config,
        host_header,
        origin_header,
        query_has_token,
        is_tls,
        auth_header,
    )?;

    if expected_dpapi_token.is_empty() || !constant_time_eq(provided.as_bytes(), expected_dpapi_token)
    {
        return Err(BridgeGuardError::Unauthorized);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb_enabled_cfg() -> AndroidBridgeConfig {
        AndroidBridgeConfig {
            enabled: true,
            auto_start_with_notch: false,
            transport: AndroidTransportMode::UsbAdbLoopback,
            port: 8765,
            require_notch_confirm_for_power_and_kill: true,
        }
    }

    #[test]
    fn enforces_ab01_through_ab06_security_invariants() {
        let disabled = AndroidBridgeConfig::default();
        assert_eq!(
            validate_bridge_request(&disabled, "127.0.0.1:8765", None, false, false, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::BridgeDisabled)
        );

        let cfg = usb_enabled_cfg();
        // AB-02 Origin header blocked
        assert_eq!(
            validate_bridge_request(&cfg, "127.0.0.1:8765", Some("https://evil.test"), false, false, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::BrowserOriginBlocked)
        );
        // AB-03 query token forbidden
        assert!(query_contains_token_param(Some("foo=1&token=secret")));
        assert_eq!(
            validate_bridge_request(&cfg, "127.0.0.1:8765", None, true, false, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::QueryTokenForbidden)
        );
        // AB-04 public host rejected
        assert_eq!(
            validate_bridge_request(&cfg, "8.8.8.8:8765", None, false, false, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::HostNotAllowed)
        );
        // AB-05 LAN plaintext rejected + RFC 1918 172.16.0.0/12 + .local alignment
        let lan_cfg = AndroidBridgeConfig {
            transport: AndroidTransportMode::WifiLanWss,
            ..cfg.clone()
        };
        assert_eq!(
            validate_bridge_request(&lan_cfg, "192.168.1.42:8765", None, false, false, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::LanRequiresTls)
        );
        assert_eq!(
            validate_bridge_request(&lan_cfg, "172.16.10.5:8765", None, false, true, Some("Bearer tok"), b"tok"),
            Ok(())
        );
        assert_eq!(
            validate_bridge_request(&lan_cfg, "172.31.255.10:8765", None, false, true, Some("Bearer tok"), b"tok"),
            Ok(())
        );
        assert_eq!(
            validate_bridge_request(&lan_cfg, "172.15.0.1:8765", None, false, true, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::HostNotAllowed)
        );
        assert_eq!(
            validate_bridge_request(&lan_cfg, "172.32.0.1:8765", None, false, true, Some("Bearer tok"), b"tok"),
            Err(BridgeGuardError::HostNotAllowed)
        );
        assert_eq!(
            validate_bridge_request(&lan_cfg, "luixiang-pc.local:8765", None, false, true, Some("Bearer tok"), b"tok"),
            Ok(())
        );
        // AB-06 invalid Bearer token rejected
        assert_eq!(
            validate_bridge_request(&cfg, "127.0.0.1:8765", None, false, false, Some("Bearer wrong"), b"tok"),
            Err(BridgeGuardError::Unauthorized)
        );
        // AB-08 valid USB request passes
        assert_eq!(
            validate_bridge_request(&cfg, "127.0.0.1:8765", None, false, false, Some("Bearer tok"), b"tok"),
            Ok(())
        );
    }

    #[test]
    fn qr_pairing_session_enforces_60s_expiry_and_zero_secrets_sec05() {
        let mut session = ActiveQrSession::rotate(
            "192.168.1.42",
            8765,
            "AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99:AA:BB:CC:DD:EE:FF:00:11:22:33:44:55:66:77:88:99",
        )
        .expect("qr session rotate");
        let random_part = session
            .session_id
            .rsplit('-')
            .next()
            .expect("random hex suffix");
        assert_eq!(
            random_part.len(),
            32,
            "QR session token must carry 128 bits (32 hex chars) of entropy"
        );
        assert!(random_part.bytes().all(|b| b.is_ascii_hexdigit()));
        let t0 = session.created_at;
        let dto0 = session.snapshot_at(t0);
        assert!(!dto0.expired);
        assert_eq!(dto0.remaining_sec, 60);
        assert_eq!(dto0.vault_slot, DESKDECK_VAULT_TARGET);
        let serialized = serde_json::to_string(&dto0).expect("serialize qr dto");
        assert!(!serialized.contains("Bearer"));

        // Valid at t=0 and t=59s
        assert_eq!(session.validate_pairing_attempt(&dto0.session_id, t0), Ok(()));
        assert_eq!(
            session.validate_pairing_attempt(&dto0.session_id, t0 + Duration::from_secs(59)),
            Ok(())
        );

        // Expired at t=61s (SEC-05)
        let dto61 = session.snapshot_at(t0 + Duration::from_secs(61));
        assert!(dto61.expired);
        assert_eq!(dto61.remaining_sec, 0);
        assert_eq!(
            session.validate_pairing_attempt(&dto0.session_id, t0 + Duration::from_secs(61)),
            Err(BridgeGuardError::QrSessionExpired)
        );

        // Forced test expiry & rotation recovery
        session.expire_for_test();
        assert!(session.snapshot().expired);
        assert_eq!(
            session.validate_pairing_attempt(&dto0.session_id, Instant::now()),
            Err(BridgeGuardError::QrSessionExpired)
        );

        let rotated = ActiveQrSession::rotate("192.168.1.42", 8765, &session.fingerprint_sha256)
            .expect("rotated qr session");
        assert_ne!(rotated.session_id, dto0.session_id);
        assert_eq!(
            rotated.validate_pairing_attempt(&dto0.session_id, rotated.created_at),
            Err(BridgeGuardError::QrSessionExpired)
        );
        assert_eq!(
            rotated.validate_pairing_attempt(&rotated.session_id, rotated.created_at),
            Ok(())
        );
    }

    #[test]
    fn negotiates_v1_2_and_v1_1_fallback_in_hello_ack() {
        let mut caps = std::collections::BTreeMap::new();
        caps.insert("system_stats".to_string(), true);
        caps.insert("agents_mirror".to_string(), false);

        let req = vec!["system_stats".to_string(), "agents_mirror".to_string()];
        let ack_12 = build_hello_ack("1.2", &req, &caps, "usb", "notch");
        assert_eq!(ack_12.protocol_version, "1.2");
        assert_eq!(ack_12.enabled_capabilities, vec!["system_stats".to_string()]);

        let ack_11 = build_hello_ack("1.1", &req, &caps, "usb", "notch");
        assert_eq!(ack_11.protocol_version, "1.1");
        assert!(ack_11.enabled_capabilities.is_empty());
    }

    #[test]
    fn deserializes_v1_2_inbound_messages_and_validates_power_profile() {
        let sub: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"subscribe_metrics","intervalMs":1000}"#,
        )
        .expect("subscribe_metrics");
        assert!(matches!(
            sub,
            BridgeInboundMessage::SubscribeMetrics {
                interval_ms: Some(1000)
            }
        ));

        let note_del: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"note_upsert","requestId":"r-del","noteId":"n-1","deleted":true}"#,
        )
        .expect("note_upsert deleted");
        assert!(matches!(
            note_del,
            BridgeInboundMessage::NoteUpsert {
                deleted: true,
                ..
            }
        ));

        let audio_out: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"audio","requestId":"r-aud","target":"output_device","outputDevice":"Speakers (Realtek)"}"#,
        )
        .expect("audio output_device");
        assert!(matches!(
            audio_out,
            BridgeInboundMessage::Audio {
                volume: 0,
                is_muted: false,
                output_device: Some(_),
                ..
            }
        ));

        let action: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"action","requestId":"r-act","id":"m1","label":"Terminal","actionType":"APP_LAUNCH","payload":"wt.exe"}"#,
        )
        .expect("action");
        assert!(matches!(action, BridgeInboundMessage::Action { .. }));

        let obs: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"obs","requestId":"r-obs","onAir":true}"#,
        )
        .expect("obs");
        assert!(matches!(obs, BridgeInboundMessage::Obs { on_air: true, .. }));

        let rule: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"rule","requestId":"r-rule","ruleId":"focus-dnd","active":false}"#,
        )
        .expect("rule");
        assert!(matches!(rule, BridgeInboundMessage::Rule { active: false, .. }));

        let power: BridgeInboundMessage = serde_json::from_str(
            r#"{"type":"power_profile","requestId":"r-pwr","profile":"Performance"}"#,
        )
        .expect("power_profile");
        assert!(matches!(power, BridgeInboundMessage::PowerProfile { .. }));

        assert_eq!(normalize_power_profile("GAMING"), Some("gaming"));
        assert_eq!(normalize_power_profile(" silent "), Some("silent"));
        assert_eq!(normalize_power_profile("Performance"), Some("performance"));
        assert_eq!(normalize_power_profile("turbo"), None);
    }
}
