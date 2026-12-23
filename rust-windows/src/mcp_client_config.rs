//! Atomic `.bak`-backed External MCP Client Config Injector
//!
//! Supports:
//! - `claude_desktop`: `%APPDATA%\Claude\claude_desktop_config.json`
//! - `claude_code`: `%USERPROFILE%\.claude.json` (+ `claude mcp add` CLI preview)
//! - `cursor`: `%USERPROFILE%\.cursor\mcp.json`
//! - `codex`: `%USERPROFILE%\.codex\config.toml` (`toml` crate, preserves existing keys)
//! - `antigravity`: `%USERPROFILE%\.gemini\antigravity\mcp_config.json`

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use crate::mcp_server::{MCP_STARTUP_TIMEOUT_SECS, MCP_TOOL_TIMEOUT_SECS};
use crate::storage::{replace_file_atomically, unix_timestamp_ms};

static BAK_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConnectClientData {
    pub client_id: String,
    pub connected: bool,
    pub config_path: String,
    pub backup_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_command_preview: Option<String>,
}

pub const DEFAULT_MCP_HELPER_FALLBACK_PATH: &str =
    r"C:\Program Files\Luixiang Notch\luixiang-mcp.exe";

pub fn resolve_mcp_helper_path() -> String {
    let current_exe = std::env::current_exe().ok();
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    resolve_mcp_helper_path_with(
        current_exe.as_deref(),
        local_app_data.as_deref(),
        program_files.as_deref(),
    )
}

pub(crate) fn resolve_mcp_helper_path_with(
    current_exe: Option<&Path>,
    local_app_data: Option<&Path>,
    program_files: Option<&Path>,
) -> String {
    if let Some(dir) = current_exe.and_then(|exe| exe.parent()) {
        let sibling = dir.join("luixiang-mcp.exe");
        if sibling.exists() {
            return sibling.to_string_lossy().to_string();
        }
    }

    if let Some(local) = local_app_data {
        let per_user = local
            .join("Programs")
            .join("Luixiang Notch")
            .join("luixiang-mcp.exe");
        if per_user.exists() {
            return per_user.to_string_lossy().to_string();
        }
    }

    if let Some(pf) = program_files {
        let per_machine = pf.join("Luixiang Notch").join("luixiang-mcp.exe");
        if per_machine.exists() {
            return per_machine.to_string_lossy().to_string();
        }
    }

    DEFAULT_MCP_HELPER_FALLBACK_PATH.to_string()
}

pub fn resolve_default_client_config_path(client_id: &str) -> Result<PathBuf, String> {
    let userprofile = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .ok_or_else(|| "USERPROFILE environment variable is not available".to_string())?;
    let appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| userprofile.join("AppData").join("Roaming"));

    match client_id {
        "claude_desktop" => Ok(appdata.join("Claude").join("claude_desktop_config.json")),
        "claude_code" => Ok(userprofile.join(".claude.json")),
        "cursor" => Ok(userprofile.join(".cursor").join("mcp.json")),
        "codex" => Ok(userprofile.join(".codex").join("config.toml")),
        "antigravity" => Ok(userprofile
            .join(".gemini")
            .join("antigravity")
            .join("mcp_config.json")),
        other => Err(format!("Cliente MCP desconocido: {other}")),
    }
}

pub fn connect_client_default(
    client_id: &str,
    connect: bool,
) -> Result<McpConnectClientData, String> {
    let config_path = resolve_default_client_config_path(client_id)?;
    let helper_path = resolve_mcp_helper_path();
    connect_client_at_path(client_id, &config_path, &helper_path, connect)
}

pub fn connect_client_at_path(
    client_id: &str,
    config_path: &Path,
    helper_path: &str,
    connect: bool,
) -> Result<McpConnectClientData, String> {
    validate_client_id(client_id)?;

    let cli_command_preview = if client_id == "claude_code" {
        Some(format!(
            "claude mcp add --scope user luixiang -- \"{helper_path}\" --stdio"
        ))
    } else {
        None
    };

    if !config_path.exists() && !connect {
        return Ok(McpConnectClientData {
            client_id: client_id.to_string(),
            connected: false,
            config_path: config_path.to_string_lossy().to_string(),
            backup_path: None,
            cli_command_preview,
        });
    }

    let backup_path = if config_path.exists() {
        Some(create_backup_file(config_path)?)
    } else {
        None
    };

    let existing_raw = if config_path.exists() {
        fs::read_to_string(config_path)
            .map_err(|e| format!("Failed to read {}: {e}", config_path.display()))?
    } else {
        String::new()
    };

    let updated_content = if client_id == "codex" {
        update_codex_toml(&existing_raw, helper_path, connect)?
    } else {
        update_json_mcp_servers(client_id, &existing_raw, helper_path, connect)?
    };

    write_file_atomically(config_path, updated_content.as_bytes())?;

    Ok(McpConnectClientData {
        client_id: client_id.to_string(),
        connected: connect,
        config_path: config_path.to_string_lossy().to_string(),
        backup_path: backup_path.map(|p| p.to_string_lossy().to_string()),
        cli_command_preview,
    })
}

fn validate_client_id(client_id: &str) -> Result<(), String> {
    match client_id {
        "claude_desktop" | "claude_code" | "cursor" | "codex" | "antigravity" => Ok(()),
        other => Err(format!("Cliente MCP no soportado: {other}")),
    }
}

fn create_backup_file(config_path: &Path) -> Result<PathBuf, String> {
    let base_bak = PathBuf::from(format!("{}.bak", config_path.display()));
    let backup_path = if !base_bak.exists() {
        base_bak
    } else {
        let ts = unix_timestamp_ms();
        let candidate = PathBuf::from(format!("{}.{}.bak", config_path.display(), ts));
        if !candidate.exists() {
            candidate
        } else {
            let seq = BAK_SEQ.fetch_add(1, Ordering::Relaxed);
            PathBuf::from(format!("{}.{}-{}.bak", config_path.display(), ts, seq))
        }
    };

    fs::copy(config_path, &backup_path).map_err(|e| {
        format!(
            "Failed to create backup {} from {}: {e}",
            backup_path.display(),
            config_path.display()
        )
    })?;
    Ok(backup_path)
}

fn write_file_atomically(target: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory {}: {e}", parent.display()))?;
    }
    let tmp_path = PathBuf::from(format!("{}.tmp", target.display()));
    {
        let mut f = fs::File::create(&tmp_path)
            .map_err(|e| format!("Failed to create temp file {}: {e}", tmp_path.display()))?;
        f.write_all(bytes)
            .map_err(|e| format!("Failed to write temp file {}: {e}", tmp_path.display()))?;
        f.sync_all()
            .map_err(|e| format!("Failed to flush temp file {}: {e}", tmp_path.display()))?;
    }
    replace_file_atomically(&tmp_path, target)
}

fn update_json_mcp_servers(
    client_id: &str,
    existing_raw: &str,
    helper_path: &str,
    connect: bool,
) -> Result<String, String> {
    let mut root: serde_json::Value = if existing_raw.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_json::from_str(existing_raw)
            .map_err(|e| format!("Invalid JSON in {client_id} config: {e}"))?
    };

    let root_obj = root
        .as_object_mut()
        .ok_or_else(|| format!("Root of {client_id} config must be a JSON object"))?;

    if connect {
        let servers_val = root_obj
            .entry("mcpServers".to_string())
            .or_insert_with(|| serde_json::json!({}));
        let servers = servers_val
            .as_object_mut()
            .ok_or_else(|| format!("`mcpServers` in {client_id} config must be a JSON object"))?;

        let entry = match client_id {
            "cursor" => serde_json::json!({
                "command": helper_path,
                "args": ["--stdio"],
                "timeout": MCP_TOOL_TIMEOUT_SECS * 1000,
            }),
            "antigravity" => serde_json::json!({
                "command": helper_path,
                "args": ["--stdio"],
                "startupTimeoutSec": MCP_STARTUP_TIMEOUT_SECS,
                "toolTimeoutSec": MCP_TOOL_TIMEOUT_SECS,
            }),
            _ => serde_json::json!({
                "command": helper_path,
                "args": ["--stdio"],
            }),
        };
        servers.insert("luixiang".to_string(), entry);
    } else if let Some(servers_val) = root_obj.get_mut("mcpServers") {
        let servers = servers_val
            .as_object_mut()
            .ok_or_else(|| format!("`mcpServers` in {client_id} config must be a JSON object"))?;
        servers.remove("luixiang");
    }

    let mut out = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("Failed to serialize JSON for {client_id}: {e}"))?;
    out.push('\n');
    Ok(out)
}

fn update_codex_toml(
    existing_raw: &str,
    helper_path: &str,
    connect: bool,
) -> Result<String, String> {
    let mut root: toml::Table = if existing_raw.trim().is_empty() {
        toml::Table::new()
    } else {
        toml::from_str(existing_raw)
            .map_err(|e| format!("Invalid TOML in Codex config.toml: {e}"))?
    };

    if connect {
        let servers_val = root
            .entry("mcp_servers".to_string())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));
        let servers = servers_val
            .as_table_mut()
            .ok_or_else(|| "`mcp_servers` in Codex config.toml must be a TOML table".to_string())?;

        let mut luixiang_tbl = toml::Table::new();
        luixiang_tbl.insert(
            "command".to_string(),
            toml::Value::String(helper_path.to_string()),
        );
        luixiang_tbl.insert(
            "args".to_string(),
            toml::Value::Array(vec![toml::Value::String("--stdio".to_string())]),
        );
        luixiang_tbl.insert(
            "startup_timeout_sec".to_string(),
            toml::Value::Integer(MCP_STARTUP_TIMEOUT_SECS as i64),
        );
        luixiang_tbl.insert(
            "tool_timeout_sec".to_string(),
            toml::Value::Integer(MCP_TOOL_TIMEOUT_SECS as i64),
        );
        servers.insert("luixiang".to_string(), toml::Value::Table(luixiang_tbl));
    } else if let Some(servers_val) = root.get_mut("mcp_servers") {
        let servers = servers_val
            .as_table_mut()
            .ok_or_else(|| "`mcp_servers` in Codex config.toml must be a TOML table".to_string())?;
        servers.remove("luixiang");
    }

    toml::to_string_pretty(&root)
        .map_err(|e| format!("Failed to serialize Codex config.toml: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "luixiang-mcp-cfg-{}-{}",
            tag,
            unix_timestamp_ms()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn mcp10_codex_toml_injection_backup_preservation_and_removal() {
        let dir = temp_dir("codex");
        let cfg_path = dir.join("config.toml");
        let original = r#"model = "gpt-5"
approval_policy = "on-request"

[mcp_servers.context7]
command = "npx"
args = ["-y", "@upstash/context7-mcp"]
"#;
        fs::write(&cfg_path, original).expect("write original toml");

        let helper = r"C:\Program Files\Luixiang\luixiang-mcp.exe";
        let res = connect_client_at_path("codex", &cfg_path, helper, true).expect("connect codex");
        assert!(res.connected);
        let bak_path = PathBuf::from(res.backup_path.expect("backup path"));
        assert!(bak_path.exists());
        assert_eq!(fs::read_to_string(&bak_path).expect("read bak"), original);

        let after_connect = fs::read_to_string(&cfg_path).expect("read connected");
        let parsed: toml::Table = toml::from_str(&after_connect).expect("parse connected toml");
        assert_eq!(parsed.get("model").and_then(|v| v.as_str()), Some("gpt-5"));
        let servers = parsed
            .get("mcp_servers")
            .and_then(|v| v.as_table())
            .expect("mcp_servers");
        assert!(servers.contains_key("context7"));
        let lx = servers
            .get("luixiang")
            .and_then(|v| v.as_table())
            .expect("luixiang table");
        assert_eq!(lx.get("command").and_then(|v| v.as_str()), Some(helper));
        assert_eq!(
            lx.get("startup_timeout_sec").and_then(|v| v.as_integer()),
            Some(30)
        );
        assert_eq!(
            lx.get("tool_timeout_sec").and_then(|v| v.as_integer()),
            Some(180)
        );

        // Disconnect removes only luixiang and keeps timestamped second backup since .bak exists
        let res2 =
            connect_client_at_path("codex", &cfg_path, helper, false).expect("disconnect codex");
        assert!(!res2.connected);
        let bak2 = PathBuf::from(res2.backup_path.expect("second backup"));
        assert!(bak2.exists());
        assert_ne!(bak2, bak_path);

        let after_disconnect = fs::read_to_string(&cfg_path).expect("read disconnected");
        let parsed2: toml::Table = toml::from_str(&after_disconnect).expect("parse disconnected");
        let servers2 = parsed2
            .get("mcp_servers")
            .and_then(|v| v.as_table())
            .expect("mcp_servers");
        assert!(servers2.contains_key("context7"));
        assert!(!servers2.contains_key("luixiang"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp10_json_clients_preserve_existing_servers_and_create_bak() {
        let dir = temp_dir("json");
        let helper = r"C:\Luixiang\luixiang-mcp.exe";

        for (client_id, filename, timeout_key) in [
            ("cursor", "cursor_mcp.json", Some("timeout")),
            ("claude_desktop", "claude_desktop_config.json", None),
            ("claude_code", "claude.json", None),
            ("antigravity", "mcp_config.json", Some("toolTimeoutSec")),
        ] {
            let path = dir.join(filename);
            let original = r#"{
  "customFlag": true,
  "mcpServers": {
    "existing": {
      "command": "existing-mcp",
      "args": []
    }
  }
}"#;
            fs::write(&path, original).expect("write original json");

            let res =
                connect_client_at_path(client_id, &path, helper, true).expect("connect json");
            assert!(res.connected);
            let bak = PathBuf::from(res.backup_path.expect("bak"));
            assert_eq!(fs::read_to_string(&bak).expect("bak content"), original);

            let connected: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
            assert_eq!(connected["customFlag"], true);
            assert_eq!(connected["mcpServers"]["existing"]["command"], "existing-mcp");
            assert_eq!(connected["mcpServers"]["luixiang"]["command"], helper);
            if let Some(k) = timeout_key {
                assert!(connected["mcpServers"]["luixiang"][k].is_number());
            }

            let res2 =
                connect_client_at_path(client_id, &path, helper, false).expect("disconnect json");
            assert!(!res2.connected);
            let disconnected: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
            assert_eq!(
                disconnected["mcpServers"]["existing"]["command"],
                "existing-mcp"
            );
            assert!(disconnected["mcpServers"].get("luixiang").is_none());
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_mcp_helper_path_prefers_sibling_and_uses_luixiang_notch_fallbacks_without_helpers() {
        let dir = temp_dir("resolve-helper");

        // 1. Sibling luixiang-mcp.exe next to current_exe is preferred
        let app_dir = dir.join("app");
        fs::create_dir_all(&app_dir).expect("create app dir");
        let exe_path = app_dir.join("luixiang.exe");
        let sibling_helper = app_dir.join("luixiang-mcp.exe");
        fs::write(&sibling_helper, b"").expect("write sibling helper");
        assert_eq!(
            resolve_mcp_helper_path_with(Some(&exe_path), None, None),
            sibling_helper.to_string_lossy()
        );

        // 2. Nonexistent helpers\ segment is ignored when sibling is absent
        fs::remove_file(&sibling_helper).expect("remove sibling");
        let legacy_helpers_dir = app_dir.join("helpers");
        fs::create_dir_all(&legacy_helpers_dir).expect("create helpers dir");
        fs::write(legacy_helpers_dir.join("luixiang-mcp.exe"), b"").expect("write legacy helper");
        let fallback = resolve_mcp_helper_path_with(Some(&exe_path), None, None);
        assert_eq!(fallback, DEFAULT_MCP_HELPER_FALLBACK_PATH);
        assert!(fallback.contains("Luixiang Notch"));
        assert!(!fallback.contains("helpers"));

        // 3. Per-user %LOCALAPPDATA%\Programs\Luixiang Notch\luixiang-mcp.exe is resolved
        let local_app_data = dir.join("LocalAppData");
        let per_user_helper = local_app_data
            .join("Programs")
            .join("Luixiang Notch")
            .join("luixiang-mcp.exe");
        fs::create_dir_all(per_user_helper.parent().unwrap()).expect("create per-user dir");
        fs::write(&per_user_helper, b"").expect("write per-user helper");
        assert_eq!(
            resolve_mcp_helper_path_with(None, Some(&local_app_data), None),
            per_user_helper.to_string_lossy()
        );

        // 4. Per-machine %ProgramFiles%\Luixiang Notch\luixiang-mcp.exe is resolved
        let program_files = dir.join("ProgramFiles");
        let per_machine_helper = program_files
            .join("Luixiang Notch")
            .join("luixiang-mcp.exe");
        fs::create_dir_all(per_machine_helper.parent().unwrap()).expect("create per-machine dir");
        fs::write(&per_machine_helper, b"").expect("write per-machine helper");
        assert_eq!(
            resolve_mcp_helper_path_with(None, None, Some(&program_files)),
            per_machine_helper.to_string_lossy()
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
