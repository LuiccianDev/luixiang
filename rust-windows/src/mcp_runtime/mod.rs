//! Opt-in 100% Local MCP Runtime (Windows Named Pipe + User-SID DACL + WinVerifyTrust + JSON-RPC 2.0)
//!
//! Guarantees:
//! - Zero TCP ports: communicates solely over `\\.\pipe\luixiang-mcp-<USER_SID>`.
//! - Opens zero Named Pipe instances while `config.enabled == false`.
//! - Restricts pipe DACL to the current Windows user SID (`D:P(A;;GA;;;<USER_SID>)`) and
//!   rejects remote clients (`PIPE_REJECT_REMOTE_CLIENTS`).
//! - Inspects peer PID + parent process chain + `WinVerifyTrust` Authenticode + script runner status.
//! - Exposes only enabled tools in `tools/list` and pushes `notifications/tools/list_changed` live.
//! - Routes sensitive and destructive tools through the 120s `ApprovalCoordinator` gate.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{broadcast, mpsc, oneshot, watch, RwLock, Semaphore};

use crate::command_bus::{
    emit_prompt_opened, emit_prompt_resolved, emit_prompt_tick, ApprovalCoordinator, ApprovalState,
    AuditOutcome, CommandChannel, PendingApproval, RuntimeEventSink,
};
#[cfg(windows)]
use crate::hardware_audio::resolve_process_image_path;
use crate::hardware_audio::{
    apply_stay_awake, list_wasapi_sessions, query_gsmtc_now_playing,
    sample_windows_telemetry, send_gsmtc_command,
    set_wasapi_session_audio, CpuTimesSample, GsmtcNowPlayingDto,
};
use crate::mcp_server::{
    build_user_named_pipe_path, find_tool_definition, is_script_runner_executable,
    visible_tool_definitions, McpToolDefinition,
};
use crate::storage::{
    unix_timestamp_ms, AppPersistedSettings, LocalDatabase, PersistedAndroidBridgeConfig,
    PersistedMcpServerConfig, StoragePaths, StoredNote, StoredShelfItem, StoredTodo,
};
use crate::vault::{self, VAULT_TARGET_DESKDECK, VAULT_TARGET_GEMINI};

const MCP_SERVER_NAME: &str = "luixiang-mcp";
const MCP_SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_JSONRPC_LINE_BYTES: usize = 1_048_576;
const MAX_INFLIGHT_RPC_PER_SESSION: usize = 16;

static REQUEST_SEQ: AtomicU64 = AtomicU64::new(1);
static SESSION_SEQ: AtomicU64 = AtomicU64::new(1);

mod gate;
mod jsonrpc;
mod manager;
mod pipe_transport;
mod policies;
mod security;
mod tools_exec;

#[cfg(all(test, windows))]
mod tests;

pub use manager::{McpRuntimeDeps, McpServerManager};
pub use pipe_transport::{read_bounded_line, BoundedLineRead};
pub use policies::{default_plugins, McpPluginEntry};
pub(crate) use policies::{is_allowed_http_url, is_blocked_windows_unc_or_device_path};
pub use security::{
    build_pending_approval_from_peer, build_user_sid_sddl, current_user_sid,
    default_user_pipe_path, expected_luixiang_server_paths, inspect_pipe_peer,
    normalize_windows_path_for_compare, PeerProcessInfo,
};
#[cfg(windows)]
pub use security::{
    anonymous_pipe_client_qos_flags, verify_pipe_server_identity,
    verify_pipe_server_identity_for_helper,
};

#[cfg(windows)]
use gate::{handle_hook_approve, handle_tools_call};
#[cfg(windows)]
use jsonrpc::{handle_async_rpc, handle_fast_rpc};
use jsonrpc::{jsonrpc_error, jsonrpc_ok, JsonRpcRequest};
#[cfg(windows)]
use pipe_transport::{create_secure_pipe_instance, run_pipe_accept_loop, SessionClientInfo};
use policies::{resolve_always_allow_policy, validate_shelf_ref};
use tools_exec::{build_sanitized_command_preview, execute_mcp_tool};
