//! Offline integration contracts and boundary-validated service registry.
//!
//! No network calls are performed here; validators enforce transport and secret invariants
//! at the boundary before any future online provider is connected.

use crate::config::AppLang;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntegrationError {
    NotConfigured(&'static str),
    Unavailable(String),
    InvalidUrl(String),
    InvalidApiKey(String),
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured(name) => write!(f, "{name} integration is not configured yet"),
            Self::Unavailable(msg) => write!(f, "integration unavailable: {msg}"),
            Self::InvalidUrl(msg) => write!(f, "invalid service URL: {msg}"),
            Self::InvalidApiKey(msg) => write!(f, "invalid API key: {msg}"),
        }
    }
}

impl std::error::Error for IntegrationError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ServiceId {
    MediaSmtc,
    LyricsLrclib,
    RatesExchange,
    AiGemini,
    CalendarIcs,
    SmartOcr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceTransport {
    WinRtLocal,
    WinRtHttps,
    WinRtOcr,
}

impl ServiceTransport {
    pub fn label(self) -> &'static str {
        match self {
            Self::WinRtLocal => "WinRT Local",
            Self::WinRtHttps => "HTTPS Allowlist",
            Self::WinRtOcr => "WinRT OCR",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceStatus {
    Offline,
    Configured,
    Ready,
    InvalidConfig(String),
}

impl ServiceStatus {
    pub fn label(&self) -> &'static str {
        self.label_for(AppLang::En)
    }

    pub fn label_for(&self, lang: AppLang) -> &'static str {
        match self {
            Self::Offline => lang.tr("Offline", "Sin conexión"),
            Self::Configured => lang.tr("Configured", "Configurado"),
            Self::Ready => lang.tr("Ready", "Listo"),
            Self::InvalidConfig(_) => lang.tr("Invalid", "Inválido"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServiceDescriptor {
    pub id: ServiceId,
    pub name: &'static str,
    pub description: &'static str,
    pub transport: ServiceTransport,
    pub allowed_hosts: &'static [&'static str],
    pub requires_dpapi_secret: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceEntry {
    pub descriptor: ServiceDescriptor,
    pub status: ServiceStatus,
    pub detail: String,
}

pub const SERVICE_DESCRIPTORS: [ServiceDescriptor; 6] = [
    ServiceDescriptor {
        id: ServiceId::AiGemini,
        name: "Ask Luixiang (Gemini)",
        description: "AI assistant and quick translation",
        transport: ServiceTransport::WinRtHttps,
        allowed_hosts: &["generativelanguage.googleapis.com"],
        requires_dpapi_secret: true,
    },
    ServiceDescriptor {
        id: ServiceId::LyricsLrclib,
        name: "Lyrics (LRCLIB)",
        description: "Synced time-coded lyrics lookup",
        transport: ServiceTransport::WinRtHttps,
        allowed_hosts: &["lrclib.net"],
        requires_dpapi_secret: false,
    },
    ServiceDescriptor {
        id: ServiceId::RatesExchange,
        name: "Currency Rates",
        description: "USD base exchange rate feed",
        transport: ServiceTransport::WinRtHttps,
        allowed_hosts: &["open.er-api.com", "api.frankfurter.app"],
        requires_dpapi_secret: false,
    },
    ServiceDescriptor {
        id: ServiceId::CalendarIcs,
        name: "Calendar (.ics)",
        description: "Read-only iCalendar subscription feed",
        transport: ServiceTransport::WinRtHttps,
        allowed_hosts: &[],
        requires_dpapi_secret: false,
    },
    ServiceDescriptor {
        id: ServiceId::MediaSmtc,
        name: "Media (WinRT SMTC)",
        description: "Local Windows playback metadata and controls",
        transport: ServiceTransport::WinRtLocal,
        allowed_hosts: &[],
        requires_dpapi_secret: false,
    },
    ServiceDescriptor {
        id: ServiceId::SmartOcr,
        name: "Smart OCR (WinRT)",
        description: "On-device screen text extraction",
        transport: ServiceTransport::WinRtOcr,
        allowed_hosts: &[],
        requires_dpapi_secret: false,
    },
];

#[derive(Debug, Clone)]
pub struct ServiceRegistry {
    entries: Vec<ServiceEntry>,
}

impl Default for ServiceRegistry {
    fn default() -> Self {
        Self::from_data_dir(None)
    }
}

impl ServiceRegistry {
    pub fn from_data_dir(data_dir: Option<&Path>) -> Self {
        let entries = SERVICE_DESCRIPTORS
            .iter()
            .copied()
            .map(|descriptor| evaluate_service(descriptor, data_dir))
            .collect();
        Self { entries }
    }

    pub fn entries(&self) -> &[ServiceEntry] {
        &self.entries
    }

    pub fn get(&self, id: ServiceId) -> Option<&ServiceEntry> {
        self.entries.iter().find(|entry| entry.descriptor.id == id)
    }

    pub fn status(&self, id: ServiceId) -> Option<&ServiceStatus> {
        self.get(id).map(|entry| &entry.status)
    }

    pub fn refresh_from_data_dir(&mut self, data_dir: Option<&Path>) {
        let prev_smtc = self.get(ServiceId::MediaSmtc).cloned();
        let prev_ocr = self.get(ServiceId::SmartOcr).cloned();
        let prev_lyrics = self.get(ServiceId::LyricsLrclib).cloned();

        self.entries = SERVICE_DESCRIPTORS
            .iter()
            .copied()
            .map(|descriptor| evaluate_service(descriptor, data_dir))
            .collect();

        for entry in &mut self.entries {
            match entry.descriptor.id {
                ServiceId::MediaSmtc => {
                    if let Some(prev) = &prev_smtc {
                        entry.status = prev.status.clone();
                        entry.detail = prev.detail.clone();
                    }
                }
                ServiceId::SmartOcr => {
                    if let Some(prev) = &prev_ocr {
                        entry.status = prev.status.clone();
                        entry.detail = prev.detail.clone();
                    }
                }
                ServiceId::LyricsLrclib => {
                    if let Some(prev) = &prev_lyrics {
                        entry.status = prev.status.clone();
                        entry.detail = prev.detail.clone();
                    }
                }
                _ => {}
            }
        }
    }

    pub fn set_lyrics_enabled(&mut self, enabled: bool) {
        for entry in &mut self.entries {
            if entry.descriptor.id == ServiceId::LyricsLrclib {
                if enabled {
                    entry.status = ServiceStatus::Ready;
                    entry.detail = "LRCLIB HTTPS allowlist".to_string();
                } else {
                    entry.status = ServiceStatus::Offline;
                    entry.detail = "Allowed host: lrclib.net".to_string();
                }
            }
        }
    }

    pub fn update_local_health(&mut self, smtc_ready: bool, ocr_ready: bool) {
        for entry in &mut self.entries {
            match entry.descriptor.id {
                ServiceId::MediaSmtc => {
                    if smtc_ready {
                        entry.status = ServiceStatus::Ready;
                        entry.detail = "WinRT SMTC local session · active".to_string();
                    } else {
                        entry.status = ServiceStatus::Offline;
                        entry.detail = "WinRT SMTC unavailable".to_string();
                    }
                }
                ServiceId::SmartOcr => {
                    if ocr_ready {
                        entry.status = ServiceStatus::Ready;
                        entry.detail = "WinRT OCR engine · active".to_string();
                    } else {
                        entry.status = ServiceStatus::Offline;
                        entry.detail = "WinRT OCR language pack unavailable".to_string();
                    }
                }
                _ => {}
            }
        }
    }
}

fn evaluate_service(descriptor: ServiceDescriptor, data_dir: Option<&Path>) -> ServiceEntry {
    match descriptor.id {
        ServiceId::AiGemini => {
            let key_present = data_dir
                .map(|dir| dir.join("ai.key"))
                .and_then(|path| fs::metadata(path).ok())
                .map(|meta| meta.is_file() && meta.len() > 0)
                .unwrap_or(false);
            if key_present {
                ServiceEntry {
                    descriptor,
                    status: ServiceStatus::Ready,
                    detail: "Gemini 2.5 Flash · DPAPI key configured".to_string(),
                }
            } else {
                ServiceEntry {
                    descriptor,
                    status: ServiceStatus::Offline,
                    detail: "DPAPI key not set · generativelanguage.googleapis.com".to_string(),
                }
            }
        }
        ServiceId::CalendarIcs => {
            let raw = data_dir
                .map(|dir| dir.join("calendar.txt"))
                .and_then(|path| fs::read_to_string(path).ok());
            match raw {
                Some(content) => {
                    let trimmed = content.trim();
                    if trimmed.is_empty() {
                        ServiceEntry {
                            descriptor,
                            status: ServiceStatus::Offline,
                            detail: "No .ics subscription saved · HTTPS / webcal".to_string(),
                        }
                    } else {
                        match validate_calendar_url(trimmed) {
                            Ok(normalized) => {
                                let host = extract_host(&normalized).unwrap_or("https");
                                ServiceEntry {
                                    descriptor,
                                    status: ServiceStatus::Configured,
                                    detail: format!("Feed validated · {host}"),
                                }
                            }
                            Err(err) => ServiceEntry {
                                descriptor,
                                status: ServiceStatus::InvalidConfig(err.to_string()),
                                detail: err.to_string(),
                            },
                        }
                    }
                }
                None => ServiceEntry {
                    descriptor,
                    status: ServiceStatus::Offline,
                    detail: "No .ics subscription saved · HTTPS / webcal".to_string(),
                },
            }
        }
        ServiceId::LyricsLrclib => ServiceEntry {
            descriptor,
            status: ServiceStatus::Offline,
            detail: "Allowed host: lrclib.net".to_string(),
        },
        ServiceId::RatesExchange => ServiceEntry {
            descriptor,
            status: ServiceStatus::Offline,
            detail: "Allowed hosts: open.er-api.com, api.frankfurter.app".to_string(),
        },
        ServiceId::MediaSmtc => ServiceEntry {
            descriptor,
            status: ServiceStatus::Offline,
            detail: "WinRT SMTC local session (offline starter)".to_string(),
        },
        ServiceId::SmartOcr => ServiceEntry {
            descriptor,
            status: ServiceStatus::Offline,
            detail: "WinRT OCR engine (no network required)".to_string(),
        },
    }
}

pub fn extract_host(url: &str) -> Option<&str> {
    let (_, rest) = url.split_once("://")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    // Reject userinfo (`user@host`) to prevent host-allowlist confusion.
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let host = match authority.split_once(':') {
        Some((h, port)) => {
            if port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            h
        }
        None => authority,
    };
    if host.is_empty()
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return None;
    }
    Some(host)
}

pub fn validate_https_url(url: &str, allowed_hosts: &[&str]) -> Result<String, IntegrationError> {
    validate_https_or_webcal_url(url, allowed_hosts, false)
}

pub fn validate_calendar_url(url: &str) -> Result<String, IntegrationError> {
    validate_https_or_webcal_url(url, &[], true)
}

pub fn validate_https_or_webcal_url(
    url: &str,
    allowed_hosts: &[&str],
    allow_webcal: bool,
) -> Result<String, IntegrationError> {
    if url.is_empty() {
        return Err(IntegrationError::InvalidUrl("URL is empty".to_string()));
    }
    if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(IntegrationError::InvalidUrl(
            "URL must not contain whitespace or control characters".to_string(),
        ));
    }

    let normalized = if let Some(rest) = strip_scheme_ignore_case(url, "https://") {
        format!("https://{rest}")
    } else if allow_webcal {
        if let Some(rest) = strip_scheme_ignore_case(url, "webcal://") {
            format!("https://{rest}")
        } else {
            return Err(IntegrationError::InvalidUrl(
                "calendar URL must use https:// or webcal://".to_string(),
            ));
        }
    } else {
        return Err(IntegrationError::InvalidUrl(
            "URL must use https://".to_string(),
        ));
    };

    let host = extract_host(&normalized)
        .ok_or_else(|| IntegrationError::InvalidUrl("URL has an invalid host".to_string()))?;

    if !allowed_hosts.is_empty()
        && !allowed_hosts
            .iter()
            .any(|allowed| host.eq_ignore_ascii_case(allowed))
    {
        return Err(IntegrationError::InvalidUrl(format!(
            "host '{host}' is not in the allowlist"
        )));
    }

    Ok(normalized)
}

pub fn validate_api_key_format(raw: &str) -> Result<String, IntegrationError> {
    let trimmed = raw.trim();
    if trimmed.len() < 20 || trimmed.len() > 200 {
        return Err(IntegrationError::InvalidApiKey(
            "API key must be between 20 and 200 characters".to_string(),
        ));
    }
    if !trimmed.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(IntegrationError::InvalidApiKey(
            "API key must contain only printable ASCII characters without whitespace".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

fn strip_scheme_ignore_case<'a>(input: &'a str, scheme: &str) -> Option<&'a str> {
    let prefix = input.get(..scheme.len())?;
    if prefix.eq_ignore_ascii_case(scheme) {
        Some(&input[scheme.len()..])
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LyricLine {
    pub timestamp_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEvent {
    pub title: String,
    pub starts_at_iso: String,
}

pub trait LyricsProvider {
    fn search_lyrics(&self, artist: &str, title: &str) -> Result<Vec<LyricLine>, IntegrationError>;
}

pub trait RatesProvider {
    fn fetch_usd_rates(&self) -> Result<HashMap<String, f64>, IntegrationError>;
}

pub trait AiProvider {
    fn ask(&self, prompt: &str) -> Result<String, IntegrationError>;
}

pub trait CalendarProvider {
    fn fetch_events(&self, ics_url: &str) -> Result<Vec<CalendarEvent>, IntegrationError>;
}

pub trait OcrProvider {
    fn capture_and_read(&self) -> Result<String, IntegrationError>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct OfflineIntegrations;

impl LyricsProvider for OfflineIntegrations {
    fn search_lyrics(&self, _artist: &str, _title: &str) -> Result<Vec<LyricLine>, IntegrationError> {
        Err(IntegrationError::NotConfigured("lyrics"))
    }
}

impl RatesProvider for OfflineIntegrations {
    fn fetch_usd_rates(&self) -> Result<HashMap<String, f64>, IntegrationError> {
        Err(IntegrationError::NotConfigured("currency_rates"))
    }
}

impl AiProvider for OfflineIntegrations {
    fn ask(&self, _prompt: &str) -> Result<String, IntegrationError> {
        Err(IntegrationError::NotConfigured("ai_assistant"))
    }
}

impl CalendarProvider for OfflineIntegrations {
    fn fetch_events(&self, _ics_url: &str) -> Result<Vec<CalendarEvent>, IntegrationError> {
        Err(IntegrationError::NotConfigured("calendar_ics"))
    }
}

impl OcrProvider for OfflineIntegrations {
    fn capture_and_read(&self) -> Result<String, IntegrationError> {
        Err(IntegrationError::NotConfigured("smart_ocr"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_host_parses_hosts_and_rejects_userinfo_tricks() {
        assert_eq!(extract_host("https://lrclib.net/api/search"), Some("lrclib.net"));
        assert_eq!(
            extract_host("https://api.frankfurter.app:443/latest?from=USD"),
            Some("api.frankfurter.app")
        );
        assert_eq!(extract_host("https://evil.com@lrclib.net/api"), None);
        assert_eq!(extract_host("https://"), None);
        assert_eq!(extract_host("https://bad..host/path"), None);
    }

    #[test]
    fn validate_https_url_enforces_scheme_whitespace_and_allowlist() {
        let ok = validate_https_url(
            "https://generativelanguage.googleapis.com/v1beta/models",
            &["generativelanguage.googleapis.com"],
        )
        .expect("allowlisted HTTPS URL should pass");
        assert!(ok.starts_with("https://generativelanguage.googleapis.com"));

        assert!(validate_https_url("http://lrclib.net/api", &["lrclib.net"]).is_err());
        assert!(validate_https_url("https://evil.example/api", &["lrclib.net"]).is_err());
        assert!(validate_https_url("https://lrclib.net/api with space", &["lrclib.net"]).is_err());
        assert!(validate_https_url("https://lrclib.net/\nheader", &["lrclib.net"]).is_err());
        assert!(validate_https_url("webcal://calendar.example/feed.ics", &[]).is_err());

        let cal = validate_calendar_url("webcal://calendar.example/feed.ics")
            .expect("webcal should normalize to https for calendar");
        assert_eq!(cal, "https://calendar.example/feed.ics");
    }

    #[test]
    fn validate_api_key_format_checks_length_and_printable_ascii() {
        let key = validate_api_key_format("  AIzaSyD-ExampleKey1234567890  ")
            .expect("valid key should trim and pass");
        assert_eq!(key, "AIzaSyD-ExampleKey1234567890");

        assert!(validate_api_key_format("too-short-key").is_err());
        assert!(validate_api_key_format("key-with space-inside-1234567890").is_err());
        assert!(validate_api_key_format("key-with-tab\tinside-1234567890").is_err());
        assert!(validate_api_key_format(&"A".repeat(201)).is_err());
    }

    #[test]
    fn service_registry_reads_local_config_markers_offline() {
        let dir = std::env::temp_dir().join("luixiang_service_registry_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let empty_reg = ServiceRegistry::from_data_dir(Some(&dir));
        assert_eq!(empty_reg.entries().len(), 6);
        assert_eq!(empty_reg.status(ServiceId::AiGemini), Some(&ServiceStatus::Offline));
        assert_eq!(empty_reg.status(ServiceId::CalendarIcs), Some(&ServiceStatus::Offline));

        fs::write(dir.join("ai.key"), b"dpapi-blob-bytes").unwrap();
        fs::write(dir.join("calendar.txt"), "webcal://calendar.example/team.ics\n").unwrap();
        let configured = ServiceRegistry::from_data_dir(Some(&dir));
        assert_eq!(configured.status(ServiceId::AiGemini), Some(&ServiceStatus::Ready));
        assert_eq!(configured.status(ServiceId::CalendarIcs), Some(&ServiceStatus::Configured));

        let mut preserved = ServiceRegistry::from_data_dir(None);
        preserved.update_local_health(true, true);
        preserved.refresh_from_data_dir(Some(&dir));
        assert_eq!(preserved.status(ServiceId::AiGemini), Some(&ServiceStatus::Ready));
        assert_eq!(preserved.status(ServiceId::MediaSmtc), Some(&ServiceStatus::Ready));
        assert_eq!(preserved.status(ServiceId::SmartOcr), Some(&ServiceStatus::Ready));

        fs::write(dir.join("calendar.txt"), "http://insecure.example/team.ics\n").unwrap();
        let invalid = ServiceRegistry::from_data_dir(Some(&dir));
        assert!(matches!(
            invalid.status(ServiceId::CalendarIcs),
            Some(ServiceStatus::InvalidConfig(_))
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_health_updates_local_services_while_keeping_external_services_offline() {
        let mut reg = ServiceRegistry::from_data_dir(None);
        assert_eq!(
            reg.status(ServiceId::MediaSmtc),
            Some(&ServiceStatus::Offline)
        );
        assert_eq!(
            reg.status(ServiceId::SmartOcr),
            Some(&ServiceStatus::Offline)
        );

        reg.update_local_health(true, true);
        assert_eq!(reg.status(ServiceId::MediaSmtc), Some(&ServiceStatus::Ready));
        assert_eq!(reg.status(ServiceId::SmartOcr), Some(&ServiceStatus::Ready));
        assert_eq!(reg.status(ServiceId::AiGemini), Some(&ServiceStatus::Offline));
        assert_eq!(
            reg.status(ServiceId::LyricsLrclib),
            Some(&ServiceStatus::Offline)
        );
        assert_eq!(
            reg.status(ServiceId::RatesExchange),
            Some(&ServiceStatus::Offline)
        );
        assert_eq!(
            reg.status(ServiceId::CalendarIcs),
            Some(&ServiceStatus::Offline)
        );

        reg.update_local_health(false, true);
        assert_eq!(
            reg.status(ServiceId::MediaSmtc),
            Some(&ServiceStatus::Offline)
        );
        assert_eq!(reg.status(ServiceId::SmartOcr), Some(&ServiceStatus::Ready));
    }

    #[test]
    fn set_lyrics_enabled_toggles_lrclib_while_keeping_rates_and_calendar_offline() {
        let mut reg = ServiceRegistry::from_data_dir(None);
        assert_eq!(reg.status(ServiceId::LyricsLrclib), Some(&ServiceStatus::Offline));

        reg.set_lyrics_enabled(true);
        assert_eq!(reg.status(ServiceId::LyricsLrclib), Some(&ServiceStatus::Ready));
        assert_eq!(reg.status(ServiceId::RatesExchange), Some(&ServiceStatus::Offline));
        assert_eq!(reg.status(ServiceId::CalendarIcs), Some(&ServiceStatus::Offline));

        reg.refresh_from_data_dir(None);
        assert_eq!(reg.status(ServiceId::LyricsLrclib), Some(&ServiceStatus::Ready));

        reg.set_lyrics_enabled(false);
        assert_eq!(reg.status(ServiceId::LyricsLrclib), Some(&ServiceStatus::Offline));
    }
}
