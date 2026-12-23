use super::*;

pub(super) fn build_sanitized_command_preview(def: &McpToolDefinition, args: &serde_json::Value) -> String {
    let keys: Vec<&str> = args
        .as_object()
        .map(|m| m.keys().map(String::as_str).collect())
        .unwrap_or_default();
    if keys.is_empty() {
        format!("{}()", def.name)
    } else {
        format!("{}({})", def.name, keys.join(", "))
    }
}

pub(super) fn execute_mcp_tool(
    deps: &McpRuntimeDeps,
    tool_name: &str,
    args: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    match tool_name {
        "clipboard_search" => {
            if deps.approval.is_workstation_locked() {
                return Err(
                    "WORKSTATION_LOCKED: clipboard access denied while session is locked"
                        .to_string(),
                );
            }
            let protect_clipboard = deps
                .settings
                .lock()
                .map(|s| s.face_id_hello_config.protect_clipboard)
                .unwrap_or(true);
            if protect_clipboard && !deps.hello_unlock_lease.is_unlocked() {
                return Err(
                    "CLIPBOARD_LOCKED: Windows Hello unlock lease required".to_string(),
                );
            }
            let query = args
                .get("query")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if query.is_empty() {
                return Err("`query` is required".to_string());
            }
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let entries = db.search_clipboard(query, limit)?;
            Ok(json!({ "entries": entries }))
        }
        "clipboard_recent" => {
            if deps.approval.is_workstation_locked() {
                return Err(
                    "WORKSTATION_LOCKED: clipboard access denied while session is locked"
                        .to_string(),
                );
            }
            let protect_clipboard = deps
                .settings
                .lock()
                .map(|s| s.face_id_hello_config.protect_clipboard)
                .unwrap_or(true);
            if protect_clipboard && !deps.hello_unlock_lease.is_unlocked() {
                return Err(
                    "CLIPBOARD_LOCKED: Windows Hello unlock lease required".to_string(),
                );
            }
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let entries = db.list_clipboard(limit)?;
            Ok(json!({ "entries": entries }))
        }
        "shelf_list" => {
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let mut items = db.list_shelf_items()?;
            items.truncate(limit.clamp(1, 200));
            Ok(json!({ "items": items }))
        }
        "shelf_inspect" => {
            let item_id = args
                .get("item_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`item_id` is required".to_string())?;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let items = db.list_shelf_items()?;
            let item = items
                .into_iter()
                .find(|i| i.item_id == item_id)
                .ok_or_else(|| format!("Shelf item `{item_id}` not found"))?;
            let file_meta = if item.kind == "file" {
                if is_blocked_windows_unc_or_device_path(&item.ref_value) {
                    return Err(
                        "Blocked UNC or Windows device path during shelf_inspect".to_string(),
                    );
                }
                std::fs::metadata(&item.ref_value).ok().map(|m| {
                    json!({
                        "exists": true,
                        "isFile": m.is_file(),
                        "sizeBytes": m.len(),
                        "readonly": m.permissions().readonly(),
                    })
                })
            } else {
                None
            };
            Ok(json!({ "item": item, "fileMetadata": file_meta }))
        }
        "agenda_list" => {
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(25) as usize;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let open_todos: Vec<StoredTodo> = db
                .list_todos()?
                .into_iter()
                .filter(|t| !t.done)
                .take(limit)
                .collect();
            let pinned_notes: Vec<StoredNote> = db
                .list_notes()?
                .into_iter()
                .filter(|n| n.pinned)
                .take(limit)
                .collect();
            Ok(json!({
                "openTodos": open_todos,
                "pinnedNotes": pinned_notes,
            }))
        }
        "todo_list" => {
            let include_done = args
                .get("include_done")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let mut todos = db.list_todos()?;
            if !include_done {
                todos.retain(|t| !t.done);
            }
            Ok(json!({ "todos": todos }))
        }
        "notes_read" => {
            let note_id = args.get("note_id").and_then(|v| v.as_str()).map(str::trim);
            let query = args
                .get("query")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase());
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let mut notes = db.list_notes()?;
            if let Some(id) = note_id.filter(|s| !s.is_empty()) {
                notes.retain(|n| n.note_id == id);
            } else if let Some(q) = query.filter(|s| !s.is_empty()) {
                notes.retain(|n| {
                    n.title.to_ascii_lowercase().contains(&q)
                        || n.body.to_ascii_lowercase().contains(&q)
                });
            }
            Ok(json!({ "notes": notes }))
        }
        "pomodoro_control" => {
            let command = args
                .get("command")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| matches!(*s, "start" | "pause" | "resume" | "reset" | "stop"))
                .ok_or_else(|| "Invalid pomodoro command".to_string())?;
            let duration_minutes = args.get("duration_minutes").and_then(|v| v.as_u64());
            deps.events.emit_json(
                "bridge:pomodoro_control",
                json!({
                    "command": command,
                    "durationMinutes": duration_minutes,
                }),
            );
            Ok(json!({
                "ok": true,
                "command": command,
                "durationMinutes": duration_minutes,
            }))
        }
        "stay_awake_set" => {
            let enabled = args
                .get("enabled")
                .and_then(|v| v.as_bool())
                .ok_or_else(|| "`enabled` boolean is required".to_string())?;
            let duration_minutes = args
                .get("duration_minutes")
                .and_then(|v| v.as_u64())
                .unwrap_or(60);
            let active = apply_stay_awake(enabled)?;
            deps.stay_awake_active.store(active, Ordering::Release);
            deps.events.emit_json(
                "bridge:stay_awake_set",
                json!({
                    "enabled": active,
                    "durationMinutes": duration_minutes,
                }),
            );
            Ok(json!({
                "enabled": active,
                "durationMinutes": duration_minutes,
            }))
        }
        "water_log" => {
            let reset = args.get("reset").and_then(|v| v.as_bool()).unwrap_or(false);
            let amount_ml = args.get("amount_ml").and_then(|v| v.as_u64()).unwrap_or(250) as u32;
            let today = crate::storage::local_date_key_today();
            let hour = crate::storage::local_hour_slot_now();
            let persisted = deps.db.lock().ok().and_then(|db| {
                if reset {
                    db.reset_hydration_day(&today, None).ok()
                } else {
                    db.add_hydration(&today, &hour, amount_ml, None).ok()
                }
            });
            let total = if let Some(day) = &persisted {
                deps.water_total_ml.store(day.total_ml, Ordering::Release);
                day.total_ml
            } else if reset {
                deps.water_total_ml.store(0, Ordering::Release);
                0
            } else {
                deps.water_total_ml
                    .fetch_add(amount_ml, Ordering::AcqRel)
                    .saturating_add(amount_ml)
            };
            deps.events.emit_json(
                "mcp:water_logged",
                json!({
                    "amountMl": if reset { 0 } else { amount_ml },
                    "totalMl": total,
                    "reset": reset,
                    "day": persisted,
                }),
            );
            Ok(json!({ "totalMl": total }))
        }
        "notch_notify" => {
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`title` is required".to_string())?;
            let message = args
                .get("message")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`message` is required".to_string())?;
            let level = match args.get("level").and_then(|v| v.as_str()).unwrap_or("info") {
                "success" => "success",
                "warning" => "warning",
                "error" => "error",
                _ => "info",
            };
            let source = args
                .get("source")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("MCP");
            let copy_text = args
                .get("copy")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from);
            let open_target = args
                .get("open_target")
                .or_else(|| args.get("url"))
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from);
            if let Some(ref target) = open_target {
                let lower = target.to_ascii_lowercase();
                if lower.starts_with("http://") || lower.starts_with("https://") {
                    if !is_allowed_http_url(target) {
                        return Err("`open_target` URL is invalid".to_string());
                    }
                } else if target.contains("://")
                    || crate::ipc::has_explicit_non_drive_scheme(target)
                    || is_blocked_windows_unc_or_device_path(target)
                {
                    return Err(
                        "`open_target` must be an http(s):// URL or a safe local filesystem path"
                            .to_string(),
                    );
                }
            }
            let now_ms = unix_timestamp_ms();
            let id = format!(
                "notif-{}-{}",
                now_ms,
                REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
            );
            let stored = crate::storage::StoredNotification {
                id: id.clone(),
                source: source.to_string(),
                title: title.to_string(),
                message: message.to_string(),
                level: level.to_string(),
                copy_text,
                open_target,
                created_at_ms: now_ms,
            };
            {
                let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
                db.insert_notification(&stored)?;
            }
            deps.events.emit_json(
                "mcp:notch_notify",
                json!({
                    "id": stored.id,
                    "source": stored.source,
                    "title": stored.title,
                    "message": stored.message,
                    "level": stored.level,
                    "copyText": stored.copy_text,
                    "openTarget": stored.open_target,
                    "createdAtMs": stored.created_at_ms,
                }),
            );
            if let Some(ws_json) = crate::bridge_server::build_notify_ws_json(
                &stored.title,
                &stored.message,
                &stored.level,
            ) {
                let _ = deps.android_outbound_tx.send(ws_json);
            }
            Ok(json!({
                "displayed": true,
                "id": stored.id,
                "notification": stored,
            }))
        }
        "notch_status_banner" => {
            let text = args
                .get("text")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`text` is required".to_string())?;
            let badge = args.get("badge").and_then(|v| v.as_str());
            let duration_sec = args
                .get("duration_sec")
                .and_then(|v| v.as_u64())
                .unwrap_or(10);
            deps.events.emit_json(
                "mcp:notch_status_banner",
                json!({
                    "text": text,
                    "badge": badge,
                    "durationSec": duration_sec,
                }),
            );
            Ok(json!({ "displayed": true }))
        }
        "media_control" => {
            let command = args
                .get("command")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "`command` is required".to_string())?;
            if command == "status" {
                let np = query_gsmtc_now_playing()?;
                return serde_json::to_value(np).map_err(|e| e.to_string());
            }
            let seek = args
                .get("seek_seconds")
                .and_then(|v| v.as_u64())
                .map(|v| v as u32);
            let ok = send_gsmtc_command(command, seek)?;
            Ok(json!({ "dispatched": ok, "command": command }))
        }
        "audio_mixer_set" => {
            let list_only = args
                .get("list_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let volume = args
                .get("volume")
                .and_then(|v| v.as_u64())
                .map(|v| v.min(100) as u8);
            let muted = args.get("muted").and_then(|v| v.as_bool());
            if list_only || (volume.is_none() && muted.is_none()) {
                let sessions = list_wasapi_sessions()?;
                return Ok(json!({ "sessions": sessions }));
            }
            let session_id = args
                .get("session_id")
                .and_then(|v| v.as_str())
                .unwrap_or("master");
            set_wasapi_session_audio(session_id, volume, muted)?;
            Ok(json!({ "updated": true, "sessionId": session_id }))
        }
        "settings_get" => {
            let cfg = deps
                .settings
                .lock()
                .map_err(|_| "Settings lock poisoned".to_string())?;
            // Return strictly safe non-secret preferences; never expose vault/bridge/mcp mutation surface.
            Ok(json!({
                "schemaVersion": cfg.schema_version,
                "shell": cfg.shell,
                "shortcuts": cfg.shortcuts,
                "askAiProfile": cfg.vault_policy.ask_ai_profile,
            }))
        }
        "settings_patch" => {
            let patch = args
                .get("patch")
                .and_then(|v| v.as_object())
                .ok_or_else(|| "`patch` must be a JSON object".to_string())?;

            // Reject privileged domains so change_notch_settings cannot alter MCP, Bridge, or Windows Hello policy.
            for forbidden in ["mcpServer", "androidBridge", "vaultPolicy", "faceIdHelloConfig"] {
                if patch.contains_key(forbidden) {
                    return Err(format!(
                        "settings_patch cannot modify restricted security domain `{forbidden}`"
                    ));
                }
            }

            let mut cfg = deps
                .settings
                .lock()
                .map_err(|_| "Settings lock poisoned".to_string())?;
            if let Some(shell_patch) = patch.get("shell") {
                if let Some(obj) = shell_patch.as_object() {
                    if let Some(style) = obj.get("style").and_then(|v| v.as_str()) {
                        if !matches!(style, "notch" | "island") {
                            return Err("`shell.style` must be 'notch' or 'island'".to_string());
                        }
                    }
                    if let Some(theme) = obj.get("theme").and_then(|v| v.as_str()) {
                        if !matches!(theme, "oled" | "liquid_glass") {
                            return Err(
                                "`shell.theme` must be 'oled' or 'liquid_glass'".to_string(),
                            );
                        }
                    }
                    if let Some(edge) = obj.get("sideNotchEdge").and_then(|v| v.as_str()) {
                        if !matches!(edge, "left" | "right") {
                            return Err(
                                "`shell.sideNotchEdge` must be 'left' or 'right'".to_string(),
                            );
                        }
                    }
                }
                let mut shell_val = serde_json::to_value(&cfg.shell).map_err(|e| e.to_string())?;
                merge_json_object_safe(&mut shell_val, shell_patch.clone());
                cfg.shell = serde_json::from_value(shell_val)
                    .map_err(|e| format!("Invalid `shell` patch: {e}"))?;
            }
            if let Some(profile) = patch.get("askAiProfile").and_then(|v| v.as_str()) {
                if matches!(profile, "fast" | "balanced") {
                    cfg.vault_policy.ask_ai_profile = profile.to_string();
                } else {
                    return Err("`askAiProfile` must be 'fast' or 'balanced'".to_string());
                }
            }
            cfg.enforce_invariants();
            cfg.save_atomic(&deps.paths.config_file)?;
            let snapshot = json!({
                "shell": cfg.shell,
                "askAiProfile": cfg.vault_policy.ask_ai_profile,
            });
            deps.events
                .emit_json("mcp:settings_patched", snapshot.clone());
            Ok(snapshot)
        }
        "plugins_list" => {
            let plugins = deps
                .plugins
                .lock()
                .map_err(|_| "Plugins lock poisoned".to_string())?;
            Ok(json!({ "plugins": *plugins }))
        }
        "plugins_toggle" => {
            let plugin_id = args
                .get("plugin_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "`plugin_id` is required".to_string())?;
            let enabled = args
                .get("enabled")
                .and_then(|v| v.as_bool())
                .ok_or_else(|| "`enabled` is required".to_string())?;
            let mut plugins = deps
                .plugins
                .lock()
                .map_err(|_| "Plugins lock poisoned".to_string())?;
            let entry = plugins
                .iter_mut()
                .find(|p| p.id == plugin_id)
                .ok_or_else(|| format!("Unknown plugin_id `{plugin_id}`"))?;
            entry.enabled = enabled;
            let updated = entry.clone();
            deps.events.emit_json(
                "mcp:plugin_toggled",
                json!({ "pluginId": updated.id, "enabled": updated.enabled }),
            );
            Ok(json!({ "plugin": updated }))
        }
        "screen_capture_ocr" => {
            let max_chars = args
                .get("max_chars")
                .and_then(|v| v.as_u64())
                .unwrap_or(4096) as usize;
            let text = capture_primary_screen_and_ocr(max_chars.clamp(64, 32_768))?;
            Ok(json!({ "text": text, "charCount": text.chars().count() }))
        }
        "telemetry_snapshot" => {
            let mut prev = deps
                .prev_cpu
                .lock()
                .map_err(|_| "CPU sample lock poisoned".to_string())?;
            let snap = sample_windows_telemetry(&mut prev)?;
            Ok(json!({
                "telemetry": snap,
                "stayAwake": deps.stay_awake_active.load(Ordering::Acquire),
            }))
        }
        "ai_quotas_read" => {
            let (hello_protected, ask_ai_profile) = deps
                .settings
                .lock()
                .map(|s| (s.vault_policy.require_windows_hello, s.vault_policy.ask_ai_profile.clone()))
                .unwrap_or((true, "fast".to_string()));
            let gemini = vault::vault_status(VAULT_TARGET_GEMINI, hello_protected)
                .map_err(|e| e.message)?;
            let deskdeck = vault::vault_status(VAULT_TARGET_DESKDECK, hello_protected)
                .map_err(|e| e.message)?;
            Ok(json!({
                "askAiProfile": ask_ai_profile,
                "vaultSlots": [gemini, deskdeck],
            }))
        }
        "quick_action_run" => {
            let action_id = args
                .get("action_id")
                .and_then(|v| v.as_str())
                .filter(|s| {
                    matches!(
                        *s,
                        "camera_voice"
                            | "open_camera"
                            | "toggle_expand"
                            | "play_pause"
                            | "start_dictation"
                            | "toggle_clipboard"
                    )
                })
                .ok_or_else(|| "Unsupported quick action_id".to_string())?;
            deps.events
                .emit_json("notch:hotkey_triggered", json!({ "actionId": action_id }));
            Ok(json!({ "triggered": true, "actionId": action_id }))
        }
        "ring_preset_trigger" => {
            let preset_id = args
                .get("preset_id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "`preset_id` is required".to_string())?;
            let label = args.get("label").and_then(|v| v.as_str());
            deps.events.emit_json(
                "mcp:ring_preset_triggered",
                json!({ "presetId": preset_id, "label": label }),
            );
            Ok(json!({ "triggered": true, "presetId": preset_id }))
        }
        "todo_create" => {
            let text = args
                .get("text")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`text` is required".to_string())?;
            let todo_id = args
                .get("todo_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| {
                    format!(
                        "todo-{}-{}",
                        unix_timestamp_ms(),
                        REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
                    )
                });
            let done = args.get("done").and_then(|v| v.as_bool()).unwrap_or(false);
            let todo = StoredTodo {
                todo_id,
                text: text.to_string(),
                done,
                created_at_ms: unix_timestamp_ms(),
            };
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            db.upsert_todo(&todo)?;
            deps.events
                .emit_json("mcp:todo_created", json!({ "todo": todo }));
            Ok(json!({ "todo": todo }))
        }
        "notes_upsert" => {
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`title` is required".to_string())?;
            let body = args
                .get("body")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "`body` is required".to_string())?;
            let pinned = args
                .get("pinned")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let note_id = args
                .get("note_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| {
                    format!(
                        "note-{}-{}",
                        unix_timestamp_ms(),
                        REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
                    )
                });
            let note = StoredNote {
                note_id: note_id.clone(),
                title: title.to_string(),
                body: body.to_string(),
                pinned,
                updated_at_ms: unix_timestamp_ms(),
            };
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            db.upsert_note(&note)?;
            deps.events.emit_json(
                "bridge:note_upsert",
                json!({
                    "noteId": note.note_id,
                    "title": note.title,
                    "body": note.body,
                    "pinned": note.pinned,
                }),
            );
            Ok(json!({ "note": note }))
        }
        "shelf_add" => {
            let kind = args
                .get("kind")
                .and_then(|v| v.as_str())
                .filter(|k| matches!(*k, "file" | "link" | "text"))
                .ok_or_else(|| "`kind` must be 'file', 'link', or 'text'".to_string())?;
            let title = args
                .get("title")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`title` is required".to_string())?;
            let ref_value = args
                .get("ref_value")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`ref_value` is required".to_string())?;
            validate_shelf_ref(kind, ref_value)?;
            let item_id = args
                .get("item_id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| {
                    format!(
                        "shelf-{}-{}",
                        unix_timestamp_ms(),
                        REQUEST_SEQ.fetch_add(1, Ordering::Relaxed)
                    )
                });
            let item = StoredShelfItem {
                item_id,
                kind: kind.to_string(),
                title: title.to_string(),
                ref_value: ref_value.to_string(),
                added_at_ms: unix_timestamp_ms(),
            };
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            db.upsert_shelf_item(&item)?;
            deps.events.emit_json(
                "mcp:shelf_updated",
                json!({ "action": "add", "item": item }),
            );
            Ok(json!({ "item": item }))
        }
        "items_delete" => {
            let kind = args
                .get("kind")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "`kind` is required".to_string())?;
            let item_id = args
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "`id` is required".to_string())?;
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let deleted = match kind {
                "todo" => db.delete_todo(item_id)?,
                "note" => db.delete_note(item_id)?,
                "shelf" => db.delete_shelf_item(item_id)?,
                other => return Err(format!("Unsupported item kind `{other}`")),
            };
            deps.events.emit_json(
                "mcp:items_deleted",
                json!({ "kind": kind, "id": item_id, "deleted": deleted }),
            );
            if kind == "shelf" && deleted {
                deps.events.emit_json(
                    "mcp:shelf_updated",
                    json!({ "action": "delete", "itemId": item_id }),
                );
            }
            Ok(json!({ "deleted": deleted, "kind": kind, "id": item_id }))
        }
        "shelf_clear" => {
            let confirm = args.get("confirm").and_then(|v| v.as_bool()).unwrap_or(true);
            if !confirm {
                return Err("`confirm` must be true to clear the shelf".to_string());
            }
            let db = deps.db.lock().map_err(|_| "SQLite lock poisoned".to_string())?;
            let deleted_count = db.clear_shelf_items()?;
            deps.events.emit_json(
                "mcp:shelf_updated",
                json!({ "action": "clear", "deletedCount": deleted_count }),
            );
            Ok(json!({ "cleared": true, "deletedCount": deleted_count }))
        }
        other => Err(format!("Unimplemented tool `{other}`")),
    }
}

fn merge_json_object_safe(target: &mut serde_json::Value, patch: serde_json::Value) {
    match (target, patch) {
        (serde_json::Value::Object(t_map), serde_json::Value::Object(p_map)) => {
            for (k, v) in p_map {
                merge_json_object_safe(t_map.entry(k).or_insert(serde_json::Value::Null), v);
            }
        }
        (t, p) => {
            *t = p;
        }
    }
}

fn capture_primary_screen_and_ocr(max_chars: usize) -> Result<String, String> {
    #[cfg(windows)]
    {
        use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
        use windows::Media::Ocr::OcrEngine;
        use windows::Storage::Streams::DataWriter;
        use windows::Win32::Foundation::{HWND, RECT};
        use windows::Win32::Graphics::Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
            GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
        };
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

        struct DcGuard(HWND, HDC);
        impl Drop for DcGuard {
            fn drop(&mut self) {
                unsafe {
                    let _ = ReleaseDC(self.0, self.1);
                }
            }
        }
        struct MemDcGuard(HDC);
        impl Drop for MemDcGuard {
            fn drop(&mut self) {
                unsafe {
                    let _ = DeleteDC(self.0);
                }
            }
        }
        struct BitmapGuard(HBITMAP);
        impl Drop for BitmapGuard {
            fn drop(&mut self) {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(self.0 .0));
                }
            }
        }
        struct ComGuard(bool);
        impl Drop for ComGuard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe { CoUninitialize() };
                }
            }
        }

        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let _com = ComGuard(hr.is_ok());

            let width = GetSystemMetrics(SM_CXSCREEN).max(1);
            let height = GetSystemMetrics(SM_CYSCREEN).max(1);
            let _unused = RECT::default();

            let screen_dc = GetDC(HWND::default());
            if screen_dc.is_invalid() {
                return Err("GetDC failed for primary display".to_string());
            }
            let _screen_guard = DcGuard(HWND::default(), screen_dc);

            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_invalid() {
                return Err("CreateCompatibleDC failed".to_string());
            }
            let _mem_guard = MemDcGuard(mem_dc);

            let bmp = CreateCompatibleBitmap(screen_dc, width, height);
            if bmp.is_invalid() {
                return Err("CreateCompatibleBitmap failed".to_string());
            }
            let _bmp_guard = BitmapGuard(bmp);

            let old_obj = SelectObject(mem_dc, HGDIOBJ(bmp.0));
            let blt_res = BitBlt(mem_dc, 0, 0, width, height, screen_dc, 0, 0, SRCCOPY);
            if blt_res.is_err() {
                SelectObject(mem_dc, old_obj);
                return Err("BitBlt screen capture failed".to_string());
            }

            let mut bmi = BITMAPINFO::default();
            bmi.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down BGRA
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            };

            let byte_len = (width as usize)
                .checked_mul(height as usize)
                .and_then(|px| px.checked_mul(4))
                .ok_or_else(|| "Screen capture dimensions overflow".to_string())?;
            let mut pixels = vec![0u8; byte_len];

            let lines = GetDIBits(
                mem_dc,
                bmp,
                0,
                height as u32,
                Some(pixels.as_mut_ptr() as *mut c_void),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            SelectObject(mem_dc, old_obj);
            if lines == 0 {
                return Err("GetDIBits failed to read captured pixels".to_string());
            }

            let writer = DataWriter::new().map_err(|e| format!("DataWriter::new failed: {e}"))?;
            writer
                .WriteBytes(&pixels)
                .map_err(|e| format!("DataWriter::WriteBytes failed: {e}"))?;
            let ibuf = writer
                .DetachBuffer()
                .map_err(|e| format!("DataWriter::DetachBuffer failed: {e}"))?;

            let soft_bmp =
                SoftwareBitmap::CreateCopyFromBuffer(&ibuf, BitmapPixelFormat::Bgra8, width, height)
                    .map_err(|e| format!("SoftwareBitmap::CreateCopyFromBuffer failed: {e}"))?;

            let engine = OcrEngine::TryCreateFromUserProfileLanguages()
                .map_err(|e| format!("OcrEngine unavailable: {e}"))?;
            let ocr_res = engine
                .RecognizeAsync(&soft_bmp)
                .and_then(|op| op.get())
                .map_err(|e| format!("OcrEngine::RecognizeAsync failed: {e}"))?;
            let raw_text = ocr_res
                .Text()
                .map(|h| h.to_string_lossy())
                .map_err(|e| format!("OcrResult::Text failed: {e}"))?;

            Ok(raw_text.chars().take(max_chars).collect())
        }
    }

    #[cfg(not(windows))]
    {
        let _ = max_chars;
        Err("Windows Media OCR is only available on Windows".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_sanitized_command_preview_includes_only_parameter_names_never_values() {
        let def = find_tool_definition("shelf_add").expect("shelf_add definition");

        let empty_preview = build_sanitized_command_preview(&def, &json!({}));
        assert_eq!(empty_preview, "shelf_add()");

        let non_obj_preview = build_sanitized_command_preview(&def, &json!("secret-value"));
        assert_eq!(non_obj_preview, "shelf_add()");

        let args = json!({
            "kind": "link",
            "title": "Top Secret Spec",
            "ref_value": "https://private.internal/token=12345"
        });
        let preview = build_sanitized_command_preview(&def, &args);
        assert!(preview.starts_with("shelf_add(") && preview.ends_with(')'));
        assert!(preview.contains("kind"));
        assert!(preview.contains("title"));
        assert!(preview.contains("ref_value"));
        assert!(!preview.contains("Top Secret Spec"));
        assert!(!preview.contains("12345"));
    }

    #[test]
    fn execute_mcp_tool_validates_inputs_and_persists_to_isolated_sqlite() {
        let (dir, deps, events, _approval, db, _tx) =
            super::super::tests::make_isolated_mcp_deps("tools-exec", true);

        // SEC-H2: clipboard_search and clipboard_recent fail closed without HelloUnlockLease or during WTS lock.
        db.lock()
            .unwrap()
            .insert_clipboard_if_allowed("c-1", "text", "rust windows test", false, &[])
            .unwrap();
        assert!(execute_mcp_tool(&deps, "clipboard_search", &json!({ "query": "rust" }))
            .unwrap_err()
            .contains("CLIPBOARD_LOCKED"));
        assert!(execute_mcp_tool(&deps, "clipboard_recent", &json!({ "limit": 5 }))
            .unwrap_err()
            .contains("CLIPBOARD_LOCKED"));

        deps.hello_unlock_lease.grant_for_minutes(5);
        deps.approval.on_workstation_locked();
        assert!(execute_mcp_tool(&deps, "clipboard_search", &json!({ "query": "rust" }))
            .unwrap_err()
            .contains("WORKSTATION_LOCKED"));
        deps.approval.on_workstation_unlocked();

        // clipboard_search rejects blank query and returns matching rows once unlocked
        assert!(execute_mcp_tool(&deps, "clipboard_search", &json!({ "query": "  " })).is_err());
        let search = execute_mcp_tool(&deps, "clipboard_search", &json!({ "query": "rust" }))
            .expect("clipboard_search ok");
        assert_eq!(search["entries"].as_array().unwrap().len(), 1);

        // notch_notify rejects non-drive schemes like javascript:
        assert!(execute_mcp_tool(
            &deps,
            "notch_notify",
            &json!({ "title": "XSS", "message": "Hi", "open_target": "javascript:alert(1)" })
        )
        .is_err());

        // shelf_add rejects UNC file paths and allows valid https link
        assert!(execute_mcp_tool(
            &deps,
            "shelf_add",
            &json!({ "kind": "file", "title": "Bad", "ref_value": r"\\evil\share\x.txt" })
        )
        .is_err());

        let added = execute_mcp_tool(
            &deps,
            "shelf_add",
            &json!({ "kind": "link", "title": "Docs", "ref_value": "https://example.com" }),
        )
        .expect("shelf_add ok");
        let item_id = added["item"]["itemId"].as_str().unwrap().to_string();

        let listed = execute_mcp_tool(&deps, "shelf_list", &json!({ "limit": 10 })).unwrap();
        assert_eq!(listed["items"].as_array().unwrap().len(), 1);

        let inspected =
            execute_mcp_tool(&deps, "shelf_inspect", &json!({ "item_id": item_id })).unwrap();
        assert_eq!(inspected["item"]["title"], "Docs");

        // pomodoro_control validates command enum and emits event
        assert!(execute_mcp_tool(&deps, "pomodoro_control", &json!({ "command": "explode" })).is_err());
        let pomo = execute_mcp_tool(
            &deps,
            "pomodoro_control",
            &json!({ "command": "start", "duration_minutes": 25 }),
        )
        .expect("pomodoro start");
        assert_eq!(pomo["ok"], true);
        assert_eq!(pomo["command"], "start");

        // water_log adds and resets hydration
        let w1 = execute_mcp_tool(&deps, "water_log", &json!({ "amount_ml": 300 })).unwrap();
        assert_eq!(w1["totalMl"], 300);
        let w2 = execute_mcp_tool(&deps, "water_log", &json!({ "reset": true })).unwrap();
        assert_eq!(w2["totalMl"], 0);

        // notch_notify rejects invalid open_target and emits valid alert
        assert!(execute_mcp_tool(
            &deps,
            "notch_notify",
            &json!({ "title": "Hi", "message": "Bad URL", "open_target": "https://bad host" })
        )
        .is_err());
        let notified = execute_mcp_tool(
            &deps,
            "notch_notify",
            &json!({ "title": "Build", "message": "Green", "level": "success" }),
        )
        .expect("notch_notify ok");
        assert_eq!(notified["displayed"], true);

        // settings_patch blocks privileged security domains while allowing shell style
        assert!(execute_mcp_tool(
            &deps,
            "settings_patch",
            &json!({ "patch": { "vaultPolicy": { "requireWindowsHello": false } } })
        )
        .is_err());
        let patched = execute_mcp_tool(
            &deps,
            "settings_patch",
            &json!({ "patch": { "shell": { "style": "island" } } }),
        )
        .expect("settings_patch shell ok");
        assert_eq!(patched["shell"]["style"], "island");

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted.iter().any(|(e, _)| e == "bridge:pomodoro_control"));
        assert!(emitted.iter().any(|(e, _)| e == "mcp:water_logged"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
