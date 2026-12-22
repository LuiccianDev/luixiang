//! Pure-Rust X.509 v3 P-256 Self-Signed Certificate Builder + Windows DPAPI Key Protection
//!
//! Security guarantees:
//! - Private key (`lan-bridge.key.dpapi`) is encrypted at rest with Win32 `CryptProtectData`
//!   (`CRYPTPROTECT_UI_FORBIDDEN`) and decrypted only into `Zeroizing<Vec<u8>>`.
//! - Public certificate (`lan-bridge.pem`) carries `subjectAltName` IPv4 & `.local` entries
//!   and its uppercase colon-separated `SHA-256` fingerprint is pinned in the ephemeral QR code.
//! - `rustls::ServerConfig` strictly permits **TLS 1.3 ONLY** (`&[&rustls::version::TLS13]`).

use std::fs;
use std::io::Write;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use ring::digest::{digest, SHA256};
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_ASN1_SIGNING};
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use zeroize::Zeroizing;

use crate::storage::replace_file_atomically;

pub const LAN_CERT_PEM_FILE: &str = "lan-bridge.pem";
pub const LAN_KEY_DPAPI_FILE: &str = "lan-bridge.key.dpapi";
const CERT_VALIDITY_DAYS: u64 = 365;
const CERT_CLOCK_SKEW_SECS: u64 = 300;
const CERT_MIN_REMAINING_SECS: u64 = 86_400;

#[derive(Clone)]
pub struct LanTlsMaterial {
    pub cert_pem_path: PathBuf,
    pub key_dpapi_path: PathBuf,
    pub cert_der: Vec<u8>,
    pub fingerprint_sha256: String,
    pub san_ips: Vec<Ipv4Addr>,
    pub dns_names: Vec<String>,
    pub server_config: Arc<rustls::ServerConfig>,
}

/// Computes uppercase colon-separated SHA-256 certificate pin (`"AA:BB:...:ZZ"`).
pub fn format_sha256_fingerprint(cert_der: &[u8]) -> String {
    let hash = digest(&SHA256, cert_der);
    hash.as_ref()
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// Short 4-byte uppercase prefix for UI badges and mDNS TXT hints (`"AA:BB:CC:DD"`).
pub fn fingerprint_short_prefix(fingerprint_sha256: &str) -> String {
    fingerprint_sha256
        .split(':')
        .take(4)
        .collect::<Vec<_>>()
        .join(":")
}

// ============================================================================
// Windows DPAPI Binary Protection (`CryptProtectData` / `CryptUnprotectData`)
// ============================================================================

#[cfg(windows)]
struct LocalAllocGuard {
    ptr: *mut u8,
    len: usize,
    zero_on_drop: bool,
}

#[cfg(windows)]
impl Drop for LocalAllocGuard {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            // SAFETY: `ptr` was allocated by Win32 DPAPI (`LocalAlloc`) with length `len`.
            unsafe {
                if self.zero_on_drop && self.len > 0 {
                    std::ptr::write_bytes(self.ptr, 0, self.len);
                }
                let _ = windows::Win32::Foundation::LocalFree(windows::Win32::Foundation::HLOCAL(
                    self.ptr as *mut std::ffi::c_void,
                ));
            }
        }
    }
}

/// Encrypts binary key material using the current Windows user's DPAPI key without UI prompts.
pub fn protect_bytes_dpapi(plaintext: &[u8]) -> Result<Vec<u8>, String> {
    if plaintext.is_empty() {
        return Err("Cannot DPAPI-protect an empty payload".to_string());
    }

    #[cfg(windows)]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Security::Cryptography::{
            CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let descr: Vec<u16> = "Luixiang LAN Bridge TLS Private Key"
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(plaintext.len())
                .map_err(|_| "DPAPI input buffer exceeds u32 length".to_string())?,
            pbData: plaintext.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();

        // SAFETY: `in_blob` points to `plaintext` for the duration of the call; `out_blob` is freed via RAII `LocalAllocGuard`.
        unsafe {
            CryptProtectData(
                &in_blob,
                PCWSTR(descr.as_ptr()),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
            .map_err(|e| format!("CryptProtectData failed: {e}"))?;
        }

        let guard = LocalAllocGuard {
            ptr: out_blob.pbData,
            len: out_blob.cbData as usize,
            zero_on_drop: false,
        };
        if guard.ptr.is_null() || guard.len == 0 {
            return Err("CryptProtectData returned an empty buffer".to_string());
        }
        // SAFETY: `guard.ptr` is valid for `guard.len` bytes until `guard` drops.
        let encrypted = unsafe { std::slice::from_raw_parts(guard.ptr, guard.len) }.to_vec();
        Ok(encrypted)
    }

    #[cfg(not(windows))]
    {
        Err("Windows DPAPI is only available on Windows".to_string())
    }
}

/// Decrypts DPAPI-protected binary key material into a `Zeroizing<Vec<u8>>`.
pub fn unprotect_bytes_dpapi(ciphertext: &[u8]) -> Result<Zeroizing<Vec<u8>>, String> {
    if ciphertext.is_empty() {
        return Err("Cannot DPAPI-unprotect an empty payload".to_string());
    }

    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{
            CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: u32::try_from(ciphertext.len())
                .map_err(|_| "DPAPI ciphertext buffer exceeds u32 length".to_string())?,
            pbData: ciphertext.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();

        // SAFETY: `in_blob` points to `ciphertext`; `out_blob` is zeroed and freed via RAII `LocalAllocGuard`.
        unsafe {
            CryptUnprotectData(
                &in_blob,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
            .map_err(|e| format!("CryptUnprotectData failed: {e}"))?;
        }

        let guard = LocalAllocGuard {
            ptr: out_blob.pbData,
            len: out_blob.cbData as usize,
            zero_on_drop: true,
        };
        if guard.ptr.is_null() || guard.len == 0 {
            return Err("CryptUnprotectData returned an empty buffer".to_string());
        }
        // SAFETY: `guard.ptr` is valid for `guard.len` bytes; native buffer is wiped in `Drop`.
        let decrypted =
            Zeroizing::new(unsafe { std::slice::from_raw_parts(guard.ptr, guard.len) }.to_vec());
        Ok(decrypted)
    }

    #[cfg(not(windows))]
    {
        Err("Windows DPAPI is only available on Windows".to_string())
    }
}

// ============================================================================
// Pure-Rust DER / ASN.1 X.509 v3 P-256 Certificate Generator & Parser
// ============================================================================

const OID_ECDSA_WITH_SHA256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x04, 0x03, 0x02];
const OID_EC_PUBLIC_KEY: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
const OID_SECP256R1: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
const OID_COMMON_NAME: &[u8] = &[0x55, 0x04, 0x03];
const OID_ORG_NAME: &[u8] = &[0x55, 0x04, 0x0A];
const OID_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x0F];
const OID_SUBJECT_ALT_NAME: &[u8] = &[0x55, 0x1D, 0x11];
const OID_BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1D, 0x13];
const OID_EXT_KEY_USAGE: &[u8] = &[0x55, 0x1D, 0x25];
const OID_KP_SERVER_AUTH: &[u8] = &[0x2B, 0x06, 0x01, 0x05, 0x05, 0x07, 0x03, 0x01];

fn der_encode_length(len: usize, out: &mut Vec<u8>) {
    if len < 0x80 {
        out.push(len as u8);
    } else {
        let bytes = len.to_be_bytes();
        let first_nz = bytes
            .iter()
            .position(|&b| b != 0)
            .unwrap_or(bytes.len() - 1);
        let slice = &bytes[first_nz..];
        out.push(0x80 | (slice.len() as u8));
        out.extend_from_slice(slice);
    }
}

fn der_tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(2 + content.len() + 4);
    out.push(tag);
    der_encode_length(content.len(), &mut out);
    out.extend_from_slice(content);
    out
}

fn der_sequence(content: &[u8]) -> Vec<u8> {
    der_tlv(0x30, content)
}

fn der_set(content: &[u8]) -> Vec<u8> {
    der_tlv(0x31, content)
}

fn der_oid(oid_bytes: &[u8]) -> Vec<u8> {
    der_tlv(0x06, oid_bytes)
}

fn der_utf8_string(value: &str) -> Vec<u8> {
    der_tlv(0x0C, value.as_bytes())
}

fn der_octet_string(value: &[u8]) -> Vec<u8> {
    der_tlv(0x04, value)
}

fn der_boolean(value: bool) -> Vec<u8> {
    der_tlv(0x01, &[if value { 0xFF } else { 0x00 }])
}

fn der_integer_u8(val: u8) -> Vec<u8> {
    der_tlv(0x02, &[val])
}

fn der_integer_positive_bytes(raw: &[u8]) -> Vec<u8> {
    let trimmed = raw
        .iter()
        .position(|&b| b != 0)
        .map(|idx| &raw[idx..])
        .unwrap_or(&[0x01]);
    let mut buf = Vec::with_capacity(trimmed.len() + 1);
    if trimmed[0] & 0x80 != 0 {
        buf.push(0x00);
    }
    buf.extend_from_slice(trimmed);
    der_tlv(0x02, &buf)
}

fn der_bit_string(bytes: &[u8], unused_bits: u8) -> Vec<u8> {
    let mut content = Vec::with_capacity(1 + bytes.len());
    content.push(unused_bits);
    content.extend_from_slice(bytes);
    der_tlv(0x03, &content)
}

fn unix_secs_to_utc_parts(unix_secs: u64) -> (i64, u64, u64, u64, u64, u64) {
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
    (year, m, d, hour, minute, second)
}

fn der_x509_time(unix_secs: u64) -> Vec<u8> {
    let (year, month, day, hour, minute, second) = unix_secs_to_utc_parts(unix_secs);
    if (1950..=2049).contains(&year) {
        let s = format!(
            "{:02}{:02}{:02}{:02}{:02}{:02}Z",
            year % 100,
            month,
            day,
            hour,
            minute,
            second
        );
        der_tlv(0x17, s.as_bytes())
    } else {
        let s = format!(
            "{:04}{:02}{:02}{:02}{:02}{:02}Z",
            year, month, day, hour, minute, second
        );
        der_tlv(0x18, s.as_bytes())
    }
}

fn build_rdn(oid: &[u8], value: &str) -> Vec<u8> {
    let mut attr = der_oid(oid);
    attr.extend_from_slice(&der_utf8_string(value));
    der_set(&der_sequence(&attr))
}

fn build_x509_name() -> Vec<u8> {
    let mut seq = Vec::new();
    seq.extend_from_slice(&build_rdn(OID_ORG_NAME, "Luixiang Studio"));
    seq.extend_from_slice(&build_rdn(OID_COMMON_NAME, "Luixiang Android Bridge"));
    der_sequence(&seq)
}

fn build_ecdsa_sha256_alg_id() -> Vec<u8> {
    // RFC 5758 §3.2: ecdsa-with-SHA256 parameters MUST be omitted.
    der_sequence(&der_oid(OID_ECDSA_WITH_SHA256))
}

fn build_extension(oid: &[u8], critical: bool, value_der: &[u8]) -> Vec<u8> {
    let mut inner = der_oid(oid);
    if critical {
        inner.extend_from_slice(&der_boolean(true));
    }
    inner.extend_from_slice(&der_octet_string(value_der));
    der_sequence(&inner)
}

fn build_self_signed_p256_cert_der(
    key_pair: &EcdsaKeyPair,
    rng: &SystemRandom,
    san_ips: &[Ipv4Addr],
    dns_names: &[String],
    now_unix_secs: u64,
) -> Result<Vec<u8>, String> {
    let mut serial = [0u8; 16];
    rng.fill(&mut serial)
        .map_err(|_| "SystemRandom failed while generating X.509 serial".to_string())?;
    // Ensure positive non-zero MSB so serialNumber is valid canonical DER INTEGER.
    serial[0] = (serial[0] & 0x7F) | 0x40;

    let version_field = der_tlv(0xA0, &der_integer_u8(2));
    let serial_field = der_integer_positive_bytes(&serial);
    let sig_alg = build_ecdsa_sha256_alg_id();
    let name = build_x509_name();

    let not_before = now_unix_secs.saturating_sub(CERT_CLOCK_SKEW_SECS);
    let not_after = now_unix_secs.saturating_add(CERT_VALIDITY_DAYS * 86_400);
    let mut validity_inner = der_x509_time(not_before);
    validity_inner.extend_from_slice(&der_x509_time(not_after));
    let validity = der_sequence(&validity_inner);

    let mut spki_alg_inner = der_oid(OID_EC_PUBLIC_KEY);
    spki_alg_inner.extend_from_slice(&der_oid(OID_SECP256R1));
    let mut spki_inner = der_sequence(&spki_alg_inner);
    spki_inner.extend_from_slice(&der_bit_string(key_pair.public_key().as_ref(), 0));
    let spki = der_sequence(&spki_inner);

    // Extensions
    let basic_constraints = build_extension(OID_BASIC_CONSTRAINTS, true, &der_sequence(&[]));
    let key_usage = build_extension(OID_KEY_USAGE, true, &der_bit_string(&[0x80], 7));
    let ext_key_usage = build_extension(
        OID_EXT_KEY_USAGE,
        false,
        &der_sequence(&der_oid(OID_KP_SERVER_AUTH)),
    );

    let mut san_items = Vec::new();
    for ip in san_ips {
        san_items.extend_from_slice(&der_tlv(0x87, &ip.octets()));
    }
    for dns in dns_names {
        if !dns.is_empty() && dns.is_ascii() {
            san_items.extend_from_slice(&der_tlv(0x82, dns.as_bytes()));
        }
    }
    let san_ext = build_extension(OID_SUBJECT_ALT_NAME, false, &der_sequence(&san_items));

    let mut exts_seq = Vec::new();
    exts_seq.extend_from_slice(&basic_constraints);
    exts_seq.extend_from_slice(&key_usage);
    exts_seq.extend_from_slice(&ext_key_usage);
    exts_seq.extend_from_slice(&san_ext);
    let extensions_field = der_tlv(0xA3, &der_sequence(&exts_seq));

    let mut tbs_inner = Vec::new();
    tbs_inner.extend_from_slice(&version_field);
    tbs_inner.extend_from_slice(&serial_field);
    tbs_inner.extend_from_slice(&sig_alg);
    tbs_inner.extend_from_slice(&name);
    tbs_inner.extend_from_slice(&validity);
    tbs_inner.extend_from_slice(&name);
    tbs_inner.extend_from_slice(&spki);
    tbs_inner.extend_from_slice(&extensions_field);
    let tbs_cert = der_sequence(&tbs_inner);

    let signature = key_pair
        .sign(rng, &tbs_cert)
        .map_err(|_| "ECDSA P-256 certificate signing failed".to_string())?;

    let mut cert_inner = tbs_cert;
    cert_inner.extend_from_slice(&sig_alg);
    cert_inner.extend_from_slice(&der_bit_string(signature.as_ref(), 0));
    Ok(der_sequence(&cert_inner))
}

fn encode_pem_certificate(cert_der: &[u8]) -> String {
    let b64 = BASE64_STANDARD.encode(cert_der);
    let mut out = String::from("-----BEGIN CERTIFICATE-----\n");
    for chunk in b64.as_bytes().chunks(64) {
        if let Ok(line) = std::str::from_utf8(chunk) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.push_str("-----END CERTIFICATE-----\n");
    out
}

pub fn decode_pem_certificate(pem: &str) -> Result<Vec<u8>, String> {
    const BEGIN: &str = "-----BEGIN CERTIFICATE-----";
    const END: &str = "-----END CERTIFICATE-----";
    let start = pem
        .find(BEGIN)
        .ok_or_else(|| "Missing BEGIN CERTIFICATE PEM marker".to_string())?
        + BEGIN.len();
    let end = pem[start..]
        .find(END)
        .ok_or_else(|| "Missing END CERTIFICATE PEM marker".to_string())?
        + start;
    let body: String = pem[start..end]
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    BASE64_STANDARD
        .decode(body.as_bytes())
        .map_err(|e| format!("Invalid certificate PEM base64: {e}"))
}

// Minimal DER TLV reader to validate existing certificate dates & SANs on reload.
struct DerReader<'a>(&'a [u8]);

impl<'a> DerReader<'a> {
    fn read_tlv(&mut self) -> Result<(u8, &'a [u8]), String> {
        if self.0.len() < 2 {
            return Err("Truncated DER element".to_string());
        }
        let tag = self.0[0];
        let len_byte = self.0[1];
        let mut idx = 2usize;
        let len = if len_byte & 0x80 == 0 {
            len_byte as usize
        } else {
            let count = (len_byte & 0x7F) as usize;
            if count == 0 || count > std::mem::size_of::<usize>() || self.0.len() < 2 + count {
                return Err("Invalid DER length encoding".to_string());
            }
            let mut v = 0usize;
            for &b in &self.0[2..2 + count] {
                v = (v << 8) | (b as usize);
            }
            idx += count;
            v
        };
        if self.0.len() < idx + len {
            return Err("DER element extends beyond buffer".to_string());
        }
        let value = &self.0[idx..idx + len];
        self.0 = &self.0[idx + len..];
        Ok((tag, value))
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn civil_to_unix_secs(
    year: i64,
    month: u64,
    day: u64,
    hour: u64,
    minute: u64,
    second: u64,
) -> Result<u64, String> {
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || minute > 59
        || second > 59
    {
        return Err("Invalid X.509 timestamp components".to_string());
    }
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m_adj = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * m_adj + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe as i64 - 719_468;
    if days < 0 {
        return Err("Timestamp precedes Unix epoch".to_string());
    }
    Ok((days as u64) * 86_400 + hour * 3_600 + minute * 60 + second)
}

fn parse_der_x509_time(tag: u8, bytes: &[u8]) -> Result<u64, String> {
    let s = std::str::from_utf8(bytes).map_err(|_| "Invalid UTF-8 in X.509 time".to_string())?;
    let digits = s
        .strip_suffix('Z')
        .ok_or_else(|| "X.509 time must end with Z".to_string())?;
    match tag {
        0x17 if digits.len() == 12 => {
            let yy: i64 = digits[0..2]
                .parse()
                .map_err(|_| "Bad UTCTime year".to_string())?;
            let year = if yy >= 50 { 1900 + yy } else { 2000 + yy };
            let month: u64 = digits[2..4]
                .parse()
                .map_err(|_| "Bad UTCTime month".to_string())?;
            let day: u64 = digits[4..6]
                .parse()
                .map_err(|_| "Bad UTCTime day".to_string())?;
            let hour: u64 = digits[6..8]
                .parse()
                .map_err(|_| "Bad UTCTime hour".to_string())?;
            let minute: u64 = digits[8..10]
                .parse()
                .map_err(|_| "Bad UTCTime minute".to_string())?;
            let second: u64 = digits[10..12]
                .parse()
                .map_err(|_| "Bad UTCTime second".to_string())?;
            civil_to_unix_secs(year, month, day, hour, minute, second)
        }
        0x18 if digits.len() == 14 => {
            let year: i64 = digits[0..4]
                .parse()
                .map_err(|_| "Bad GeneralizedTime year".to_string())?;
            let month: u64 = digits[4..6]
                .parse()
                .map_err(|_| "Bad GeneralizedTime month".to_string())?;
            let day: u64 = digits[6..8]
                .parse()
                .map_err(|_| "Bad GeneralizedTime day".to_string())?;
            let hour: u64 = digits[8..10]
                .parse()
                .map_err(|_| "Bad GeneralizedTime hour".to_string())?;
            let minute: u64 = digits[10..12]
                .parse()
                .map_err(|_| "Bad GeneralizedTime minute".to_string())?;
            let second: u64 = digits[12..14]
                .parse()
                .map_err(|_| "Bad GeneralizedTime second".to_string())?;
            civil_to_unix_secs(year, month, day, hour, minute, second)
        }
        _ => Err("Unsupported X.509 time tag/format".to_string()),
    }
}

struct ParsedCertMeta {
    not_before: u64,
    not_after: u64,
    san_ips: Vec<Ipv4Addr>,
    san_dns: Vec<String>,
}

fn parse_cert_meta(cert_der: &[u8]) -> Result<ParsedCertMeta, String> {
    let mut root = DerReader(cert_der);
    let (tag, cert_seq) = root.read_tlv()?;
    if tag != 0x30 {
        return Err("Certificate root is not a SEQUENCE".to_string());
    }
    let mut cert_reader = DerReader(cert_seq);
    let (tbs_tag, tbs_bytes) = cert_reader.read_tlv()?;
    if tbs_tag != 0x30 {
        return Err("TBSCertificate is not a SEQUENCE".to_string());
    }
    let mut tbs = DerReader(tbs_bytes);
    let (first_tag, _) = tbs.read_tlv()?;
    if first_tag == 0xA0 {
        // Explicit v3 version consumed; next is serialNumber
        let _serial = tbs.read_tlv()?;
    }
    let _sig_alg = tbs.read_tlv()?;
    let _issuer = tbs.read_tlv()?;
    let (val_tag, val_bytes) = tbs.read_tlv()?;
    if val_tag != 0x30 {
        return Err("Certificate Validity is not a SEQUENCE".to_string());
    }
    let mut val_reader = DerReader(val_bytes);
    let (nb_tag, nb_bytes) = val_reader.read_tlv()?;
    let (na_tag, na_bytes) = val_reader.read_tlv()?;
    let not_before = parse_der_x509_time(nb_tag, nb_bytes)?;
    let not_after = parse_der_x509_time(na_tag, na_bytes)?;

    let _subject = tbs.read_tlv()?;
    let _spki = tbs.read_tlv()?;

    let mut san_ips = Vec::new();
    let mut san_dns = Vec::new();
    while !tbs.is_empty() {
        let (tag, bytes) = tbs.read_tlv()?;
        if tag == 0xA3 {
            let mut ext_wrap = DerReader(bytes);
            let (seq_tag, exts_bytes) = ext_wrap.read_tlv()?;
            if seq_tag != 0x30 {
                return Err("Extensions block is not a SEQUENCE".to_string());
            }
            let mut exts = DerReader(exts_bytes);
            while !exts.is_empty() {
                let (e_tag, e_bytes) = exts.read_tlv()?;
                if e_tag != 0x30 {
                    continue;
                }
                let mut ext = DerReader(e_bytes);
                let (oid_tag, oid_bytes) = ext.read_tlv()?;
                if oid_tag == 0x06 && oid_bytes == OID_SUBJECT_ALT_NAME {
                    let (mut next_tag, mut next_bytes) = ext.read_tlv()?;
                    if next_tag == 0x01 {
                        // optional critical BOOLEAN
                        let pair = ext.read_tlv()?;
                        next_tag = pair.0;
                        next_bytes = pair.1;
                    }
                    if next_tag == 0x04 {
                        let mut san_wrap = DerReader(next_bytes);
                        let (gn_seq_tag, gn_seq_bytes) = san_wrap.read_tlv()?;
                        if gn_seq_tag == 0x30 {
                            let mut gns = DerReader(gn_seq_bytes);
                            while !gns.is_empty() {
                                let (gn_tag, gn_val) = gns.read_tlv()?;
                                match gn_tag {
                                    0x87 if gn_val.len() == 4 => {
                                        san_ips.push(Ipv4Addr::new(
                                            gn_val[0], gn_val[1], gn_val[2], gn_val[3],
                                        ));
                                    }
                                    0x82 => {
                                        if let Ok(s) = std::str::from_utf8(gn_val) {
                                            san_dns.push(s.to_ascii_lowercase());
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(ParsedCertMeta {
        not_before,
        not_after,
        san_ips,
        san_dns,
    })
}

fn normalize_san_inputs(
    san_ips: &[Ipv4Addr],
    dns_names: &[String],
) -> (Vec<Ipv4Addr>, Vec<String>) {
    let mut ips = Vec::new();
    for &ip in san_ips {
        if !ips.contains(&ip) {
            ips.push(ip);
        }
    }
    if ips.is_empty() {
        ips.push(Ipv4Addr::LOCALHOST);
    }

    let mut dns = Vec::new();
    for raw in dns_names {
        let lower = raw.trim().trim_end_matches('.').to_ascii_lowercase();
        if !lower.is_empty() && lower.is_ascii() && !dns.contains(&lower) {
            dns.push(lower);
        }
    }
    if !dns.iter().any(|d| d == "localhost") {
        dns.push("localhost".to_string());
    }
    (ips, dns)
}

fn build_tls13_server_config(
    cert_der: &[u8],
    pkcs8_der: Zeroizing<Vec<u8>>,
) -> Result<Arc<rustls::ServerConfig>, String> {
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let key_der = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(pkcs8_der.to_vec()));
    let cfg = rustls::ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| format!("Failed to restrict ServerConfig to TLS 1.3: {e}"))?
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(cert_der.to_vec())], key_der)
        .map_err(|e| format!("Failed to configure TLS 1.3 ServerConfig: {e}"))?;
    Ok(Arc::new(cfg))
}

fn write_atomic_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create certs directory {}: {e}", parent.display()))?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)
            .map_err(|e| format!("Failed to create {}: {e}", tmp.display()))?;
        f.write_all(bytes)
            .map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
        f.sync_all()
            .map_err(|e| format!("Failed to sync {}: {e}", tmp.display()))?;
    }
    replace_file_atomically(&tmp, path)
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Loads `%LOCALAPPDATA%\Luixiang\certs\lan-bridge.pem` + DPAPI-encrypted `lan-bridge.key.dpapi`
/// if valid and matching all requested IP/DNS SANs, or generates fresh ECDSA P-256 material.
pub fn ensure_lan_tls_material(
    certs_dir: &Path,
    san_ips: &[Ipv4Addr],
    dns_names: &[String],
) -> Result<LanTlsMaterial, String> {
    let (norm_ips, norm_dns) = normalize_san_inputs(san_ips, dns_names);
    let pem_path = certs_dir.join(LAN_CERT_PEM_FILE);
    let key_path = certs_dir.join(LAN_KEY_DPAPI_FILE);
    let now_secs = current_unix_secs();

    if pem_path.exists() && key_path.exists() {
        if let (Ok(pem_text), Ok(dpapi_bytes)) =
            (fs::read_to_string(&pem_path), fs::read(&key_path))
        {
            if let (Ok(cert_der), Ok(pkcs8_der)) = (
                decode_pem_certificate(&pem_text),
                unprotect_bytes_dpapi(&dpapi_bytes),
            ) {
                if let Ok(meta) = parse_cert_meta(&cert_der) {
                    let time_ok = now_secs >= meta.not_before
                        && now_secs.saturating_add(CERT_MIN_REMAINING_SECS) < meta.not_after;
                    let ips_ok = norm_ips.iter().all(|ip| meta.san_ips.contains(ip));
                    let dns_ok = norm_dns.iter().all(|d| meta.san_dns.contains(d));
                    if time_ok && ips_ok && dns_ok {
                        if let Ok(server_config) = build_tls13_server_config(&cert_der, pkcs8_der) {
                            let fingerprint_sha256 = format_sha256_fingerprint(&cert_der);
                            return Ok(LanTlsMaterial {
                                cert_pem_path: pem_path,
                                key_dpapi_path: key_path,
                                cert_der,
                                fingerprint_sha256,
                                san_ips: norm_ips,
                                dns_names: norm_dns,
                                server_config,
                            });
                        }
                    }
                }
            }
        }
    }

    let rng = SystemRandom::new();
    let pkcs8_doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng)
        .map_err(|_| "Failed to generate ECDSA P-256 private key".to_string())?;
    let pkcs8_zeroized = Zeroizing::new(pkcs8_doc.as_ref().to_vec());
    let key_pair = EcdsaKeyPair::from_pkcs8(
        &ECDSA_P256_SHA256_ASN1_SIGNING,
        pkcs8_zeroized.as_slice(),
        &rng,
    )
    .map_err(|e| format!("Failed to parse generated P-256 PKCS#8 key: {e}"))?;

    let cert_der =
        build_self_signed_p256_cert_der(&key_pair, &rng, &norm_ips, &norm_dns, now_secs)?;
    let pem_text = encode_pem_certificate(&cert_der);
    let dpapi_cipher = protect_bytes_dpapi(pkcs8_zeroized.as_slice())?;

    let server_config = build_tls13_server_config(&cert_der, pkcs8_zeroized)?;
    write_atomic_bytes(&pem_path, pem_text.as_bytes())?;
    write_atomic_bytes(&key_path, &dpapi_cipher)?;

    let fingerprint_sha256 = format_sha256_fingerprint(&cert_der);
    Ok(LanTlsMaterial {
        cert_pem_path: pem_path,
        key_dpapi_path: key_path,
        cert_der,
        fingerprint_sha256,
        san_ips: norm_ips,
        dns_names: norm_dns,
        server_config,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::unix_timestamp_ms;

    #[test]
    fn dpapi_binary_roundtrip_encrypts_and_restores_key_bytes() {
        let secret = b"ecdsa-p256-test-pkcs8-material-0123456789";
        let protected = protect_bytes_dpapi(secret).expect("dpapi protect");
        assert_ne!(protected.as_slice(), secret);
        assert!(
            !protected
                .windows(secret.len())
                .any(|w| w == secret.as_slice()),
            "DPAPI blob must never leak plaintext key bytes"
        );
        let restored = unprotect_bytes_dpapi(&protected).expect("dpapi unprotect");
        assert_eq!(restored.as_slice(), secret);
    }

    #[test]
    fn ensure_lan_tls_material_generates_p256_cert_dpapi_key_and_reloads_identically() {
        let dir = std::env::temp_dir().join(format!("luixiang-tls-test-{}", unix_timestamp_ms()));
        let certs_dir = dir.join("certs");
        let san_ips = vec![Ipv4Addr::new(192, 168, 1, 42), Ipv4Addr::LOCALHOST];
        let dns = vec!["luixiang-pc.local".to_string()];

        let mat1 = ensure_lan_tls_material(&certs_dir, &san_ips, &dns).expect("generate tls");
        assert!(mat1.cert_pem_path.exists());
        assert!(mat1.key_dpapi_path.exists());

        // Fingerprint format: 32 uppercase hex pairs separated by ':'
        let parts: Vec<&str> = mat1.fingerprint_sha256.split(':').collect();
        assert_eq!(parts.len(), 32);
        assert!(parts.iter().all(|p| p.len() == 2
            && p.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase())));

        // Disk key file MUST be DPAPI ciphertext, never plaintext PEM or ASN.1 PKCS#8
        let key_disk = fs::read(&mat1.key_dpapi_path).expect("read key file");
        let key_lossy = String::from_utf8_lossy(&key_disk);
        assert!(!key_lossy.contains("PRIVATE KEY"));
        assert!(!key_lossy.contains("BEGIN"));

        // PEM file decodes to exact cert_der and carries requested SANs
        let pem_disk = fs::read_to_string(&mat1.cert_pem_path).expect("read pem");
        assert!(pem_disk.starts_with("-----BEGIN CERTIFICATE-----"));
        assert_eq!(
            decode_pem_certificate(&pem_disk).expect("decode pem"),
            mat1.cert_der
        );
        let meta = parse_cert_meta(&mat1.cert_der).expect("parse cert meta");
        assert!(meta.san_ips.contains(&Ipv4Addr::new(192, 168, 1, 42)));
        assert!(meta.san_ips.contains(&Ipv4Addr::LOCALHOST));
        assert!(meta.san_dns.contains(&"luixiang-pc.local".to_string()));
        assert!(meta.san_dns.contains(&"localhost".to_string()));

        // Reloading with matching SANs reuses the identical certificate & SHA-256 pin
        let mat2 = ensure_lan_tls_material(&certs_dir, &san_ips, &dns).expect("reload tls");
        assert_eq!(mat1.cert_der, mat2.cert_der);
        assert_eq!(mat1.fingerprint_sha256, mat2.fingerprint_sha256);

        // Changing requested LAN IP triggers clean rotation with new SAN
        let mat3 = ensure_lan_tls_material(
            &certs_dir,
            &[Ipv4Addr::new(10, 0, 0, 15), Ipv4Addr::LOCALHOST],
            &dns,
        )
        .expect("rotate on new SAN");
        assert_ne!(mat1.cert_der, mat3.cert_der);
        let meta3 = parse_cert_meta(&mat3.cert_der).expect("parse rotated meta");
        assert!(meta3.san_ips.contains(&Ipv4Addr::new(10, 0, 0, 15)));

        let _ = fs::remove_dir_all(&dir);
    }
}
