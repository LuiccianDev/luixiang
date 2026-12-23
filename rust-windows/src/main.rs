//! Luixiang Desktop Notch Studio — Native Windows 10/11 Desktop Host (Tauri v2 + Win32 Hooks)

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use tauri::menu::{CheckMenuItem, CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};
use tokio::sync::{broadcast, RwLock};

use luixiang_desktop_notch::bridge_server::{
    AuthRateLimiter, AuthRejectAuditLimiter, BridgeEventSink, BridgeRuntimeDeps,
    BridgeServerManager, PomodoroStateSnapshot,
};
use luixiang_desktop_notch::command_bus::ApprovalCoordinator;
use luixiang_desktop_notch::desktop_window::{
    apply_notch_compact_top_strip, apply_notch_overlay_chrome_styles,
    configure_webview2_media_permissions, ensure_toolwindow_ex_style, enumerate_windows_monitors,
    resolve_target_monitor, reveal_main_overlay_window, spawn_click_through_tracker,
    spawn_hotkey_and_session_thread, ClickThroughState,
};
use luixiang_desktop_notch::hardware_audio::{CpuTimesSample, StayAwakeManager};
use luixiang_desktop_notch::ipc::{
    self, format_tray_monitor_label, open_or_focus_settings_window, switch_active_monitor,
    tray_localization_strings, AppRuntimeState, TrayMenuHandles, TrayMonitorMenuItem,
};
use luixiang_desktop_notch::mcp_runtime::{default_plugins, McpRuntimeDeps, McpServerManager};
use luixiang_desktop_notch::media_service::MediaServiceHandle;
use luixiang_desktop_notch::storage::{AppPersistedSettings, LocalDatabase, StoragePaths};
use luixiang_desktop_notch::vault::HelloUnlockLease;

struct TauriBridgeEventSink(tauri::AppHandle);

impl BridgeEventSink for TauriBridgeEventSink {
    fn emit_json(&self, event: &str, payload: serde_json::Value) {
        let _ = self.0.emit(event, payload);
    }
}

fn log_startup_error(paths: Option<&StoragePaths>, context: &str, err: &str) {
    use std::io::Write;
    let ts_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let line = format!("[{ts_ms}] [startup:{context}] {err}\n");

    #[cfg(debug_assertions)]
    eprint!("{line}");

    let log_path = paths
        .and_then(|p| p.sqlite_file.parent().map(|dir| dir.join("startup-error.log")))
        .unwrap_or_else(|| std::env::temp_dir().join("luixiang-startup-error.log"));

    if let Some(parent) = log_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

fn show_startup_error_dialog(message: &str) {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

        let title: Vec<u16> = OsStr::new("Luixiang Desktop Notch")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let body: Vec<u16> = OsStr::new(message)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let _ = MessageBoxW(
                None,
                PCWSTR(body.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    #[cfg(not(windows))]
    {
        eprintln!("[luixiang:fatal] {message}");
    }
}

fn main() {
    luixiang_desktop_notch::hardware_audio::init_com_security_for_wmi();

    let paths = match StoragePaths::resolve_default() {
        Ok(p) => p,
        Err(err) => {
            log_startup_error(None, "storage_paths", &err);
            show_startup_error_dialog(&format!(
                "No se pudieron resolver las rutas de almacenamiento de Luixiang.\n\nDetalle: {err}"
            ));
            return;
        }
    };
    let settings = match AppPersistedSettings::load_or_default(&paths.config_file) {
        Ok(cfg) => cfg,
        Err(err) => {
            log_startup_error(Some(&paths), "load_settings", &err);
            AppPersistedSettings::default()
        }
    };

    #[cfg(debug_assertions)]
    {
        eprintln!(
            "[luixiang:debug] config={} sqlite={} android_bridge.enabled={} mcp_server.enabled={} is_dev={}",
            paths.config_file.display(),
            paths.sqlite_file.display(),
            settings.android_bridge.enabled,
            settings.mcp_server.enabled,
            tauri::is_dev()
        );
    }

    let db = match LocalDatabase::open(&paths.sqlite_file) {
        Ok(opened) => Arc::new(Mutex::new(opened)),
        Err(err) => {
            log_startup_error(Some(&paths), "open_sqlite", &err);
            show_startup_error_dialog(&format!(
                "No se pudo abrir la base local luixiang.db. Revisa startup-error.log en %LOCALAPPDATA%\\Luixiang\\.\n\nDetalle: {err}"
            ));
            return;
        }
    };

    let initial_shortcuts = settings.shortcuts.clone();
    let click_through = Arc::new(ClickThroughState::default());
    let approval = Arc::new(ApprovalCoordinator::new());
    let auto_deny_on_session_lock =
        Arc::new(AtomicBool::new(settings.mcp_server.auto_deny_on_session_lock));
    let hello_unlock_lease = Arc::new(HelloUnlockLease::new());
    let (android_outbound_tx, _) = broadcast::channel::<String>(64);

    let run_res = tauri::Builder::default()
        .setup(move |app| {
            let app_handle = app.handle().clone();
            let shared_settings = Arc::new(Mutex::new(settings.clone()));
            let hotkeys = spawn_hotkey_and_session_thread(
                app_handle.clone(),
                initial_shortcuts,
                Arc::clone(&approval),
                Arc::clone(&auto_deny_on_session_lock),
                android_outbound_tx.clone(),
                Arc::clone(&db),
                Arc::clone(&hello_unlock_lease),
                Arc::clone(&shared_settings),
            );

            let prev_cpu: Arc<Mutex<Option<CpuTimesSample>>> = Arc::new(Mutex::new(None));
            let stay_awake_active = Arc::new(AtomicBool::new(false));
            let last_now_playing = Arc::new(RwLock::new(None));
            let android_config = Arc::new(RwLock::new(settings.android_bridge.clone()));
            let events: Arc<dyn BridgeEventSink> =
                Arc::new(TauriBridgeEventSink(app_handle.clone()));
            let stay_awake_manager = StayAwakeManager::spawn(
                Arc::clone(&stay_awake_active),
                Arc::clone(&events),
                android_outbound_tx.clone(),
            );
            let media_service =
                MediaServiceHandle::spawn(Arc::clone(&events), android_outbound_tx.clone());
            let pomodoro_state = Arc::new(Mutex::new(PomodoroStateSnapshot::default()));

            let paired_settings = Arc::clone(&shared_settings);
            let paired_paths = paths.clone();
            let on_device_paired: Arc<dyn Fn(luixiang_desktop_notch::storage::PairedAndroidDeviceRecord) + Send + Sync> =
                Arc::new(move |record| {
                    if let Ok(mut cfg) = paired_settings.lock() {
                        if let Some(existing) = cfg
                            .android_bridge
                            .paired_devices
                            .iter_mut()
                            .find(|d| d.id == record.id)
                        {
                            *existing = record;
                        } else {
                            cfg.android_bridge.paired_devices.insert(0, record);
                        }
                        let _ = cfg.save_atomic(&paired_paths.config_file);
                    }
                });

            let bridge_deps = BridgeRuntimeDeps {
                config: Arc::clone(&android_config),
                shell_style: Arc::new(RwLock::new(settings.shell.style.clone())),
                db: Arc::clone(&db),
                approval: Arc::clone(&approval),
                auto_deny_on_session_lock: Arc::clone(&auto_deny_on_session_lock),
                outbound_tx: android_outbound_tx.clone(),
                stay_awake_active: Arc::clone(&stay_awake_active),
                stay_awake_manager: stay_awake_manager.clone(),
                media_service: media_service.clone(),
                pomodoro_state,
                prev_cpu: Arc::clone(&prev_cpu),
                active_clients: Arc::new(AtomicU32::new(0)),
                listening: Arc::new(AtomicBool::new(false)),
                last_now_playing: Arc::clone(&last_now_playing),
                events: Arc::clone(&events),
                token_reader: BridgeRuntimeDeps::dpapi_token_reader(),
                hmac_key_reader: BridgeRuntimeDeps::dpapi_hmac_key_reader(),
                session_registry: Arc::new(
                    luixiang_desktop_notch::bridge_server::ActiveSessionRegistry::new(),
                ),
                on_device_paired: Some(on_device_paired),
                certs_dir: paths.certs_dir.clone(),
                qr_session: Arc::new(Mutex::new(None)),
                auth_reject_limiter: Arc::new(Mutex::new(AuthRejectAuditLimiter::new())),
                auth_rate_limiter: Arc::new(Mutex::new(AuthRateLimiter::new())),
            };
            let bridge_manager = match BridgeServerManager::new(bridge_deps) {
                Ok(mgr) => Arc::new(mgr),
                Err(err) => {
                    log_startup_error(Some(&paths), "bridge_manager_new", &err);
                    return Err(std::io::Error::other(err).into());
                }
            };

            // AB-01 opt-in invariant: open 0 sockets unless both enabled AND auto_start_with_notch are true
            if settings.android_bridge.enabled && settings.android_bridge.auto_start_with_notch {
                if let Err(err) =
                    bridge_manager.reconcile(&settings.android_bridge, &settings.shell.style)
                {
                    log_startup_error(Some(&paths), "bridge_reconcile", &err);
                }
            }

            let mcp_deps = McpRuntimeDeps {
                config: Arc::new(std::sync::RwLock::new(settings.mcp_server.clone())),
                android_config,
                settings: Arc::clone(&shared_settings),
                paths: paths.clone(),
                db: Arc::clone(&db),
                approval: Arc::clone(&approval),
                hello_unlock_lease: Arc::clone(&hello_unlock_lease),
                stay_awake_active: Arc::clone(&stay_awake_active),
                prev_cpu: Arc::clone(&prev_cpu),
                last_now_playing,
                events,
                android_outbound_tx: android_outbound_tx.clone(),
                active_clients: Arc::new(AtomicU32::new(0)),
                listening: Arc::new(AtomicBool::new(false)),
                plugins: Arc::new(Mutex::new(default_plugins())),
                water_total_ml: Arc::new(AtomicU32::new(0)),
                pipe_path_override: None,
            };
            let mcp_manager = match McpServerManager::new(mcp_deps) {
                Ok(mgr) => Arc::new(mgr),
                Err(err) => {
                    log_startup_error(Some(&paths), "mcp_manager_new", &err);
                    return Err(std::io::Error::other(err).into());
                }
            };

            // MCP-01 opt-in invariant: open 0 Named Pipe instances unless explicitly enabled
            if settings.mcp_server.enabled {
                if let Err(err) = mcp_manager.reconcile(&settings.mcp_server) {
                    log_startup_error(Some(&paths), "mcp_reconcile", &err);
                }
            }

            let startup_monitors = enumerate_windows_monitors();
            let startup_display_index = settings.shell.display_index;
            let startup_tray_strings = tray_localization_strings(settings.language.as_deref());
            let startup_target = resolve_target_monitor(&startup_monitors, startup_display_index);
            click_through.set_active_monitor(startup_target.clone());
            click_through.set_compact_idle_strip(true);

            let hwnd_raw = AtomicIsize::new(0);
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(windows)]
                if let Ok(hwnd) = window.hwnd() {
                    let raw = hwnd.0 as isize;
                    hwnd_raw.store(raw, Ordering::Release);
                    apply_notch_overlay_chrome_styles(raw);
                    apply_notch_compact_top_strip(raw, &startup_target, true);
                    let _ = window.set_focusable(false);
                    ensure_toolwindow_ex_style(raw);
                    configure_webview2_media_permissions(&window);
                    spawn_click_through_tracker(
                        app_handle.clone(),
                        window.clone(),
                        raw,
                        Arc::clone(&click_through),
                    );

                    // Safety watchdog in case WebView2 / Vite delays the JS `window_reveal_main` signal.
                    let app_watchdog = app_handle.clone();
                    let click_watchdog = Arc::clone(&click_through);
                    std::thread::Builder::new()
                        .name("luixiang-reveal-watchdog".to_string())
                        .spawn(move || {
                            let timeout_ms = if cfg!(debug_assertions) { 12000 } else { 2500 };
                            std::thread::sleep(std::time::Duration::from_millis(timeout_ms));
                            if !click_watchdog.is_main_window_revealed() {
                                reveal_main_overlay_window(
                                    &app_watchdog,
                                    raw,
                                    &click_watchdog,
                                    "watchdog",
                                );
                            }
                        })
                        .ok();
                }
            }

            let mut display_menu_items: Vec<(i32, CheckMenuItem<tauri::Wry>)> = Vec::new();
            let mut tray_monitor_items: Vec<TrayMonitorMenuItem> = Vec::new();
            let display_primary_item =
                CheckMenuItemBuilder::with_id("display_primary", startup_tray_strings.display_primary)
                    .checked(startup_display_index < 0)
                    .build(app)?;
            display_menu_items.push((-1, display_primary_item.clone()));

            let mut display_submenu_builder =
                SubmenuBuilder::new(app, startup_tray_strings.display_menu)
                    .item(&display_primary_item);
            for mon in &startup_monitors {
                let idx = mon.index as i32;
                let resolution = mon.resolution_label();
                let label = format_tray_monitor_label(
                    &mon.name,
                    &resolution,
                    mon.is_primary,
                    startup_tray_strings,
                );
                let item = CheckMenuItemBuilder::with_id(format!("display_idx_{}", mon.index), label)
                    .checked(startup_display_index == idx)
                    .build(app)?;
                display_submenu_builder = display_submenu_builder.item(&item);
                display_menu_items.push((idx, item.clone()));
                tray_monitor_items.push(TrayMonitorMenuItem {
                    name: mon.name.clone(),
                    resolution,
                    is_primary: mon.is_primary,
                    item,
                });
            }
            let display_submenu = display_submenu_builder.build()?;

            // Native Windows System Tray icon (Left-click Toggle Notch / Right-click Menu: Toggle / Display / Settings / Quit)
            let toggle_item =
                MenuItemBuilder::with_id("toggle_notch", startup_tray_strings.toggle_notch)
                    .build(app)?;
            let settings_item =
                MenuItemBuilder::with_id("open_settings", startup_tray_strings.open_settings)
                    .build(app)?;
            let quit_item =
                MenuItemBuilder::with_id("quit", startup_tray_strings.quit).build(app)?;

            let menu_builder = MenuBuilder::new(app)
                .item(&toggle_item)
                .item(&display_submenu)
                .item(&settings_item);
            let devtools_item = None;
            let tray_menu = menu_builder.item(&quit_item).build()?;

            let tray_menu_handles = TrayMenuHandles {
                toggle_item,
                display_submenu,
                display_primary_item,
                monitor_items: tray_monitor_items,
                settings_item,
                devtools_item,
                quit_item,
            };

            let app_quitting = Arc::new(AtomicBool::new(false));
            app.manage(AppRuntimeState {
                paths,
                settings: shared_settings,
                settings_policy_write_lock: Arc::new(Mutex::new(())),
                hello_unlock_lease,
                db,
                approval,
                auto_deny_on_session_lock,
                android_outbound_tx,
                click_through,
                hotkeys,
                hwnd_raw,
                prev_cpu,
                stay_awake_active,
                stay_awake_manager,
                media_service,
                gsmtc_in_flight: Arc::new(AtomicBool::new(false)),
                bridge_manager,
                mcp_manager,
                display_menu_items: Mutex::new(display_menu_items),
                tray_menu_handles: Mutex::new(Some(tray_menu_handles)),
                app_quitting: Arc::clone(&app_quitting),
            });

            let mut tray_builder = TrayIconBuilder::with_id("luixiang-tray")
                .tooltip("Luixiang Desktop Notch")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "toggle_notch" => {
                        let _ = app.emit(
                            "notch:hotkey_triggered",
                            serde_json::json!({ "actionId": "toggle_expand" }),
                        );
                    }
                    "open_settings" => {
                        let _ = open_or_focus_settings_window(app, None, false);
                    }
                    "display_primary" => {
                        if let Some(state) = app.try_state::<AppRuntimeState>() {
                            let _ = switch_active_monitor(app, &state, -1);
                        }
                    }
                    id if id.starts_with("display_idx_") => {
                        if let Ok(idx) = id["display_idx_".len()..].parse::<i32>() {
                            if let Some(state) = app.try_state::<AppRuntimeState>() {
                                let _ = switch_active_monitor(app, &state, idx);
                            }
                        }
                    }
                    #[cfg(debug_assertions)]
                    "open_devtools" => {
                        if let Some(win) = app.get_webview_window("main") {
                            win.open_devtools();
                        }
                    }
                    "quit" => {
                        if let Some(state) = app.try_state::<AppRuntimeState>() {
                            state.app_quitting.store(true, Ordering::Release);
                            state.stay_awake_manager.shutdown();
                            state.media_service.shutdown();
                            state.mcp_manager.shutdown();
                            state.bridge_manager.shutdown();
                            state.click_through.stop();
                            state.hotkeys.shutdown();
                        }
                        if let Some(settings_win) = app.get_webview_window("settings") {
                            let _ = settings_win.destroy();
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let _ = tray.app_handle().emit(
                            "notch:hotkey_triggered",
                            serde_json::json!({ "actionId": "toggle_expand" }),
                        );
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let tray = tray_builder.build(app)?;
            app.manage(tray);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::vault_status,
            ipc::vault_prompt_store,
            ipc::vault_verify_gemini,
            ipc::vault_revoke,
            ipc::vault_hello_availability,
            ipc::vault_hello_verify,
            ipc::bridge_get_state,
            ipc::bridge_update_config,
            ipc::bridge_toggle_capability,
            ipc::bridge_rotate_qr,
            ipc::bridge_revoke_device,
            ipc::bridge_firewall_status,
            ipc::mcp_get_state,
            ipc::mcp_update_config,
            ipc::mcp_toggle_permission,
            ipc::mcp_apply_preset,
            ipc::mcp_connect_client,
            ipc::agent_get_pending,
            ipc::agent_resolve_prompt,
            ipc::audit_list,
            ipc::audit_clear,
            ipc::audit_record,
            ipc::notch_get_settings,
            ipc::notch_patch_settings,
            ipc::notch_sync_hotkeys,
            ipc::window_set_hit_regions,
            ipc::window_set_focusable,
            ipc::window_get_cursor_pos,
            ipc::window_set_compact_idle_strip,
            ipc::window_reveal_main,
            ipc::window_set_cursor_gaze_enabled,
            ipc::window_list_monitors,
            ipc::window_set_monitor,
            ipc::window_open_settings,
            ipc::window_close_settings,
            ipc::window_settings_control,
            ipc::window_settings_relay,
            ipc::hw_get_telemetry,
            ipc::hw_set_stay_awake,
            ipc::hw_list_audio_sessions,
            ipc::hw_set_audio_session,
            ipc::hw_get_now_playing,
            ipc::hw_media_command,
            ipc::hw_list_clipboard,
            ipc::hw_clipboard_set_pinned,
            ipc::hw_clipboard_delete,
            ipc::hw_list_brightness_monitors,
            ipc::hw_get_brightness,
            ipc::hw_set_brightness,
            ipc::hw_get_windows_wallpaper,
            ipc::hw_set_windows_wallpaper,
            ipc::hw_get_autostart,
            ipc::hw_set_autostart,
            ipc::notes_list,
            ipc::notes_upsert,
            ipc::notes_delete,
            ipc::shelf_list,
            ipc::shelf_upsert,
            ipc::shelf_delete,
            ipc::todos_list,
            ipc::todos_upsert,
            ipc::todos_delete,
            ipc::water_get_today,
            ipc::water_add,
            ipc::water_reset,
            ipc::notifications_list,
            ipc::notifications_delete,
            ipc::notifications_clear,
            ipc::notifications_open_target,
            ipc::ai_transcribe_audio,
            ipc::ai_ask,
            ipc::dictation_inject_text,
            ipc::bridge_sync_pomodoro_state,
        ])
        .run(tauri::generate_context!());

    // Tauri's run() returns Result; log and surface any fatal runtime error cleanly.
    if let Err(err) = run_res {
        let msg = err.to_string();
        log_startup_error(None, "tauri_run", &msg);
        show_startup_error_dialog(&format!(
            "Error al iniciar Luixiang Desktop Notch. Revisa startup-error.log en %LOCALAPPDATA%\\Luixiang\\.\n\nDetalle: {msg}"
        ));
    }
}
