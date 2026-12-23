//! Native Windows Credential Manager (DPAPI) + CredUI + Optional Windows Hello Vault
//!
//! Zero-Secrets Invariant:
//! - Only allowlisted targets (`luixiang/gemini_api`, `luixiang/deskdeck_bridge_token`) are accepted.
//! - Secrets are captured outside the WebView via `CredUIPromptForWindowsCredentialsW`.
//! - Secrets read into Rust memory are wrapped in `Zeroizing<String>` and NEVER returned over IPC.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

pub const VAULT_TARGET_GEMINI: &str = "luixiang/gemini_api";
pub const VAULT_TARGET_DESKDECK: &str = "luixiang/deskdeck_bridge_token";
/// Internal backend-only master HMAC key stored in Windows Credential Manager (DPAPI)
/// to key per-device token digests so offline edits to `config.json` cannot forge tokens.
/// Never exposed through `validate_vault_target` or WebView IPC.
pub const VAULT_TARGET_DESKDECK_HMAC_KEY: &str = "luixiang/deskdeck_hmac_key";
pub const VAULT_STORAGE_LABEL: &str = "windows_dpapi";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatusData {
    pub target: String,
    pub state: String, // "linked" | "pending" | "revoked"
    pub storage: String,
    pub hello_protected: bool,
    pub updated_at_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultPromptStoreData {
    pub state: String,
    pub updated_at_iso: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultVerifyGeminiData {
    pub reachable: bool,
    pub latency_ms: u64,
    pub model: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultRevokeData {
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HelloAvailabilityData {
    pub available: bool,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HelloVerifyData {
    pub verified: bool,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct VaultError {
    pub code: &'static str,
    pub message: String,
    pub recoverable: bool,
}

impl VaultError {
    pub fn invalid_payload(msg: impl Into<String>) -> Self {
        Self {
            code: "INVALID_PAYLOAD",
            message: msg.into(),
            recoverable: true,
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self {
            code: "VAULT_NOT_FOUND",
            message: msg.into(),
            recoverable: true,
        }
    }

    pub fn hello_cancelled(msg: impl Into<String>) -> Self {
        Self {
            code: "VAULT_HELLO_CANCELLED",
            message: msg.into(),
            recoverable: true,
        }
    }

    pub fn dpapi(msg: impl Into<String>) -> Self {
        Self {
            code: "VAULT_DPAPI_ERROR",
            message: msg.into(),
            recoverable: true,
        }
    }
}

pub fn validate_vault_target(target: &str) -> Result<&'static str, VaultError> {
    match target.trim() {
        VAULT_TARGET_GEMINI => Ok(VAULT_TARGET_GEMINI),
        VAULT_TARGET_DESKDECK => Ok(VAULT_TARGET_DESKDECK),
        _ => Err(VaultError::invalid_payload(
            "Target de bóveda no permitido. Solo luixiang/gemini_api o luixiang/deskdeck_bridge_token.",
        )),
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[cfg(windows)]
fn filetime_to_iso_utc(ft: windows::Win32::Foundation::FILETIME) -> String {
    // Windows FILETIME: 100-ns intervals since 1601-01-01T00:00:00Z
    const WINDOWS_TO_UNIX_EPOCH_SECS: i64 = 11_644_473_600;
    let ticks = ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);
    let unix_secs = (ticks / 10_000_000) as i64 - WINDOWS_TO_UNIX_EPOCH_SECS;
    format_unix_secs_iso(unix_secs.max(0) as u64)
}

fn format_unix_secs_iso(unix_secs: u64) -> String {
    // Civil date conversion (Howard Hinnant algorithm) — zero external chrono dependency needed.
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };

    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, m, d, hour, minute, second
    )
}

fn now_iso_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_secs_iso(secs)
}

/// Queries WinRT `UserConsentVerifier` availability without triggering a biometric prompt.
#[cfg(windows)]
pub fn check_windows_hello_availability() -> HelloAvailabilityData {
    use windows::Security::Credentials::UI::{
        UserConsentVerifier, UserConsentVerifierAvailability,
    };

    match UserConsentVerifier::CheckAvailabilityAsync().and_then(|op| op.get()) {
        Ok(UserConsentVerifierAvailability::Available) => HelloAvailabilityData {
            available: true,
            status: "available".to_string(),
            message: "Windows Hello (UserConsentVerifier) listo en este equipo.".to_string(),
        },
        Ok(UserConsentVerifierAvailability::DeviceNotPresent) => HelloAvailabilityData {
            available: false,
            status: "device_not_present".to_string(),
            message: "No se detectó un dispositivo biométrico ni PIN de Windows Hello.".to_string(),
        },
        Ok(UserConsentVerifierAvailability::NotConfiguredForUser) => HelloAvailabilityData {
            available: false,
            status: "not_configured".to_string(),
            message: "Windows Hello no está configurado para esta cuenta de Windows.".to_string(),
        },
        Ok(UserConsentVerifierAvailability::DisabledByPolicy) => HelloAvailabilityData {
            available: false,
            status: "disabled_by_policy".to_string(),
            message: "Windows Hello está deshabilitado por política del sistema.".to_string(),
        },
        Ok(UserConsentVerifierAvailability::DeviceBusy) => HelloAvailabilityData {
            available: false,
            status: "device_busy".to_string(),
            message: "El sensor de Windows Hello está ocupado en este momento.".to_string(),
        },
        Ok(_) => HelloAvailabilityData {
            available: false,
            status: "unavailable".to_string(),
            message: "Windows Hello no está disponible en este equipo.".to_string(),
        },
        Err(e) => HelloAvailabilityData {
            available: false,
            status: "error".to_string(),
            message: format!("No se pudo consultar Windows Hello: {e}"),
        },
    }
}

#[cfg(not(windows))]
pub fn check_windows_hello_availability() -> HelloAvailabilityData {
    HelloAvailabilityData {
        available: false,
        status: "unsupported_os".to_string(),
        message: "Windows Hello nativo solo está disponible en Windows 10/11.".to_string(),
    }
}

/// Requests real native Windows Hello biometric/PIN consent via WinRT `UserConsentVerifier`.
/// Strictly fail-closed: any error, unavailability, or cancellation returns `Err`.
#[cfg(windows)]
pub fn request_windows_hello_verification(reason: &str) -> Result<HelloVerifyData, VaultError> {
    use windows::core::HSTRING;
    use windows::Security::Credentials::UI::{
        UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
    };

    let availability = UserConsentVerifier::CheckAvailabilityAsync()
        .and_then(|op| op.get())
        .map_err(|e| VaultError::dpapi(format!("No se pudo consultar Windows Hello: {e}")))?;

    if availability != UserConsentVerifierAvailability::Available {
        return Err(VaultError::hello_cancelled(
            "Windows Hello no está disponible o configurado en este equipo. Configura un PIN/huella en Windows.",
        ));
    }

    let clean_reason = if reason.trim().is_empty() {
        "Verificar identidad en Luixiang Desktop Notch"
    } else {
        reason.trim()
    };
    let prompt = HSTRING::from(clean_reason);
    let result = UserConsentVerifier::RequestVerificationAsync(&prompt)
        .and_then(|op| op.get())
        .map_err(|e| VaultError::hello_cancelled(format!("Verificación Windows Hello fallida: {e}")))?;

    if result == UserConsentVerificationResult::Verified {
        Ok(HelloVerifyData {
            verified: true,
            message: format!("Verificado con Windows Hello · {clean_reason}"),
        })
    } else {
        Err(VaultError::hello_cancelled(
            "El usuario canceló o no completó la verificación de Windows Hello.",
        ))
    }
}

#[cfg(not(windows))]
pub fn request_windows_hello_verification(_reason: &str) -> Result<HelloVerifyData, VaultError> {
    Err(VaultError::hello_cancelled(
        "Windows Hello nativo solo está disponible en Windows 10/11.",
    ))
}

/// Bounded grace window used when `auto_lock_minutes == 0` ("always lock on close")
/// so an immediately following clipboard IPC call after `vault_hello_verify` succeeds
/// without creating an unbounded lease.
pub const ZERO_AUTO_LOCK_GRACE_SECS: u64 = 30;
/// Maximum allowed unlock lease duration in minutes (mirrors `AppPersistedSettings::enforce_invariants`).
pub const MAX_UNLOCK_LEASE_MINUTES: u32 = 15;

/// Monotonic backend unlock lease for Windows Hello protected clipboard operations.
///
/// Stored in `AppRuntimeState` as the single source of truth; granted by `vault_hello_verify`,
/// enforced by clipboard IPC handlers, and revoked immediately on `WTS_SESSION_LOCK` or
/// `protect_clipboard` policy toggles.
#[derive(Debug, Default)]
pub struct HelloUnlockLease {
    deadline: Mutex<Option<Instant>>,
}

impl HelloUnlockLease {
    pub fn new() -> Self {
        Self {
            deadline: Mutex::new(None),
        }
    }

    /// Maps `face_id_hello_config.auto_lock_minutes` to a strictly bounded monotonic duration.
    pub fn duration_for_auto_lock_minutes(auto_lock_minutes: u32) -> Duration {
        match auto_lock_minutes {
            0 => Duration::from_secs(ZERO_AUTO_LOCK_GRACE_SECS),
            2 | 5 | 15 => Duration::from_secs(u64::from(auto_lock_minutes) * 60),
            _ => Duration::from_secs(5 * 60),
        }
    }

    pub fn grant_for_minutes(&self, auto_lock_minutes: u32) {
        self.grant_for_minutes_at(Instant::now(), auto_lock_minutes);
    }

    pub fn grant_for_minutes_at(&self, now: Instant, auto_lock_minutes: u32) {
        let duration = Self::duration_for_auto_lock_minutes(auto_lock_minutes);
        self.grant_for_duration_at(now, duration);
    }

    pub fn grant_for_duration_at(&self, now: Instant, duration: Duration) {
        let max_duration = Duration::from_secs(u64::from(MAX_UNLOCK_LEASE_MINUTES) * 60);
        let bounded = duration.min(max_duration);
        let mut guard = self
            .deadline
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = now.checked_add(bounded);
    }

    pub fn is_unlocked(&self) -> bool {
        self.is_unlocked_at(Instant::now())
    }

    /// Fail-closed check: returns `false` if absent, expired, or if the lock is poisoned.
    pub fn is_unlocked_at(&self, now: Instant) -> bool {
        let Ok(guard) = self.deadline.lock() else {
            return false;
        };
        guard.map(|deadline| now < deadline).unwrap_or(false)
    }

    pub fn revoke(&self) {
        let mut guard = self
            .deadline
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *guard = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HelloFallbackPolicy {
    /// Strictly fail-closed: any unavailability (`device_not_present`, `not_configured`, etc.) returns `Err`.
    FailClosed,
    /// Interactive CredUI fallback: reserved exclusively for `vault_prompt_store` initial credential entry
    /// when Windows Hello hardware is absent or not configured on the machine.
    AllowCredUiFallbackWhenUnconfigured,
}

fn verify_windows_hello_if_required_with<FAvail, FVerify>(
    require_windows_hello: bool,
    reason: &str,
    policy: HelloFallbackPolicy,
    check_availability: FAvail,
    request_verification: FVerify,
) -> Result<(), VaultError>
where
    FAvail: FnOnce() -> HelloAvailabilityData,
    FVerify: FnOnce(&str) -> Result<HelloVerifyData, VaultError>,
{
    if !require_windows_hello {
        return Ok(());
    }
    let avail = check_availability();
    if !avail.available {
        if policy == HelloFallbackPolicy::AllowCredUiFallbackWhenUnconfigured
            && matches!(avail.status.as_str(), "device_not_present" | "not_configured")
        {
            return Ok(());
        }
        let message = if avail.message.trim().is_empty() {
            "Windows Hello no está disponible o configurado en este equipo. Configura un PIN/huella en Windows."
                .to_string()
        } else {
            avail.message
        };
        return Err(VaultError::hello_cancelled(message));
    }

    let res = request_verification(reason)?;
    if res.verified {
        Ok(())
    } else {
        Err(VaultError::hello_cancelled(
            "El usuario canceló o no completó la verificación de Windows Hello.",
        ))
    }
}

/// Strictly fail-closed Windows Hello check for headless vault operations
/// (`vault_verify_gemini`, `vault_revoke`). Returns `Err` on `device_not_present`
/// and `not_configured` rather than silently bypassing verification.
fn verify_windows_hello_if_required(
    require_windows_hello: bool,
    reason: &str,
) -> Result<(), VaultError> {
    verify_windows_hello_if_required_with(
        require_windows_hello,
        reason,
        HelloFallbackPolicy::FailClosed,
        check_windows_hello_availability,
        request_windows_hello_verification,
    )
}

/// Windows Hello check for interactive `vault_prompt_store`, preserving CredUI fallback
/// solely when hardware is absent (`device_not_present`) or not configured (`not_configured`).
fn verify_windows_hello_for_prompt_store(
    require_windows_hello: bool,
    reason: &str,
) -> Result<(), VaultError> {
    verify_windows_hello_if_required_with(
        require_windows_hello,
        reason,
        HelloFallbackPolicy::AllowCredUiFallbackWhenUnconfigured,
        check_windows_hello_availability,
        request_windows_hello_verification,
    )
}

/// Checks metadata status of a DPAPI slot without exposing the secret.
pub fn vault_status(target: &str, hello_protected: bool) -> Result<VaultStatusData, VaultError> {
    let canonical = validate_vault_target(target)?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Security::Credentials::{
            CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
        };

        let wide_target = to_wide_null(canonical);
        let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

        // SAFETY: `wide_target` is null-terminated; `cred_ptr` is freed via `CredFree` on success.
        let read_res = unsafe {
            CredReadW(
                PCWSTR(wide_target.as_ptr()),
                CRED_TYPE_GENERIC,
                0,
                &mut cred_ptr,
            )
        };

        match read_res {
            Ok(()) if !cred_ptr.is_null() => {
                let updated_iso = unsafe {
                    let ft = (*cred_ptr).LastWritten;
                    CredFree(cred_ptr as *const std::ffi::c_void);
                    filetime_to_iso_utc(ft)
                };
                Ok(VaultStatusData {
                    target: canonical.to_string(),
                    state: "linked".to_string(),
                    storage: VAULT_STORAGE_LABEL.to_string(),
                    hello_protected,
                    updated_at_iso: Some(updated_iso),
                })
            }
            _ => Ok(VaultStatusData {
                target: canonical.to_string(),
                state: "revoked".to_string(),
                storage: VAULT_STORAGE_LABEL.to_string(),
                hello_protected,
                updated_at_iso: None,
            }),
        }
    }

    #[cfg(not(windows))]
    {
        Ok(VaultStatusData {
            target: canonical.to_string(),
            state: "revoked".to_string(),
            storage: VAULT_STORAGE_LABEL.to_string(),
            hello_protected,
            updated_at_iso: None,
        })
    }
}

/// Internal crate-only helper to read a secret into a `Zeroizing<String>`.
/// NEVER exposed over IPC.
#[cfg(windows)]
pub(crate) fn read_secret_zeroized(target: &str) -> Result<Zeroizing<String>, VaultError> {
    let canonical = validate_vault_target(target)?;

    use windows::core::PCWSTR;
    use windows::Win32::Security::Credentials::{
        CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
    };

    let wide_target = to_wide_null(canonical);
    let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    // SAFETY: `wide_target` is valid UTF-16; returned pointer is freed before returning.
    unsafe {
        CredReadW(
            PCWSTR(wide_target.as_ptr()),
            CRED_TYPE_GENERIC,
            0,
            &mut cred_ptr,
        )
        .map_err(|_| {
            VaultError::not_found(format!(
                "No existe credencial almacenada en el slot {canonical}."
            ))
        })?;

        if cred_ptr.is_null() {
            return Err(VaultError::not_found(format!(
                "Credencial vacía en el slot {canonical}."
            )));
        }

        let blob_len = (*cred_ptr).CredentialBlobSize as usize;
        let blob_ptr = (*cred_ptr).CredentialBlob;
        let secret = if blob_ptr.is_null() || blob_len == 0 {
            Zeroizing::new(String::new())
        } else {
            let slice = std::slice::from_raw_parts(blob_ptr, blob_len);
            Zeroizing::new(String::from_utf8_lossy(slice).trim().to_string())
        };

        CredFree(cred_ptr as *const std::ffi::c_void);

        if secret.is_empty() {
            return Err(VaultError::not_found(format!(
                "El slot {canonical} está vacío."
            )));
        }
        Ok(secret)
    }
}

/// Reads the DeskDeck Bearer token from Windows DPAPI if present; returns `None` if absent.
pub(crate) fn read_bridge_token_optional() -> Option<Zeroizing<String>> {
    #[cfg(windows)]
    {
        read_secret_zeroized(VAULT_TARGET_DESKDECK).ok()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Reads or lazily generates the internal 256-bit master HMAC key in Windows Credential Manager
/// (DPAPI) used to compute keyed SHA-256 digests for per-device Android bridge tokens.
pub(crate) fn read_or_create_bridge_hmac_key() -> Option<Zeroizing<Vec<u8>>> {
    #[cfg(windows)]
    {
        use ring::rand::{SecureRandom, SystemRandom};
        use windows::core::PCWSTR;
        use windows::Win32::Security::Credentials::{
            CredFree, CredReadW, CREDENTIALW, CRED_TYPE_GENERIC,
        };

        let wide_target = to_wide_null(VAULT_TARGET_DESKDECK_HMAC_KEY);
        let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

        let existing = unsafe {
            match CredReadW(
                PCWSTR(wide_target.as_ptr()),
                CRED_TYPE_GENERIC,
                0,
                &mut cred_ptr,
            ) {
                Ok(()) if !cred_ptr.is_null() => {
                    let blob_len = (*cred_ptr).CredentialBlobSize as usize;
                    let blob_ptr = (*cred_ptr).CredentialBlob;
                    let raw = if blob_ptr.is_null() || blob_len == 0 {
                        Zeroizing::new(Vec::new())
                    } else {
                        let slice = std::slice::from_raw_parts(blob_ptr, blob_len);
                        Zeroizing::new(slice.to_vec())
                    };
                    CredFree(cred_ptr as *const std::ffi::c_void);
                    if raw.is_empty() {
                        None
                    } else {
                        Some(raw)
                    }
                }
                _ => None,
            }
        };

        if let Some(key) = existing {
            return Some(key);
        }

        let mut random_key = Zeroizing::new(vec![0u8; 32]);
        if SystemRandom::new().fill(&mut random_key).is_err() {
            return None;
        }
        let mut hex = Zeroizing::new(String::with_capacity(64));
        for b in random_key.iter() {
            use std::fmt::Write as _;
            let _ = write!(&mut *hex, "{b:02x}");
        }
        if write_secret_dpapi(VAULT_TARGET_DESKDECK_HMAC_KEY, &hex).is_err() {
            return None;
        }
        Some(Zeroizing::new(hex.as_bytes().to_vec()))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
fn write_secret_dpapi(target: &str, secret: &Zeroizing<String>) -> Result<String, VaultError> {
    use windows::core::PWSTR;
    use windows::Win32::Security::Credentials::{
        CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
    };

    let mut target_w = to_wide_null(target);
    let mut user_w = to_wide_null("luixiang-user");
    let mut secret_bytes = Zeroizing::new(secret.as_bytes().to_vec());

    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_w.as_mut_ptr()),
        UserName: PWSTR(user_w.as_mut_ptr()),
        CredentialBlobSize: secret_bytes.len() as u32,
        CredentialBlob: secret_bytes.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };

    // SAFETY: All buffers live for the duration of `CredWriteW`.
    unsafe {
        CredWriteW(&cred, 0)
            .map_err(|e| VaultError::dpapi(format!("CredWriteW falló al cifrar con DPAPI: {e}")))?;
    }

    Ok(now_iso_utc())
}

/// Captures a secret outside the WebView via Windows CredUI and stores it encrypted in DPAPI.
pub fn vault_prompt_store(
    target: &str,
    require_windows_hello: bool,
) -> Result<VaultPromptStoreData, VaultError> {
    let canonical = validate_vault_target(target)?;
    verify_windows_hello_for_prompt_store(
        require_windows_hello,
        &format!("Confirmar acceso a la bóveda DPAPI ({canonical})"),
    )?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{ERROR_CANCELLED, WIN32_ERROR};
        use windows::Win32::Security::Credentials::{
            CredUIPromptForWindowsCredentialsW, CredUnPackAuthenticationBufferW, CREDUIWIN_GENERIC,
            CREDUI_INFOW, CRED_PACK_FLAGS,
        };
        use windows::Win32::System::Com::CoTaskMemFree;

        let caption = to_wide_null("Luixiang — Bóveda Nativa DPAPI");
        let message = to_wide_null(if canonical == VAULT_TARGET_GEMINI {
            "Introduce tu clave de Gemini API en el campo Contraseña (el usuario puede quedar como luixiang). Se cifrará con Windows DPAPI sin tocar el navegador."
        } else {
            "Introduce el Bearer token para Android Bridge (DeskDeck) en el campo Contraseña. Se cifrará con Windows DPAPI."
        });

        let parent_hwnd = unsafe { windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
        let ui_info = CREDUI_INFOW {
            cbSize: std::mem::size_of::<CREDUI_INFOW>() as u32,
            hwndParent: parent_hwnd,
            pszMessageText: PCWSTR(message.as_ptr()),
            pszCaptionText: PCWSTR(caption.as_ptr()),
            hbmBanner: Default::default(),
        };

        let mut auth_package: u32 = 0;
        let mut out_auth_buf: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut out_auth_size: u32 = 0;
        let mut save_checked = windows::Win32::Foundation::BOOL(0);

        // SAFETY: Valid pointers passed to CredUI; output buffer freed with CoTaskMemFree.
        let status = unsafe {
            CredUIPromptForWindowsCredentialsW(
                Some(&ui_info),
                0,
                &mut auth_package,
                None,
                0,
                &mut out_auth_buf,
                &mut out_auth_size,
                Some(&mut save_checked),
                CREDUIWIN_GENERIC,
            )
        };

        if status == ERROR_CANCELLED.0 {
            return Err(VaultError::hello_cancelled(
                "Captura de credencial cancelada por el usuario.",
            ));
        }
        if status != 0 || out_auth_buf.is_null() {
            return Err(VaultError::dpapi(format!(
                "CredUI devolvió error Win32 {:?}.",
                WIN32_ERROR(status)
            )));
        }

        let mut user_buf = vec![0u16; 256];
        let mut user_len = user_buf.len() as u32;
        let mut domain_buf = vec![0u16; 256];
        let mut domain_len = domain_buf.len() as u32;
        let mut pass_buf = Zeroizing::new(vec![0u16; 1024]);
        let mut pass_len = pass_buf.len() as u32;

        // SAFETY: `out_auth_buf` is valid for `out_auth_size` bytes; buffers are sized accurately.
        let unpack_res = unsafe {
            let r = CredUnPackAuthenticationBufferW(
                CRED_PACK_FLAGS(0),
                out_auth_buf,
                out_auth_size,
                windows::core::PWSTR(user_buf.as_mut_ptr()),
                &mut user_len,
                windows::core::PWSTR(domain_buf.as_mut_ptr()),
                Some(&mut domain_len),
                windows::core::PWSTR(pass_buf.as_mut_ptr()),
                &mut pass_len,
            );
            // Zero and free the raw CredUI auth buffer before exiting scope
            std::ptr::write_bytes(out_auth_buf as *mut u8, 0, out_auth_size as usize);
            CoTaskMemFree(Some(out_auth_buf));
            r
        };

        unpack_res.map_err(|e| {
            VaultError::dpapi(format!("No se pudo desempaquetar la credencial de CredUI: {e}"))
        })?;

        let trimmed_len = pass_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(pass_len.saturating_sub(1) as usize);
        let secret = Zeroizing::new(
            String::from_utf16_lossy(&pass_buf[..trimmed_len])
                .trim()
                .to_string(),
        );

        if secret.is_empty() {
            return Err(VaultError::invalid_payload(
                "El campo de contraseña/clave no puede estar vacío.",
            ));
        }

        let updated_at_iso = write_secret_dpapi(canonical, &secret)?;
        Ok(VaultPromptStoreData {
            state: "linked".to_string(),
            updated_at_iso,
        })
    }

    #[cfg(not(windows))]
    {
        Err(VaultError::dpapi(
            "Windows DPAPI solo está disponible en Windows 10/11.",
        ))
    }
}

fn validate_gemini_model_id(model: &str) -> Result<&str, VaultError> {
    let trimmed = model.trim();
    if trimmed.is_empty() {
        return Ok("gemini-2.5-flash");
    }
    if trimmed.len() > 64
        || trimmed == "."
        || trimmed == ".."
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(VaultError::invalid_payload(
            "Identificador de modelo Gemini inválido (solo se permiten 1..=64 caracteres [A-Za-z0-9._-]).",
        ));
    }
    Ok(trimmed)
}

/// Validates live Gemini API connectivity directly from Rust using the DPAPI-stored secret.
pub fn vault_verify_gemini(
    target: &str,
    model: &str,
    require_windows_hello: bool,
) -> Result<VaultVerifyGeminiData, VaultError> {
    let canonical = validate_vault_target(target)?;
    if canonical != VAULT_TARGET_GEMINI {
        return Err(VaultError::invalid_payload(
            "vault_verify_gemini solo admite el slot luixiang/gemini_api.",
        ));
    }

    let clean_model = validate_gemini_model_id(model)?;

    verify_windows_hello_if_required(
        require_windows_hello,
        "Verificar conectividad Gemini API desde la bóveda DPAPI",
    )?;

    #[cfg(windows)]
    {
        use crate::ai_service::{
            mark_dictation_primary_unavailable, GEMINI_DICTATION_FALLBACK_MODEL,
            GEMINI_DICTATION_PRIMARY_MODEL,
        };

        let api_key = read_secret_zeroized(canonical)?;
        let started = Instant::now();
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| VaultError::dpapi(format!("Error creando cliente HTTPS: {e}")))?;

        let primary_url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}",
            clean_model
        );

        let response = client
            .get(&primary_url)
            .header("x-goog-api-key", api_key.as_str())
            .send();

        match response {
            Ok(resp) => {
                let status = resp.status();
                if status.is_success() {
                    if clean_model == GEMINI_DICTATION_PRIMARY_MODEL {
                        mark_dictation_primary_unavailable(false);
                    }
                    let latency_ms = started.elapsed().as_millis() as u64;
                    Ok(VaultVerifyGeminiData {
                        reachable: true,
                        latency_ms,
                        model: clean_model.to_string(),
                        message: "OK — Conexión verificada desde bóveda DPAPI.".to_string(),
                    })
                } else if status.as_u16() == 404 && clean_model == GEMINI_DICTATION_PRIMARY_MODEL {
                    mark_dictation_primary_unavailable(true);
                    let fallback_url = format!(
                        "https://generativelanguage.googleapis.com/v1beta/models/{}",
                        GEMINI_DICTATION_FALLBACK_MODEL
                    );
                    let fallback_resp = client
                        .get(&fallback_url)
                        .header("x-goog-api-key", api_key.as_str())
                        .send();
                    let latency_ms = started.elapsed().as_millis() as u64;
                    match fallback_resp {
                        Ok(fb) if fb.status().is_success() => Ok(VaultVerifyGeminiData {
                            reachable: true,
                            latency_ms,
                            model: GEMINI_DICTATION_FALLBACK_MODEL.to_string(),
                            message: format!(
                                "OK — {GEMINI_DICTATION_PRIMARY_MODEL} devolvió HTTP 404; dictado y Ask AI listos vía {GEMINI_DICTATION_FALLBACK_MODEL}."
                            ),
                        }),
                        Ok(fb) => Ok(VaultVerifyGeminiData {
                            reachable: false,
                            latency_ms,
                            model: GEMINI_DICTATION_FALLBACK_MODEL.to_string(),
                            message: format!(
                                "Gemini API respondió HTTP {} en fallback {GEMINI_DICTATION_FALLBACK_MODEL}.",
                                fb.status().as_u16()
                            ),
                        }),
                        Err(err) => Ok(VaultVerifyGeminiData {
                            reachable: false,
                            latency_ms,
                            model: GEMINI_DICTATION_FALLBACK_MODEL.to_string(),
                            message: format!("Error de red verificando fallback Gemini API: {err}"),
                        }),
                    }
                } else {
                    let latency_ms = started.elapsed().as_millis() as u64;
                    Ok(VaultVerifyGeminiData {
                        reachable: false,
                        latency_ms,
                        model: clean_model.to_string(),
                        message: format!("Gemini API respondió HTTP {}.", status.as_u16()),
                    })
                }
            }
            Err(err) => {
                let latency_ms = started.elapsed().as_millis() as u64;
                Ok(VaultVerifyGeminiData {
                    reachable: false,
                    latency_ms,
                    model: clean_model.to_string(),
                    message: format!("Error de red verificando Gemini API: {err}"),
                })
            }
        }
    }

    #[cfg(not(windows))]
    {
        Err(VaultError::dpapi(
            "vault_verify_gemini requiere entorno Windows DPAPI.",
        ))
    }
}

/// Removes a credential slot from Windows Credential Manager.
pub fn vault_revoke(
    target: &str,
    require_windows_hello: bool,
) -> Result<VaultRevokeData, VaultError> {
    let canonical = validate_vault_target(target)?;
    verify_windows_hello_if_required(
        require_windows_hello,
        &format!("Revocar credencial DPAPI ({canonical})"),
    )?;

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};

        let wide_target = to_wide_null(canonical);
        // SAFETY: `wide_target` is null-terminated UTF-16.
        let _ = unsafe { CredDeleteW(PCWSTR(wide_target.as_ptr()), CRED_TYPE_GENERIC, 0) };
    }

    Ok(VaultRevokeData {
        state: "revoked".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_allowlisted_vault_targets() {
        assert!(validate_vault_target(VAULT_TARGET_GEMINI).is_ok());
        assert!(validate_vault_target(VAULT_TARGET_DESKDECK).is_ok());
        assert!(validate_vault_target("arbitrary/secret").is_err());
    }

    #[test]
    fn formats_iso_utc_timestamps() {
        assert_eq!(format_unix_secs_iso(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_unix_secs_iso(1_765_630_800), "2025-12-13T13:00:00Z");
    }

    #[test]
    fn validate_gemini_model_id_blocks_path_and_query_traversal() {
        assert_eq!(validate_gemini_model_id("").unwrap(), "gemini-2.5-flash");
        assert_eq!(validate_gemini_model_id("  ").unwrap(), "gemini-2.5-flash");
        assert_eq!(
            validate_gemini_model_id("gemini-2.5-flash-lite").unwrap(),
            "gemini-2.5-flash-lite"
        );
        assert_eq!(
            validate_gemini_model_id("gemini_2.0-pro.exp").unwrap(),
            "gemini_2.0-pro.exp"
        );

        let too_long = "a".repeat(65);
        for bad in [
            "../models/gemini-2.5-flash",
            "gemini-2.5-flash?key=injected",
            "gemini-2.5-flash/subpath",
            "gemini-2.5-flash#frag",
            "gemini 2.5",
            "..",
            ".",
            too_long.as_str(),
        ] {
            assert!(
                validate_gemini_model_id(bad).is_err(),
                "Expected invalid model id to be rejected: {bad}"
            );
        }
    }

    #[test]
    fn headless_vault_operations_fail_closed_when_hello_hardware_missing_or_unconfigured() {
        for status in ["device_not_present", "not_configured", "disabled_by_policy"] {
            let mut prompt_invoked = false;
            let res = verify_windows_hello_if_required_with(
                true,
                "Verificar conectividad Gemini API desde la bóveda DPAPI",
                HelloFallbackPolicy::FailClosed,
                || HelloAvailabilityData {
                    available: false,
                    status: status.to_string(),
                    message: format!("Unavailable: {status}"),
                },
                |_| {
                    prompt_invoked = true;
                    Ok(HelloVerifyData {
                        verified: true,
                        message: "Verified".to_string(),
                    })
                },
            );

            let err = res.expect_err("FailClosed policy must reject unavailable Windows Hello");
            assert_eq!(err.code, "VAULT_HELLO_CANCELLED");
            assert!(
                !prompt_invoked,
                "Verification prompt should not run when availability already failed closed ({status})"
            );
        }
    }

    #[test]
    fn prompt_store_allows_credui_fallback_only_for_device_not_present_or_not_configured() {
        for status in ["device_not_present", "not_configured"] {
            let res = verify_windows_hello_if_required_with(
                true,
                "Confirmar acceso a la bóveda DPAPI",
                HelloFallbackPolicy::AllowCredUiFallbackWhenUnconfigured,
                || HelloAvailabilityData {
                    available: false,
                    status: status.to_string(),
                    message: format!("Unavailable: {status}"),
                },
                |_| panic!("should degrade to CredUI without calling UserConsentVerifier"),
            );
            assert!(
                res.is_ok(),
                "Expected CredUI fallback for {status} in vault_prompt_store"
            );
        }

        for status in ["disabled_by_policy", "device_busy", "error"] {
            let res = verify_windows_hello_if_required_with(
                true,
                "Confirmar acceso a la bóveda DPAPI",
                HelloFallbackPolicy::AllowCredUiFallbackWhenUnconfigured,
                || HelloAvailabilityData {
                    available: false,
                    status: status.to_string(),
                    message: format!("Unavailable: {status}"),
                },
                |_| panic!("should fail closed before prompting"),
            );
            assert_eq!(
                res.expect_err("non-unconfigured error must still fail closed")
                    .code,
                "VAULT_HELLO_CANCELLED"
            );
        }
    }

    #[test]
    fn hello_unlock_lease_enforces_bounded_monotonic_expiry_and_revocation() {
        let lease = HelloUnlockLease::new();
        let t0 = Instant::now();
        assert!(!lease.is_unlocked_at(t0));

        // Out-of-range auto_lock_minutes is normalized to 5 minutes (never unbounded)
        assert_eq!(
            HelloUnlockLease::duration_for_auto_lock_minutes(u32::MAX),
            Duration::from_secs(5 * 60)
        );
        assert_eq!(
            HelloUnlockLease::duration_for_auto_lock_minutes(15),
            Duration::from_secs(15 * 60)
        );
        assert_eq!(
            HelloUnlockLease::duration_for_auto_lock_minutes(0),
            Duration::from_secs(ZERO_AUTO_LOCK_GRACE_SECS)
        );

        lease.grant_for_minutes_at(t0, 2);
        assert!(lease.is_unlocked_at(t0 + Duration::from_secs(119)));
        assert!(!lease.is_unlocked_at(t0 + Duration::from_secs(120)));

        lease.grant_for_minutes_at(t0, 5);
        assert!(lease.is_unlocked_at(t0 + Duration::from_secs(60)));
        lease.revoke();
        assert!(!lease.is_unlocked_at(t0 + Duration::from_secs(60)));
    }
}
