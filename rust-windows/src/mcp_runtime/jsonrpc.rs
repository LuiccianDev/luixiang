use super::*;

#[derive(Debug, Deserialize)]
pub(super) struct JsonRpcRequest {
    #[allow(dead_code)]
    pub(super) jsonrpc: Option<String>,
    pub(super) id: Option<serde_json::Value>,
    pub(super) method: String,
    #[serde(default)]
    pub(super) params: serde_json::Value,
}

pub(super) fn jsonrpc_ok(id: serde_json::Value, result: serde_json::Value) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    }))
    .unwrap_or_default()
}

pub(super) fn jsonrpc_error(id: Option<serde_json::Value>, code: i64, message: &str) -> String {
    serde_json::to_string(&json!({
        "jsonrpc": "2.0",
        "id": id.unwrap_or(serde_json::Value::Null),
        "error": {
            "code": code,
            "message": message,
        }
    }))
    .unwrap_or_default()
}

#[cfg(windows)]
pub(super) async fn handle_fast_rpc(
    deps: &McpRuntimeDeps,
    client_info: &Arc<RwLock<SessionClientInfo>>,
    req: JsonRpcRequest,
) -> Option<String> {
    let is_notification = req.id.is_none();
    match req.method.as_str() {
        "initialize" => {
            if let Some(name) = req
                .params
                .get("clientInfo")
                .and_then(|v| v.get("name"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let mut info = client_info.write().await;
                info.client_name = name.to_string();
                info.client_id = name.to_string();
            }

            let requested_proto = req
                .params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("2024-11-05");
            let protocol_version = match requested_proto {
                "2025-06-18" | "2025-03-26" | "2024-11-05" => requested_proto,
                _ => "2024-11-05",
            };

            req.id.map(|id| {
                jsonrpc_ok(
                    id,
                    json!({
                        "protocolVersion": protocol_version,
                        "capabilities": {
                            "tools": {
                                "listChanged": true
                            }
                        },
                        "serverInfo": {
                            "name": MCP_SERVER_NAME,
                            "version": MCP_SERVER_VERSION,
                        }
                    }),
                )
            })
        }
        "notifications/initialized" | "notifications/cancelled" => None,
        "ping" => req.id.map(|id| jsonrpc_ok(id, json!({}))),
        "tools/list" => {
            let cfg = deps.read_config();
            let tools: Vec<serde_json::Value> = if cfg.enabled {
                visible_tool_definitions(&cfg.permissions)
                    .into_iter()
                    .map(|def| def.to_mcp_wire_json())
                    .collect()
            } else {
                Vec::new()
            };
            req.id.map(|id| jsonrpc_ok(id, json!({ "tools": tools })))
        }
        other => {
            if is_notification {
                None
            } else {
                req.id.map(|id| {
                    jsonrpc_error(Some(id), -32601, &format!("Method not found: {other}"))
                })
            }
        }
    }
}

#[cfg(windows)]
pub(super) async fn handle_async_rpc(
    deps: &McpRuntimeDeps,
    client_info: &Arc<RwLock<SessionClientInfo>>,
    req: JsonRpcRequest,
    shutdown_rx: watch::Receiver<bool>,
) -> Option<String> {
    let id = req.id?;
    match req.method.as_str() {
        "tools/call" => {
            Some(handle_tools_call(deps, client_info, id, req.params, shutdown_rx).await)
        }
        "hook/approve" => {
            Some(handle_hook_approve(deps, client_info, id, req.params, shutdown_rx).await)
        }
        other => Some(jsonrpc_error(
            Some(id),
            -32601,
            &format!("Method not found: {other}"),
        )),
    }
}
