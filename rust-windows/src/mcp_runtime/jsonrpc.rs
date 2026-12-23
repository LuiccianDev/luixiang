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
                req.id
                    .map(|id| jsonrpc_error(Some(id), -32601, &format!("Method not found: {other}")))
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
        "tools/call" => Some(handle_tools_call(deps, client_info, id, req.params, shutdown_rx).await),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonrpc_ok_and_error_envelopes_format_valid_jsonrpc_2_0() {
        let ok_str = jsonrpc_ok(json!(42), json!({ "status": "ready" }));
        let ok_val: serde_json::Value = serde_json::from_str(&ok_str).expect("valid ok json");
        assert_eq!(ok_val["jsonrpc"], "2.0");
        assert_eq!(ok_val["id"], 42);
        assert_eq!(ok_val["result"]["status"], "ready");
        assert!(ok_val.get("error").is_none());

        let err_with_id: serde_json::Value =
            serde_json::from_str(&jsonrpc_error(Some(json!("req-1")), -32601, "Method not found"))
                .expect("valid err json");
        assert_eq!(err_with_id["jsonrpc"], "2.0");
        assert_eq!(err_with_id["id"], "req-1");
        assert_eq!(err_with_id["error"]["code"], -32601);
        assert_eq!(err_with_id["error"]["message"], "Method not found");

        let err_null_id: serde_json::Value =
            serde_json::from_str(&jsonrpc_error(None, -32700, "Parse error"))
                .expect("valid null-id err json");
        assert!(err_null_id["id"].is_null());
        assert_eq!(err_null_id["error"]["code"], -32700);
    }

    #[test]
    fn jsonrpc_request_deserializes_with_default_params_and_optional_id() {
        let req: JsonRpcRequest =
            serde_json::from_str(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
                .expect("deserialize notification");
        assert!(req.id.is_none());
        assert_eq!(req.method, "notifications/initialized");
        assert!(req.params.is_null());
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn handle_fast_rpc_negotiates_initialize_ping_tools_list_and_unknown_methods() {
        let (dir, deps, _events, _approval, _db, _tx) =
            super::super::tests::make_isolated_mcp_deps("jsonrpc-fast", true);
        let client_info = Arc::new(RwLock::new(SessionClientInfo {
            client_name: "Initial".to_string(),
            client_id: "Initial".to_string(),
            peer: PeerProcessInfo::default(),
        }));

        // initialize updates client_info and negotiates supported protocol version
        let init_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: Some(json!(1)),
            method: "initialize".to_string(),
            params: json!({
                "protocolVersion": "2025-03-26",
                "clientInfo": { "name": "  Claude Code  " }
            }),
        };
        let init_out = handle_fast_rpc(&deps, &client_info, init_req)
            .await
            .expect("init response");
        let init_val: serde_json::Value = serde_json::from_str(&init_out).unwrap();
        assert_eq!(init_val["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init_val["result"]["serverInfo"]["name"], MCP_SERVER_NAME);
        assert_eq!(client_info.read().await.client_name, "Claude Code");

        // Unsupported protocol version falls back to 2024-11-05
        let fallback_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: Some(json!(2)),
            method: "initialize".to_string(),
            params: json!({ "protocolVersion": "1999-01-01" }),
        };
        let fallback_val: serde_json::Value = serde_json::from_str(
            &handle_fast_rpc(&deps, &client_info, fallback_req)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(fallback_val["result"]["protocolVersion"], "2024-11-05");

        // notifications return None
        let notif_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: None,
            method: "notifications/initialized".to_string(),
            params: json!({}),
        };
        assert!(handle_fast_rpc(&deps, &client_info, notif_req).await.is_none());

        // ping returns empty object
        let ping_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: Some(json!(3)),
            method: "ping".to_string(),
            params: json!({}),
        };
        let ping_val: serde_json::Value = serde_json::from_str(
            &handle_fast_rpc(&deps, &client_info, ping_req)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(ping_val["result"], json!({}));

        // tools/list returns empty when permissions are default, non-empty when enabled
        {
            let mut cfg = deps.config.write().unwrap();
            cfg.permissions.read_files_shelf = true;
        }
        let list_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: Some(json!(4)),
            method: "tools/list".to_string(),
            params: json!({}),
        };
        let list_val: serde_json::Value = serde_json::from_str(
            &handle_fast_rpc(&deps, &client_info, list_req)
                .await
                .unwrap(),
        )
        .unwrap();
        let tools = list_val["result"]["tools"].as_array().unwrap();
        assert!(tools.iter().any(|t| t["name"] == "shelf_list"));

        // Unknown request returns -32601, unknown notification returns None
        let unk_req = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: Some(json!(5)),
            method: "does/not_exist".to_string(),
            params: json!({}),
        };
        let unk_val: serde_json::Value = serde_json::from_str(
            &handle_fast_rpc(&deps, &client_info, unk_req).await.unwrap(),
        )
        .unwrap();
        assert_eq!(unk_val["error"]["code"], -32601);

        let unk_notif = JsonRpcRequest {
            jsonrpc: Some("2.0".to_string()),
            id: None,
            method: "does/not_exist".to_string(),
            params: json!({}),
        };
        assert!(handle_fast_rpc(&deps, &client_info, unk_notif).await.is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
