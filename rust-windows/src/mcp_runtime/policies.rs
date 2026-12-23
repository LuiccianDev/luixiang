use super::*;

pub(super) fn resolve_always_allow_policy(
    peer: &PeerProcessInfo,
    base_allow_always: bool,
) -> (String, bool) {
    let verified_exe = peer.client_executable.trim();
    let can_cache = base_allow_always
        && peer.signer_verified
        && !peer.is_script_runner
        && !verified_exe.is_empty();
    let client_key = if verified_exe.is_empty() {
        format!("unverified-pid:{}", peer.client_pid)
    } else {
        verified_exe.to_ascii_lowercase()
    };
    (client_key, can_cache)
}

pub(crate) fn is_blocked_windows_unc_or_device_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return true;
    }
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2
        && matches!(bytes[0], b'\\' | b'/')
        && matches!(bytes[1], b'\\' | b'/')
    {
        return true;
    }
    false
}

pub(crate) fn is_allowed_http_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    let rest = if let Some(r) = lower.strip_prefix("https://") {
        r
    } else if let Some(r) = lower.strip_prefix("http://") {
        r
    } else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
}

pub(super) fn validate_shelf_ref(kind: &str, ref_value: &str) -> Result<(), String> {
    let trimmed = ref_value.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err("`ref_value` is invalid".to_string());
    }
    match kind {
        "file" => {
            if is_blocked_windows_unc_or_device_path(trimmed) {
                return Err(
                    "UNC network paths (\\\\, //, \\/, /\\) and Windows device paths are forbidden for shelf files"
                        .to_string(),
                );
            }
            Ok(())
        }
        "link" => {
            if !is_allowed_http_url(trimmed) {
                return Err(
                    "`kind == \"link\"` only allows valid http:// or https:// URLs without whitespace or control characters"
                        .to_string(),
                );
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpPluginEntry {
    pub id: String,
    pub name: String,
    pub category: String,
    pub version: String,
    pub enabled: bool,
}

pub fn default_plugins() -> Vec<McpPluginEntry> {
    vec![
        McpPluginEntry {
            id: "converter".to_string(),
            name: "Radial Ring File Converter".to_string(),
            category: "Archivos".to_string(),
            version: "v2.5.0".to_string(),
            enabled: true,
        },
        McpPluginEntry {
            id: "camera".to_string(),
            name: "Face Frame & Mirror Camera".to_string(),
            category: "Cámara & IA".to_string(),
            version: "v1.9.2".to_string(),
            enabled: true,
        },
        McpPluginEntry {
            id: "dictation".to_string(),
            name: "Voice Dictation & AI Cleanup".to_string(),
            category: "Voz & Audio".to_string(),
            version: "v3.1.0".to_string(),
            enabled: true,
        },
        McpPluginEntry {
            id: "audio_wasapi".to_string(),
            name: "WASAPI Per-App Audio Mixer".to_string(),
            category: "Voz & Audio".to_string(),
            version: "v2.0.4".to_string(),
            enabled: true,
        },
        McpPluginEntry {
            id: "clipboard".to_string(),
            name: "Visual Clipboard History".to_string(),
            category: "Productividad".to_string(),
            version: "v1.7.0".to_string(),
            enabled: true,
        },
        McpPluginEntry {
            id: "face_id_hello".to_string(),
            name: "Face ID (Windows Hello)".to_string(),
            category: "Seguridad & Biometría".to_string(),
            version: "v0.4.0-exp".to_string(),
            enabled: false,
        },
    ]
}
