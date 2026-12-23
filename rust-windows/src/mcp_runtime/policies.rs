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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_always_allow_policy_enforces_script_runner_empty_exe_and_base_flag() {
        let native = PeerProcessInfo {
            client_pid: 10,
            client_executable: r" C:\Apps\Claude\Claude.EXE ".to_string(),
            is_script_runner: false,
            signer_verified: true,
        };
        assert_eq!(
            resolve_always_allow_policy(&native, true),
            (r"c:\apps\claude\claude.exe".to_string(), true)
        );
        assert_eq!(
            resolve_always_allow_policy(&native, false),
            (r"c:\apps\claude\claude.exe".to_string(), false)
        );

        let runner = PeerProcessInfo {
            client_pid: 11,
            client_executable: r"C:\Node\node.exe".to_string(),
            is_script_runner: true,
            signer_verified: true,
        };
        assert_eq!(
            resolve_always_allow_policy(&runner, true),
            (r"c:\node\node.exe".to_string(), false)
        );

        let empty = PeerProcessInfo {
            client_pid: 99,
            client_executable: "   ".to_string(),
            is_script_runner: false,
            signer_verified: false,
        };
        assert_eq!(
            resolve_always_allow_policy(&empty, true),
            ("unverified-pid:99".to_string(), false)
        );
    }

    #[test]
    fn is_blocked_windows_unc_or_device_path_blocks_all_prefixes_empty_and_nul() {
        for blocked in [
            "",
            "   ",
            "C:\\Users\\bad\0path.txt",
            r"\\server\share\a.txt",
            "//server/share/a.txt",
            r"\/server\share",
            r"/\server/share",
            r"\\.\COM1",
            r"\\?\C:\Windows\win.ini",
        ] {
            assert!(
                is_blocked_windows_unc_or_device_path(blocked),
                "Expected blocked path: {blocked:?}"
            );
        }

        for allowed in [
            r"C:\Users\dev\notes.md",
            "D:/projects/luixiang/README.md",
            "relative/path.txt",
        ] {
            assert!(
                !is_blocked_windows_unc_or_device_path(allowed),
                "Expected allowed path: {allowed:?}"
            );
        }
    }

    #[test]
    fn is_allowed_http_url_accepts_clean_http_https_and_rejects_unsafe_urls() {
        for ok in [
            "https://example.com",
            "HTTP://localhost:3000/api?x=1#top",
            "  https://docs.rs/tokio  ",
        ] {
            assert!(is_allowed_http_url(ok), "Expected allowed URL: {ok:?}");
        }

        for bad in [
            "",
            "   ",
            "http://",
            "https:///no-host",
            "https://example.com/has space",
            "https://example.com/tab\there",
            "ftp://example.com/file",
            "javascript:alert(1)",
            "file:///C:/Windows/win.ini",
        ] {
            assert!(!is_allowed_http_url(bad), "Expected rejected URL: {bad:?}");
        }
    }

    #[test]
    fn validate_shelf_ref_and_default_plugins_follow_security_defaults() {
        assert!(validate_shelf_ref("file", r"C:\Temp\doc.pdf").is_ok());
        assert!(validate_shelf_ref("file", r"\\host\share\doc.pdf").is_err());
        assert!(validate_shelf_ref("link", "https://example.com/guide").is_ok());
        assert!(validate_shelf_ref("link", "smb://host/share").is_err());
        assert!(validate_shelf_ref("text", "plain snippet").is_ok());
        assert!(validate_shelf_ref("text", "   ").is_err());
        assert!(validate_shelf_ref("text", "has\0nul").is_err());

        let plugins = default_plugins();
        assert_eq!(plugins.len(), 6);
        let hello = plugins.iter().find(|p| p.id == "face_id_hello").unwrap();
        assert!(!hello.enabled, "Experimental Face ID plugin must default OFF");
    }
}
