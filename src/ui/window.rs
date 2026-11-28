use crate::config::{data_dir, Settings};
use crate::modules::{AppModules, FocusTimer, WaterTracker};
use crate::platform::clipboard::{
    read_clipboard_dib_bytes, read_clipboard_text, write_clipboard_text,
};
use crate::platform::hotkeys::{HOTKEY_AI, HOTKEY_OCR};
use crate::platform::{
    build_bmp_from_dib, create_app_hicon, enumerate_monitors, is_fullscreen_on_monitor, play_chime,
    query_caps_lock_on, query_keyboard_layout_label, resolve_target_monitor,
    set_start_with_windows, BatteryStatus, ClipboardHistory, ClipboardMonitor, HotkeyManager,
    LocalClock, ServiceBridge, ServiceCommand, ServiceEvent, WM_APP_SERVICE_EVENT,
};
use crate::ui::layout::{
    compute_hit_regions_with_options, dock_trigger_rect, hit_test, region_for, RectF, UiAction,
};
use crate::ui::renderer::{NotchRenderer, NotchVisualStyle, RenderMotion};
use crate::ui::settings_state::SettingsSection;
use crate::ui::settings_window::{
    SettingsWindowHandle, WM_APP_SETTINGS_CHANGED, WM_APP_SETTINGS_CLOSED,
};
use crate::ui::state::{enabled_pages, NotchAnimation, NotchMode, NotchPage, NotchState};
use crate::ui::tray::{
    TrayIcon, CMD_ABOUT, CMD_DISPLAY_BASE, CMD_DISPLAY_LAST, CMD_DISPLAY_MAIN, CMD_EXIT,
    CMD_NOTCH_SIZE_BASE, CMD_NOTCH_SIZE_LAST, CMD_SETTINGS, CMD_TOGGLE_MASCOT, CMD_TOGGLE_MINIMAL,
    CMD_TOGGLE_STARTUP, WM_TRAYICON,
};

use std::mem::size_of;
use std::path::PathBuf;
use std::time::Instant;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK, VK_ESCAPE, VK_LEFT, VK_RETURN,
    VK_RIGHT,
};
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, ShellExecuteW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow, DispatchMessageW, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, PostQuitMessage,
    RegisterClassExW, SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos,
    ShowWindow, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA, HICON, HWND_TOPMOST, ICON_BIG,
    ICON_SMALL, IDC_ARROW, MSG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNORMAL,
    SW_SHOWNOACTIVATE, WM_CHAR, WM_CLIPBOARDUPDATE, WM_COMMAND, WM_CREATE, WM_DESTROY,
    WM_DISPLAYCHANGE, WM_DROPFILES, WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_NCCREATE, WM_RBUTTONUP, WM_SETICON, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const WM_MOUSELEAVE: u32 = 0x02A3;

const TIMER_FOCUS_TICK: usize = 1;
const TIMER_POWER_POLL: usize = 2;
const TIMER_ANIM: usize = 3;
const TIMER_HOVER_POLL: usize = 4;

struct WindowState {
    settings: Settings,
    data_path: Option<PathBuf>,
    modules: AppModules,
    renderer: NotchRenderer,
    tray: TrayIcon,
    settings_window: SettingsWindowHandle,
    hotkeys: HotkeyManager,
    clipboard_monitor: ClipboardMonitor,
    clipboard_history: ClipboardHistory,
    battery: BatteryStatus,
    notch: NotchState,
    services: Option<ServiceBridge>,
    ocr_pending: bool,
    fullscreen_hidden: bool,
    last_display_index: i32,
    last_caps_lock: bool,
    last_kb_layout: String,
    last_volume_pct: Option<u8>,
    mouse_inside: bool,
    anim_timer_active: bool,
    hover_poll_active: bool,
    last_anim_instant: Option<Instant>,
    small_icon: Option<HICON>,
    big_icon: Option<HICON>,
}

pub struct NotchWindow {
    hwnd: HWND,
}

impl NotchWindow {
    pub fn create(settings: Settings, modules: AppModules) -> windows::core::Result<Self> {
        let hinstance = unsafe { GetModuleHandleW(None)? };
        let class_name = w!("LuixiangNotchWindow");

        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
            lpszClassName: class_name,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&wc) };

        let monitors = enumerate_monitors();
        let target_mon = resolve_target_monitor(&monitors, settings.display_index);
        let init_scale = settings.notch_scale(target_mon.height());
        let minimal = minimal_collapsed_active(&settings, &modules);
        let init_lyrics = settings.lyrics && modules.music.lyrics_open;
        let (init_lw, init_lh) = NotchMode::Collapsed.target_size_ex(init_lyrics, minimal);
        let init_w = (init_lw * init_scale).round().max(1.0) as i32;
        let init_h = (init_lh * init_scale).round().max(1.0) as i32;
        let y_offset = if settings.notch_style == 1 { 8 } else { 0 };
        let x = target_mon.left + (target_mon.width() - init_w) / 2;
        let y = target_mon.top + y_offset;

        let renderer = NotchRenderer::new()?;
        let clipboard_cap = settings.clipboard_max.max(5) as usize;
        let mut notch = NotchState {
            anim: NotchAnimation::new(init_lw, init_lh),
            ..NotchState::default()
        };
        notch.anim.snap_scale(init_scale);
        let pages = active_pages(&settings);
        notch.ensure_valid_page(&pages, false);

        let initial_display_index = settings.display_index;
        let state = Box::new(WindowState {
            settings,
            data_path: data_dir(),
            modules,
            renderer,
            tray: TrayIcon::default(),
            settings_window: SettingsWindowHandle::default(),
            hotkeys: HotkeyManager::default(),
            clipboard_monitor: ClipboardMonitor::default(),
            clipboard_history: ClipboardHistory::new(clipboard_cap),
            battery: BatteryStatus::query(),
            notch,
            services: None,
            ocr_pending: false,
            fullscreen_hidden: false,
            last_display_index: initial_display_index,
            last_caps_lock: query_caps_lock_on(),
            last_kb_layout: query_keyboard_layout_label(),
            last_volume_pct: None,
            mouse_inside: false,
            anim_timer_active: false,
            hover_poll_active: false,
            last_anim_instant: None,
            small_icon: create_app_hicon(16),
            big_icon: create_app_hicon(32),
        });
        let raw_state = Box::into_raw(state);

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name,
                w!("Luixiang"),
                WS_POPUP,
                x,
                y,
                init_w,
                init_h,
                None,
                None,
                HINSTANCE(hinstance.0),
                Some(raw_state as *const _),
            )?
        };

        unsafe {
            let state_ref = &*raw_state;
            if let Some(icon) = state_ref.small_icon {
                let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
            }
            if let Some(icon) = state_ref.big_icon {
                let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
            }
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }

        Ok(Self { hwnd })
    }

    pub fn run_message_loop(&self) {
        let _ = self.hwnd;
        let mut msg = MSG::default();
        unsafe {
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn active_pages(settings: &Settings) -> Vec<NotchPage> {
    enabled_pages(settings.widgets_enabled)
}

fn minimal_collapsed_active(settings: &Settings, modules: &AppModules) -> bool {
    settings.minimal_notch && !modules.music.playing
}

fn current_target_scale(settings: &Settings) -> f32 {
    let monitors = enumerate_monitors();
    let mon = resolve_target_monitor(&monitors, settings.display_index);
    settings.notch_scale(mon.height())
}

fn sync_notch_targets(state: &mut WindowState) {
    let scale = current_target_scale(&state.settings);
    let minimal = minimal_collapsed_active(&state.settings, &state.modules);
    let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
    state.notch.sync_layout_targets(lyrics_open, minimal, scale);
}

fn maybe_show_notification(
    state: &mut WindowState,
    app: impl Into<String>,
    title: impl Into<String>,
    body: impl Into<String>,
) -> bool {
    if !state.settings.notifications || state.fullscreen_hidden {
        return false;
    }
    let shown_body = if state.settings.notification_preview {
        body.into()
    } else {
        state
            .settings
            .app_lang()
            .tr("Preview hidden", "Vista previa oculta")
            .to_string()
    };
    state.notch.show_notification_popup(app, title, shown_body);
    true
}

fn present_notch(hwnd: HWND, state: &mut WindowState) -> (i32, i32, u32, u32) {
    let scale = state.notch.anim.current_scale.clamp(0.75, 1.75);
    let w_phys = (state.notch.anim.current_w * scale).round().max(1.0) as u32;
    let h_phys = (state.notch.anim.current_h * scale).round().max(1.0) as u32;
    let monitors = enumerate_monitors();
    let mon = resolve_target_monitor(&monitors, state.settings.display_index);
    let y_offset = if state.settings.notch_style == 1 { 8 } else { 0 };
    let x = mon.left + (mon.width() - w_phys as i32) / 2;
    let y = mon.top + y_offset;
    let clock = LocalClock::now();
    let motion = RenderMotion {
        dock_progress: state.notch.anim.dock_progress,
        page_offset_x: state.notch.anim.page_slide_offset_x(),
        page_progress: state.notch.anim.page_progress,
        content_alpha: state.notch.anim.content_alpha,
        popup_alpha: state.notch.anim.popup_alpha,
        pulse_phase: state.notch.anim.pulse_phase,
        mascot_phase: state.notch.anim.mascot_phase,
        scale,
    };
    let style = NotchVisualStyle::from(&state.settings);
    state.renderer.present_layered(
        hwnd,
        x,
        y,
        w_phys,
        h_phys,
        &state.notch.mode,
        state.notch.dock_open,
        motion,
        state.notch.anim.hovered,
        &state.modules,
        state.battery,
        clock,
        style,
    );
    (x, y, w_phys, h_phys)
}

fn sync_display_placement(hwnd: HWND, state: &mut WindowState) {
    state.last_display_index = state.settings.display_index;
    let monitors = enumerate_monitors();
    let mon = resolve_target_monitor(&monitors, state.settings.display_index);
    let should_hide = state.settings.hide_fullscreen
        && is_fullscreen_on_monitor(mon, &[hwnd])
        && !state.notch.is_open();
    state.fullscreen_hidden = should_hide;
    sync_notch_targets(state);
    let (x, y, w_phys, h_phys) = present_notch(hwnd, state);
    if should_hide {
        let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
    } else {
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w_phys as i32,
                h_phys as i32,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )
        };
    }
    ensure_anim_timer(hwnd, state);
}

fn point_in_rect_with_margin(
    px: i32,
    py: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    margin: i32,
) -> bool {
    px >= left.saturating_sub(margin)
        && px <= right.saturating_add(margin)
        && py >= top.saturating_sub(margin)
        && py <= bottom.saturating_add(margin)
}

fn cursor_inside_notch(hwnd: HWND) -> bool {
    let mut pt = POINT::default();
    let mut rc = RECT::default();
    let got_pt = unsafe { GetCursorPos(&mut pt) }.is_ok();
    let got_rc = unsafe { GetWindowRect(hwnd, &mut rc) }.is_ok();
    if !got_pt || !got_rc {
        return true;
    }
    point_in_rect_with_margin(pt.x, pt.y, rc.left, rc.top, rc.right, rc.bottom, 8)
}

fn sync_hover_poll_timer(hwnd: HWND, state: &mut WindowState) {
    // Win32 can drop WM_MOUSELEAVE when a layered window resizes or loses focus; poll while expanded.
    let needs_poll =
        state.notch.is_expanded() && !state.settings.open_click && !state.modules.todo.adding;
    if needs_poll && !state.hover_poll_active {
        unsafe { SetTimer(hwnd, TIMER_HOVER_POLL, 180, None) };
        state.hover_poll_active = true;
    } else if !needs_poll && state.hover_poll_active {
        let _ = unsafe { KillTimer(hwnd, TIMER_HOVER_POLL) };
        state.hover_poll_active = false;
    }
}

fn ensure_anim_timer(hwnd: HWND, state: &mut WindowState) {
    let mascot_active = matches!(state.notch.mode, NotchMode::IdleMascot);
    let needs_timer =
        state.notch.anim.is_animating() || state.modules.music.playing || mascot_active;
    if needs_timer && !state.anim_timer_active {
        state.last_anim_instant = Some(Instant::now());
        unsafe { SetTimer(hwnd, TIMER_ANIM, 16, None) };
        state.anim_timer_active = true;
    }
    sync_hover_poll_timer(hwnd, state);
    present_notch(hwnd, state);
}

fn save_settings(state: &WindowState) {
    if let Some(dir) = &state.data_path {
        let _ = state.settings.save_to(&dir.join("settings.txt"));
    }
}

fn save_water(state: &WindowState) {
    if let Some(dir) = &state.data_path {
        let _ = state.modules.water.save_to(&dir.join("water.txt"));
    }
}

fn save_todo(state: &WindowState) {
    if let Some(dir) = &state.data_path {
        let _ = state.modules.todo.save_to(&dir.join("todo.txt"));
    }
}

fn save_shelf(state: &WindowState) {
    if let Some(dir) = &state.data_path {
        let _ = state.modules.shelf.save_to(&dir.join("shelf.txt"));
    }
}

fn open_settings(hwnd: HWND, state: &mut WindowState, section: SettingsSection) {
    state.settings_window.open_or_focus(
        hwnd,
        section,
        &state.settings,
        &state.modules.water,
        &state.modules.services,
        state.data_path.clone(),
    );
}

fn apply_reloaded_settings(hwnd: HWND, state: &mut WindowState) {
    let prev_startup = state.settings.start_with_windows;
    if let Some(dir) = &state.data_path {
        if let Ok(loaded) = Settings::load_from(&dir.join("settings.txt")) {
            state.settings = loaded;
        }
        if let Ok(water) = WaterTracker::load_from(&dir.join("water.txt")) {
            state.modules.water = water;
        }
    }

    if state.settings.start_with_windows != prev_startup {
        let _ = set_start_with_windows(state.settings.start_with_windows);
    }

    if !state.modules.focus.running {
        state.modules.focus = FocusTimer::from_settings(
            state.settings.focus_minutes,
            state.settings.short_break_minutes,
            state.settings.long_break_minutes,
        );
    } else {
        state.modules.focus.focus_seconds = state.settings.focus_minutes.max(1) * 60;
        state.modules.focus.short_break_seconds = state.settings.short_break_minutes.max(1) * 60;
        state.modules.focus.long_break_seconds = state.settings.long_break_minutes.max(1) * 60;
    }

    state
        .modules
        .services
        .refresh_from_data_dir(state.data_path.as_deref());
    state
        .modules
        .services
        .set_lyrics_enabled(state.settings.lyrics);
    state.settings_window.sync_services(&state.modules.services);

    state
        .clipboard_monitor
        .set_enabled(hwnd, state.settings.clipboard_enabled || state.ocr_pending);
    state
        .clipboard_history
        .set_max_items(state.settings.clipboard_max.max(5) as usize);
    state
        .modules
        .shelf
        .sync_clipboard(state.clipboard_history.entries().iter().cloned());

    if !state.settings.lyrics && state.modules.music.lyrics_open {
        state.modules.music.lyrics_open = false;
    } else if state.settings.lyrics {
        maybe_request_lyrics(state);
    }

    if !state.settings.hide_fullscreen && state.fullscreen_hidden {
        state.fullscreen_hidden = false;
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
    }

    if !state.settings.mascot_enabled {
        let _ = state.notch.tick_idle_with_mascot(false);
    }

    let pages = active_pages(&state.settings);
    let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
    state.notch.ensure_valid_page(&pages, lyrics_open);
    if state.settings.display_index != state.last_display_index {
        sync_display_placement(hwnd, state);
    } else {
        sync_notch_targets(state);
        ensure_anim_timer(hwnd, state);
    }
}

fn send_service(state: &WindowState, cmd: ServiceCommand) {
    if let Some(bridge) = &state.services {
        bridge.send(cmd);
    }
}

fn maybe_request_lyrics(state: &WindowState) {
    if !state.settings.lyrics || !state.modules.music.lyrics.is_empty() {
        return;
    }
    if let Some(title) = state.modules.music.title.clone() {
        send_service(
            state,
            ServiceCommand::FetchLyrics {
                title,
                artist: state.modules.music.artist.clone(),
                duration_secs: state.modules.music.duration_secs,
            },
        );
    }
}

fn truncate_preview(text: &str, max_chars: usize) -> String {
    let single_line = text.replace(['\r', '\n'], " ");
    let trimmed = single_line.trim();
    if trimmed.chars().count() <= max_chars {
        trimmed.to_string()
    } else {
        let head: String = trimmed.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{head}…")
    }
}

fn handle_service_events(hwnd: HWND, state: &mut WindowState) {
    let events = match &state.services {
        Some(bridge) => bridge.drain_events(),
        None => return,
    };
    if events.is_empty() {
        return;
    }

    for event in events {
        match event {
            ServiceEvent::ServiceHealth {
                smtc_ready,
                ocr_ready,
                ..
            } => {
                state
                    .modules
                    .services
                    .update_local_health(smtc_ready, ocr_ready);
                state.settings_window.sync_services(&state.modules.services);
            }
            ServiceEvent::MediaUpdated(snap) => {
                let track_changed = state.modules.music.title != snap.title
                    || state.modules.music.artist != snap.artist;
                state.modules.music.apply_smtc_snapshot(&snap);
                sync_notch_targets(state);
                if track_changed {
                    maybe_request_lyrics(state);
                }
            }
            ServiceEvent::AudioUpdated(snap) => {
                if snap.available {
                    state.modules.music.muted = snap.muted;
                    if let Some(prev_vol) = state.last_volume_pct {
                        if prev_vol != snap.volume_percent
                            && state.settings.hud_volume
                            && !state.notch.is_expanded()
                        {
                            let title = if snap.muted {
                                "Audio Muted".to_string()
                            } else {
                                format!("Volume {}%", snap.volume_percent)
                            };
                            maybe_show_notification(
                                state,
                                "Audio",
                                title,
                                format!("Master output level · {}%", snap.volume_percent),
                            );
                        }
                    }
                    state.last_volume_pct = Some(snap.volume_percent);
                }
            }
            ServiceEvent::HeadsetConnected(headset) => {
                if state.settings.popup_bluetooth
                    && !state.notch.is_expanded()
                    && !state.fullscreen_hidden
                {
                    state
                        .notch
                        .show_headphones_popup(headset.name, headset.battery_percent);
                }
            }
            ServiceEvent::OcrCompleted(result) => match result {
                Ok(text) => {
                    let _ = write_clipboard_text(hwnd, &text);
                    state.clipboard_history.push(text.clone());
                    state
                        .modules
                        .shelf
                        .sync_clipboard(state.clipboard_history.entries().iter().cloned());
                    maybe_show_notification(
                        state,
                        "Smart OCR",
                        "Copied to clipboard",
                        truncate_preview(&text, 48),
                    );
                }
                Err(err) => {
                    maybe_show_notification(
                        state,
                        "Smart OCR",
                        "OCR failed",
                        truncate_preview(&err, 48),
                    );
                }
            },
            ServiceEvent::GeminiReplied(result) => {
                state.modules.ask.apply_result(result);
            }
            ServiceEvent::LyricsLoaded {
                title,
                artist,
                lines,
            } => {
                if state.modules.music.title.as_deref() == Some(title.as_str())
                    && state.modules.music.artist == artist
                {
                    state.modules.music.lyrics = lines;
                }
            }
            ServiceEvent::ExternalNotification { app, title, body } => {
                maybe_show_notification(state, app, title, body);
            }
        }
    }

    ensure_anim_timer(hwnd, state);
}

fn open_ask_luixiang(hwnd: HWND, state: &mut WindowState) {
    state.modules.todo.cancel_add();
    state
        .modules
        .services
        .refresh_from_data_dir(state.data_path.as_deref());
    state.notch.open_ask_luixiang();
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(hwnd);
    }
    ensure_anim_timer(hwnd, state);
}

fn submit_ask_luixiang(state: &mut WindowState) {
    if let Some(prompt) = state.modules.ask.submit_prompt() {
        send_service(state, ServiceCommand::AskGemini { prompt });
    }
}

fn dispatch_action(
    hwnd: HWND,
    state: &mut WindowState,
    action: UiAction,
    click_x: f32,
    action_rect: Option<RectF>,
) {
    let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
    let pages = active_pages(&state.settings);
    match action {
        UiAction::PrevPage => state.notch.prev_page_filtered(&pages, lyrics_open),
        UiAction::NextPage => state.notch.next_page_filtered(&pages, lyrics_open),
        UiAction::SelectPage(page) => {
            if pages.contains(&page) {
                state.notch.select_page_with_lyrics(page, lyrics_open);
            }
        }
        UiAction::OpenAskLuixiang => {
            open_ask_luixiang(hwnd, state);
            return;
        }
        UiAction::OpenSettings => {
            open_settings(hwnd, state, SettingsSection::General);
            return;
        }
        UiAction::AskSubmit => {
            submit_ask_luixiang(state);
        }
        UiAction::AskCopyAnswer => {
            if let Some(answer) = state.modules.ask.last_response.clone() {
                let _ = write_clipboard_text(hwnd, &answer);
            }
        }
        UiAction::AskClear => {
            state.modules.ask.clear();
        }
        UiAction::AskOpenSettings => {
            open_settings(hwnd, state, SettingsSection::AskLuixiang);
            return;
        }
        UiAction::DockHoverZone => {
            state.notch.set_dock_open(true);
            sync_notch_targets(state);
        }
        UiAction::MusicPlayPause => {
            state.modules.music.toggle_play();
            send_service(state, ServiceCommand::MediaTogglePlayPause);
            sync_notch_targets(state);
        }
        UiAction::MusicPrev => {
            state.modules.music.prev();
            send_service(state, ServiceCommand::MediaPrev);
        }
        UiAction::MusicNext => {
            state.modules.music.next();
            send_service(state, ServiceCommand::MediaNext);
        }
        UiAction::MusicLyrics => {
            if state.settings.lyrics {
                state.modules.music.toggle_lyrics();
                if state.modules.music.lyrics_open {
                    maybe_request_lyrics(state);
                }
                sync_notch_targets(state);
            }
        }
        UiAction::MusicVolume => {
            state.modules.music.toggle_mute();
            send_service(state, ServiceCommand::AudioToggleMute);
        }
        UiAction::MusicProgressBar => {
            if let Some(rect) = action_rect {
                let width = rect.width().max(1.0);
                let ratio = ((click_x - rect.left) / width).clamp(0.0, 1.0);
                let target_secs = state.modules.music.seek_ratio(ratio);
                send_service(state, ServiceCommand::MediaSeekSecs(target_secs));
            }
        }
        UiAction::MusicSeekLyric(idx) => {
            if state.modules.music.seek_to_lyric(idx) {
                send_service(
                    state,
                    ServiceCommand::MediaSeekSecs(state.modules.music.position_secs),
                );
            }
        }
        UiAction::PomodoroStartPause => state.modules.focus.toggle(),
        UiAction::PomodoroReset => state.modules.focus.reset(),
        UiAction::WaterDrink => {
            let prev_reached = state.modules.water.goal_ml > 0
                && state.modules.water.consumed_ml >= state.modules.water.goal_ml;
            let hour = LocalClock::now().hour;
            state.modules.water.add_drink_at_hour(250, hour);
            let now_reached = state.modules.water.goal_ml > 0
                && state.modules.water.consumed_ml >= state.modules.water.goal_ml;
            if !prev_reached && now_reached && state.settings.sound {
                play_chime();
            }
            save_water(state);
            state
                .settings_window
                .sync_external(&state.settings, &state.modules.water);
        }
        UiAction::WaterToggleBell => {
            state.modules.water.toggle_reminder();
            save_water(state);
            state
                .settings_window
                .sync_external(&state.settings, &state.modules.water);
        }
        UiAction::WaterSettings => {
            open_settings(hwnd, state, SettingsSection::Water);
            return;
        }
        UiAction::WaterToggleView => {
            state.modules.water.toggle_view_mode();
            save_water(state);
        }
        UiAction::ShelfClear => {
            state.modules.shelf.clear();
            save_shelf(state);
        }
        UiAction::ShelfOpenFile(idx) => {
            if let Some(path) = state.modules.shelf.files.get(idx) {
                let mut wide: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
                wide.push(0);
                unsafe {
                    ShellExecuteW(
                        hwnd,
                        w!("open"),
                        PCWSTR(wide.as_ptr()),
                        PCWSTR::null(),
                        PCWSTR::null(),
                        SW_SHOWNORMAL,
                    );
                }
            }
        }
        UiAction::ShelfSelectTab(tab) => {
            state.modules.shelf.set_tab(tab);
        }
        UiAction::ShelfCopyClipboard(idx) => {
            if let Some(text) = state.modules.shelf.clipboard_items.get(idx).cloned() {
                let _ = write_clipboard_text(hwnd, &text);
            }
        }
        UiAction::TodoAddToggle => {
            state.modules.todo.toggle_adding();
            if state.modules.todo.adding {
                unsafe {
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(hwnd);
                }
            }
        }
        UiAction::TodoEditToggle => {
            state.modules.todo.toggle_edit_mode();
        }
        UiAction::TodoToggleItem(idx) => {
            if state.modules.todo.toggle(idx) {
                save_todo(state);
            }
        }
        UiAction::TodoDeleteItem(idx) => {
            if state.modules.todo.remove(idx) {
                save_todo(state);
            }
        }
    }
    ensure_anim_timer(hwnd, state);
}

fn handle_drop_files(hwnd: HWND, state: &mut WindowState, hdrop: HDROP) {
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
    let mut added = false;
    for i in 0..count {
        let len = unsafe { DragQueryFileW(hdrop, i, None) };
        if len == 0 {
            continue;
        }
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = unsafe { DragQueryFileW(hdrop, i, Some(&mut buf)) };
        if copied > 0 {
            let path = PathBuf::from(String::from_utf16_lossy(&buf[..copied as usize]));
            state.modules.shelf.add_path(path);
            added = true;
        }
    }
    unsafe { DragFinish(hdrop) };
    if added {
        save_shelf(state);
        state.notch.select_page(NotchPage::Shelf);
        ensure_anim_timer(hwnd, state);
    }
}

fn loword_i16(lparam: LPARAM) -> f32 {
    (lparam.0 as i16) as f32
}

fn hiword_i16(lparam: LPARAM) -> f32 {
    ((lparam.0 >> 16) as i16) as f32
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_CREATE => {
            state.tray.add(hwnd);
            state.hotkeys.register_defaults(hwnd);
            state
                .clipboard_monitor
                .set_enabled(hwnd, state.settings.clipboard_enabled);
            DragAcceptFiles(hwnd, true);
            state.services = Some(ServiceBridge::spawn(hwnd, state.data_path.clone()));
            SetTimer(hwnd, TIMER_FOCUS_TICK, 1000, None);
            SetTimer(hwnd, TIMER_POWER_POLL, 2500, None);
            present_notch(hwnd, state);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if !state.mouse_inside {
                state.mouse_inside = true;
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                if !state.notch.is_open() && !state.settings.open_click {
                    let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
                    state.notch.expand_with_lyrics(lyrics_open);
                    sync_notch_targets(state);
                    ensure_anim_timer(hwnd, state);
                }
            }
            if state.notch.is_open() {
                let scale = state.notch.anim.current_scale.clamp(0.75, 1.75);
                let lx = loword_i16(lparam) / scale;
                let ly = hiword_i16(lparam) / scale;
                let w = state.notch.anim.current_w;
                let h = state.notch.anim.current_h;

                let prev_dock = state.notch.dock_open;
                let lyrics_split = matches!(
                    state.notch.mode,
                    NotchMode::Expanded {
                        page: NotchPage::Music
                    }
                ) && state.settings.lyrics
                    && state.modules.music.lyrics_open;

                if state.notch.is_expanded() && state.settings.page_icons && !lyrics_split {
                    if !state.notch.dock_open && dock_trigger_rect(w, h).contains(lx, ly) {
                        state.notch.set_dock_open(true);
                    } else if state.notch.dock_open && ly < h - 56.0 {
                        state.notch.set_dock_open(false);
                    }
                } else if state.notch.dock_open {
                    state.notch.set_dock_open(false);
                }

                let pages = active_pages(&state.settings);
                let regions = compute_hit_regions_with_options(
                    &state.notch.mode,
                    w,
                    h,
                    state.notch.dock_open,
                    &state.modules,
                    &pages,
                    state.settings.todo_ordered,
                );
                let hovered = hit_test(&regions, lx, ly);
                if prev_dock != state.notch.dock_open {
                    state.notch.anim.hovered = hovered;
                    sync_notch_targets(state);
                    ensure_anim_timer(hwnd, state);
                } else if hovered != state.notch.anim.hovered {
                    state.notch.anim.hovered = hovered;
                    present_notch(hwnd, state);
                }
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            state.mouse_inside = false;
            state.notch.anim.hovered = None;
            state.notch.set_dock_open(false);
            if state.notch.is_expanded()
                && !state.settings.open_click
                && !state.modules.todo.adding
            {
                state.notch.collapse();
                sync_notch_targets(state);
                ensure_anim_timer(hwnd, state);
            } else {
                sync_notch_targets(state);
                ensure_anim_timer(hwnd, state);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            if !state.notch.is_open() {
                let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
                state.notch.expand_with_lyrics(lyrics_open);
                sync_notch_targets(state);
                ensure_anim_timer(hwnd, state);
            } else {
                let scale = state.notch.anim.current_scale.clamp(0.75, 1.75);
                let lx = loword_i16(lparam) / scale;
                let ly = hiword_i16(lparam) / scale;
                let pages = active_pages(&state.settings);
                let regions = compute_hit_regions_with_options(
                    &state.notch.mode,
                    state.notch.anim.current_w,
                    state.notch.anim.current_h,
                    state.notch.dock_open,
                    &state.modules,
                    &pages,
                    state.settings.todo_ordered,
                );
                if let Some(action) = hit_test(&regions, lx, ly) {
                    let action_rect = region_for(&regions, action);
                    dispatch_action(hwnd, state, action, lx, action_rect);
                } else if state.notch.is_ask_luixiang() {
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if state.notch.is_open() {
                state.modules.todo.cancel_add();
                state.notch.collapse();
                sync_notch_targets(state);
                ensure_anim_timer(hwnd, state);
            } else {
                let monitors = enumerate_monitors();
                state.tray.show_context_menu(hwnd, &state.settings, &monitors);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if state.notch.is_expanded() {
                let delta = ((wparam.0 >> 16) as u16) as i16;
                let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
                let pages = active_pages(&state.settings);
                if delta > 0 {
                    state.notch.prev_page_filtered(&pages, lyrics_open);
                } else if delta < 0 {
                    state.notch.next_page_filtered(&pages, lyrics_open);
                }
                ensure_anim_timer(hwnd, state);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if state.notch.is_ask_luixiang() {
                if vk == VK_RETURN.0 {
                    submit_ask_luixiang(state);
                    present_notch(hwnd, state);
                } else if vk == VK_ESCAPE.0 {
                    state.notch.collapse();
                    sync_notch_targets(state);
                    ensure_anim_timer(hwnd, state);
                } else if vk == VK_BACK.0 {
                    state.modules.ask.pop_char();
                    present_notch(hwnd, state);
                }
            } else if state.modules.todo.adding {
                if vk == VK_RETURN.0 {
                    if state.modules.todo.commit_draft() {
                        save_todo(state);
                    }
                    present_notch(hwnd, state);
                } else if vk == VK_ESCAPE.0 {
                    state.modules.todo.cancel_add();
                    present_notch(hwnd, state);
                } else if vk == VK_BACK.0 {
                    state.modules.todo.pop_draft_char();
                    present_notch(hwnd, state);
                }
            } else if state.notch.is_expanded() {
                let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
                let pages = active_pages(&state.settings);
                if vk == VK_LEFT.0 {
                    state.notch.prev_page_filtered(&pages, lyrics_open);
                    ensure_anim_timer(hwnd, state);
                } else if vk == VK_RIGHT.0 {
                    state.notch.next_page_filtered(&pages, lyrics_open);
                    ensure_anim_timer(hwnd, state);
                } else if vk == VK_ESCAPE.0 {
                    state.notch.collapse();
                    sync_notch_targets(state);
                    ensure_anim_timer(hwnd, state);
                }
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if state.notch.is_ask_luixiang() {
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    if !ch.is_control() {
                        state.modules.ask.push_char(ch);
                        present_notch(hwnd, state);
                    }
                }
            } else if state.modules.todo.adding {
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    if !ch.is_control() {
                        state.modules.todo.push_draft_char(ch);
                        present_notch(hwnd, state);
                    }
                }
            }
            LRESULT(0)
        }
        WM_DROPFILES => {
            handle_drop_files(hwnd, state, HDROP(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_TIMER => {
            match wparam.0 {
                TIMER_ANIM => {
                    let now = Instant::now();
                    let dt = state
                        .last_anim_instant
                        .map(|prev| now.saturating_duration_since(prev).as_secs_f32())
                        .unwrap_or(0.016)
                        .clamp(0.004, 0.033);
                    state.last_anim_instant = Some(now);

                    let mascot_active = matches!(state.notch.mode, NotchMode::IdleMascot);
                    let still_running = state.notch.anim.step_with_motion(
                        dt,
                        state.settings.fast_animation,
                        state.modules.music.playing,
                        mascot_active,
                    );
                    present_notch(hwnd, state);
                    if !still_running {
                        let _ = KillTimer(hwnd, TIMER_ANIM);
                        state.anim_timer_active = false;
                        state.last_anim_instant = None;
                    }
                }
                TIMER_HOVER_POLL => {
                    if state.notch.is_expanded()
                        && !state.settings.open_click
                        && !state.modules.todo.adding
                    {
                        if !cursor_inside_notch(hwnd) {
                            state.mouse_inside = false;
                            state.notch.anim.hovered = None;
                            state.notch.set_dock_open(false);
                            state.notch.collapse();
                            sync_notch_targets(state);
                            ensure_anim_timer(hwnd, state);
                        }
                    } else {
                        sync_hover_poll_timer(hwnd, state);
                    }
                }
                TIMER_FOCUS_TICK => {
                    let mut popup_triggered = false;
                    if state.modules.focus.tick_second() {
                        if state.settings.sound {
                            play_chime();
                        }
                        if maybe_show_notification(
                            state,
                            "Pomodoro",
                            format!("{} complete", state.modules.focus.phase.label()),
                            "Focus session finished",
                        ) {
                            popup_triggered = true;
                        }
                    }
                    state.modules.music.tick_second();

                    let monitors = enumerate_monitors();
                    let target_mon = resolve_target_monitor(&monitors, state.settings.display_index);
                    let should_hide = state.settings.hide_fullscreen
                        && is_fullscreen_on_monitor(target_mon, &[hwnd])
                        && !state.notch.is_open();
                    if should_hide && !state.fullscreen_hidden {
                        state.fullscreen_hidden = true;
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    } else if !should_hide && state.fullscreen_hidden {
                        state.fullscreen_hidden = false;
                        let (x, y, w_phys, h_phys) = present_notch(hwnd, state);
                        let _ = SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            x,
                            y,
                            w_phys as i32,
                            h_phys as i32,
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                    }

                    let caps_now = query_caps_lock_on();
                    if caps_now != state.last_caps_lock {
                        state.last_caps_lock = caps_now;
                        if state.settings.hud_caps && !state.notch.is_expanded() {
                            let title = if caps_now {
                                "Caps Lock ON"
                            } else {
                                "Caps Lock OFF"
                            };
                            if maybe_show_notification(
                                state,
                                "Keyboard",
                                title,
                                "Caps Lock state changed",
                            ) {
                                popup_triggered = true;
                            }
                        }
                    }

                    let layout_now = query_keyboard_layout_label();
                    if layout_now != state.last_kb_layout {
                        state.last_kb_layout = layout_now.clone();
                        if state.settings.hud_language && !state.notch.is_expanded() {
                            if maybe_show_notification(
                                state,
                                "Keyboard",
                                format!("Layout · {layout_now}"),
                                "Input language switched",
                            ) {
                                popup_triggered = true;
                            }
                        }
                    }

                    let idle_changed = state
                        .notch
                        .tick_idle_with_mascot(state.settings.mascot_enabled);
                    if idle_changed {
                        sync_notch_targets(state);
                    }
                    if popup_triggered || idle_changed {
                        ensure_anim_timer(hwnd, state);
                    } else if !state.fullscreen_hidden {
                        present_notch(hwnd, state);
                    }
                }
                TIMER_POWER_POLL => {
                    let prev_ac = state.battery.ac_connected;
                    let latest = BatteryStatus::query();
                    state.battery = latest;
                    if latest.ac_connected != prev_ac
                        && state.settings.popup_battery
                        && !state.fullscreen_hidden
                    {
                        state
                            .notch
                            .show_charging_popup(latest.percent.unwrap_or(100), latest.ac_connected);
                        ensure_anim_timer(hwnd, state);
                    } else if !state.fullscreen_hidden {
                        present_notch(hwnd, state);
                    }
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLIPBOARDUPDATE => {
            if state.ocr_pending {
                if let Some(dib) = read_clipboard_dib_bytes(hwnd) {
                    state.ocr_pending = false;
                    state
                        .clipboard_monitor
                        .set_enabled(hwnd, state.settings.clipboard_enabled);
                    if let Some(bmp) = build_bmp_from_dib(&dib) {
                        send_service(state, ServiceCommand::RunOcrFromClipboardBmp(bmp));
                    } else if maybe_show_notification(
                        state,
                        "Smart OCR",
                        "OCR failed",
                        "Unsupported clipboard image format",
                    ) {
                        ensure_anim_timer(hwnd, state);
                    }
                    return LRESULT(0);
                }
            }
            if state.settings.clipboard_enabled {
                if let Some(text) = read_clipboard_text(hwnd) {
                    state.clipboard_history.push(text);
                    state
                        .modules
                        .shelf
                        .sync_clipboard(state.clipboard_history.entries().iter().cloned());
                    if !state.fullscreen_hidden {
                        present_notch(hwnd, state);
                    }
                }
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            match wparam.0 as i32 {
                HOTKEY_AI => {
                    open_ask_luixiang(hwnd, state);
                }
                HOTKEY_OCR => {
                    state.ocr_pending = true;
                    state.clipboard_monitor.set_enabled(hwnd, true);
                    ShellExecuteW(
                        hwnd,
                        w!("open"),
                        w!("ms-screenclip:"),
                        PCWSTR::null(),
                        PCWSTR::null(),
                        SW_SHOWNORMAL,
                    );
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_TRAYICON => {
            if lparam.0 as u32 == WM_RBUTTONUP {
                let monitors = enumerate_monitors();
                state.tray.show_context_menu(hwnd, &state.settings, &monitors);
            } else if lparam.0 as u32 == WM_LBUTTONDOWN {
                if state.notch.is_open() {
                    state.notch.collapse();
                } else {
                    let lyrics_open = state.settings.lyrics && state.modules.music.lyrics_open;
                    state.notch.expand_with_lyrics(lyrics_open);
                }
                sync_notch_targets(state);
                ensure_anim_timer(hwnd, state);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let cmd = wparam.0 & 0xFFFF;
            match cmd {
                CMD_SETTINGS => {
                    open_settings(hwnd, state, SettingsSection::General);
                }
                CMD_TOGGLE_STARTUP => {
                    state.settings.start_with_windows = !state.settings.start_with_windows;
                    let _ = set_start_with_windows(state.settings.start_with_windows);
                    save_settings(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                }
                CMD_TOGGLE_MASCOT => {
                    state.settings.mascot_enabled = !state.settings.mascot_enabled;
                    save_settings(state);
                    if !state.settings.mascot_enabled {
                        let _ = state.notch.tick_idle_with_mascot(false);
                    }
                    sync_notch_targets(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                    ensure_anim_timer(hwnd, state);
                }
                CMD_TOGGLE_MINIMAL => {
                    state.settings.minimal_notch = !state.settings.minimal_notch;
                    save_settings(state);
                    sync_notch_targets(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                    ensure_anim_timer(hwnd, state);
                }
                CMD_NOTCH_SIZE_BASE..=CMD_NOTCH_SIZE_LAST => {
                    state.settings.notch_size_index = (cmd - CMD_NOTCH_SIZE_BASE) as u32;
                    save_settings(state);
                    sync_notch_targets(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                    ensure_anim_timer(hwnd, state);
                }
                CMD_DISPLAY_MAIN => {
                    state.settings.display_index = -1;
                    save_settings(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                    sync_display_placement(hwnd, state);
                }
                CMD_DISPLAY_BASE..=CMD_DISPLAY_LAST => {
                    state.settings.display_index = (cmd - CMD_DISPLAY_BASE) as i32;
                    save_settings(state);
                    state
                        .settings_window
                        .sync_external(&state.settings, &state.modules.water);
                    sync_display_placement(hwnd, state);
                }
                CMD_ABOUT => {
                    open_settings(hwnd, state, SettingsSection::About);
                }
                CMD_EXIT => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            sync_display_placement(hwnd, state);
            LRESULT(0)
        }
        WM_APP_SETTINGS_CHANGED => {
            apply_reloaded_settings(hwnd, state);
            LRESULT(0)
        }
        WM_APP_SETTINGS_CLOSED => {
            state.settings_window.mark_closed();
            LRESULT(0)
        }
        WM_APP_SERVICE_EVENT => {
            handle_service_events(hwnd, state);
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Some(mut services) = state.services.take() {
                services.shutdown();
            }
            state.settings_window.close();
            let _ = KillTimer(hwnd, TIMER_FOCUS_TICK);
            let _ = KillTimer(hwnd, TIMER_POWER_POLL);
            if state.anim_timer_active {
                let _ = KillTimer(hwnd, TIMER_ANIM);
            }
            if state.hover_poll_active {
                let _ = KillTimer(hwnd, TIMER_HOVER_POLL);
            }
            state.hotkeys.unregister_all();
            state.tray.remove();
            if let Some(icon) = state.small_icon.take() {
                let _ = DestroyIcon(icon);
            }
            if let Some(icon) = state.big_icon.take() {
                let _ = DestroyIcon(icon);
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::point_in_rect_with_margin;

    #[test]
    fn point_in_rect_with_margin_handles_interior_margin_and_outside() {
        assert!(point_in_rect_with_margin(500, 50, 400, 0, 892, 186, 8));
        assert!(point_in_rect_with_margin(392, 194, 400, 0, 892, 186, 8));
        assert!(!point_in_rect_with_margin(391, 50, 400, 0, 892, 186, 8));
        assert!(!point_in_rect_with_margin(500, 195, 400, 0, 892, 186, 8));
    }
}
