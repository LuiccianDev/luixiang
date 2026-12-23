//! Windows 10/11 Native HWND Hooks, Dynamic Click-Through Engine, Global Hotkeys & Session Lock
//!
//! Guarantees:
//! - Transparent overlay spans the active monitor with `WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`
//!   and disables Windows 11 DWM border/corner rounding (`DWMWCP_DONOTROUND`, `DWMWA_COLOR_NONE`).
//! - Click-through (`set_ignore_cursor_events(true)`) is active everywhere outside reported interactive
//!   UI rects (`HitRect`), tracked natively via `GetCursorPos` so hovering back onto the Notch/Dock/SideNotch
//!   re-enables interaction in <= 16 ms without ever blocking desktop clicks.
//! - Dedicated hidden `HWND_MESSAGE` thread handles `RegisterHotKey` (7 quick actions) and
//!   `WM_WTSSESSION_CHANGE` (`WTS_SESSION_LOCK`) for instant approval auto-deny.

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::command_bus::{
    emit_prompt_resolved, is_clipboard_concealed, ApprovalCoordinator, AuditOutcome, CommandChannel,
    RuntimeEventSink,
};
use crate::hotkeys::{NotchQuickActionId, QuickActionShortcutMap};
use crate::storage::{unix_timestamp_ms, LocalDatabase};
use crate::vault::HelloUnlockLease;

/// Logical viewport-relative bounding rectangle (CSS / DIP pixels) of an interactive UI surface.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl HitRect {
    #[inline]
    pub fn contains_with_padding(&self, px: f64, py: f64, pad: f64) -> bool {
        if self.width <= 0.0 || self.height <= 0.0 {
            return false;
        }
        px >= (self.x - pad)
            && px <= (self.x + self.width + pad)
            && py >= (self.y - pad)
            && py <= (self.y + self.height + pad)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorEvaluation {
    pub should_capture: bool,
    pub top_notch_hovered: bool,
}

/// Shared click-through state updated by the frontend and polled by the native cursor tracker.
pub struct ClickThroughState {
    rects: Mutex<Vec<HitRect>>,
    top_rects: Mutex<Vec<HitRect>>,
    active_monitor: Mutex<Option<NativeMonitorInfo>>,
    compact_idle_strip: AtomicBool,
    full_capture: AtomicBool,
    has_client_rects: AtomicBool,
    main_window_revealed: AtomicBool,
    currently_fullscreen: AtomicBool,
    cursor_gaze_enabled: AtomicBool,
    version: AtomicU64,
    running: AtomicBool,
}

impl Default for ClickThroughState {
    fn default() -> Self {
        Self {
            rects: Mutex::new(Vec::new()),
            top_rects: Mutex::new(Vec::new()),
            active_monitor: Mutex::new(None),
            compact_idle_strip: AtomicBool::new(false),
            full_capture: AtomicBool::new(false),
            has_client_rects: AtomicBool::new(false),
            main_window_revealed: AtomicBool::new(false),
            currently_fullscreen: AtomicBool::new(false),
            cursor_gaze_enabled: AtomicBool::new(false),
            version: AtomicU64::new(1),
            running: AtomicBool::new(true),
        }
    }
}

impl ClickThroughState {
    pub fn set_active_monitor(&self, monitor: NativeMonitorInfo) {
        if let Ok(mut guard) = self.active_monitor.lock() {
            *guard = Some(monitor);
        }
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub fn active_monitor(&self) -> Option<NativeMonitorInfo> {
        self.active_monitor.lock().ok().and_then(|g| g.clone())
    }

    pub fn set_compact_idle_strip(&self, compact: bool) {
        self.compact_idle_strip.store(compact, Ordering::Release);
    }

    pub fn is_compact_idle_strip(&self) -> bool {
        self.compact_idle_strip.load(Ordering::Acquire)
    }

    pub fn set_cursor_gaze_enabled(&self, enabled: bool) {
        self.cursor_gaze_enabled.store(enabled, Ordering::Release);
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub fn is_cursor_gaze_enabled(&self) -> bool {
        self.cursor_gaze_enabled.load(Ordering::Acquire)
    }

    pub fn set_currently_fullscreen(&self, fullscreen: bool) {
        self.currently_fullscreen.store(fullscreen, Ordering::Release);
    }

    pub fn is_currently_fullscreen(&self) -> bool {
        self.currently_fullscreen.load(Ordering::Acquire)
    }

    pub fn is_main_window_revealed(&self) -> bool {
        self.main_window_revealed.load(Ordering::Acquire)
    }

    /// Marks the main overlay window as ready for display after first frontend frame.
    /// Returns `true` only when transitioning from unrevealed -> revealed AND not currently hidden behind fullscreen.
    pub fn mark_main_window_revealed(&self, fullscreen_now: bool) -> bool {
        if fullscreen_now {
            self.currently_fullscreen.store(true, Ordering::Release);
        }
        let was_revealed = self.main_window_revealed.swap(true, Ordering::AcqRel);
        !was_revealed && !fullscreen_now
    }

    pub fn update_regions(&self, rects: Vec<HitRect>, full_capture: bool) {
        let inferred_top: Vec<HitRect> = rects
            .iter()
            .filter(|r| r.y <= 140.0)
            .copied()
            .collect();
        self.update_regions_with_top(rects, inferred_top, full_capture);
    }

    pub fn update_regions_with_top(
        &self,
        rects: Vec<HitRect>,
        top_rects: Vec<HitRect>,
        full_capture: bool,
    ) {
        if let Ok(mut guard) = self.rects.lock() {
            *guard = rects;
        }
        if let Ok(mut top_guard) = self.top_rects.lock() {
            *top_guard = top_rects;
        }
        self.full_capture.store(full_capture, Ordering::Release);
        self.has_client_rects.store(true, Ordering::Release);
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub fn set_full_capture(&self, full_capture: bool) {
        self.full_capture.store(full_capture, Ordering::Release);
        self.version.fetch_add(1, Ordering::AcqRel);
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::Release);
    }

    pub fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    #[inline]
    fn fallback_strip_hit(lx: f64, ly: f64, viewport_w_dip: f64) -> bool {
        let strip_w = 240.0_f64.min(viewport_w_dip.max(240.0));
        let left = (viewport_w_dip - strip_w) * 0.5;
        lx >= left - 4.0 && lx <= left + strip_w + 4.0 && ly >= -2.0 && ly <= 44.0
    }

    pub fn evaluate_cursor(&self, lx: f64, ly: f64, viewport_w_dip: f64) -> CursorEvaluation {
        if self.full_capture.load(Ordering::Acquire) {
            return CursorEvaluation {
                should_capture: true,
                top_notch_hovered: false,
            };
        }

        // Before React mounts or if a transition transiently leaves no reported rects, keep the
        // small centered top notch strip interactive so hover is never locked out.
        let rects_guard = self.rects.lock().ok();
        let has_reported = self.has_client_rects.load(Ordering::Acquire);
        let rects_empty = rects_guard.as_ref().is_none_or(|g| g.is_empty());

        if !has_reported || rects_empty {
            let strip_hit = Self::fallback_strip_hit(lx, ly, viewport_w_dip);
            return CursorEvaluation {
                should_capture: strip_hit,
                top_notch_hovered: strip_hit,
            };
        }

        let should_capture = rects_guard
            .as_ref()
            .is_some_and(|g| g.iter().any(|r| r.contains_with_padding(lx, ly, 4.0)));
        drop(rects_guard);

        let top_notch_hovered = if let Ok(top_guard) = self.top_rects.lock() {
            if top_guard.is_empty() {
                Self::fallback_strip_hit(lx, ly, viewport_w_dip)
            } else {
                top_guard
                    .iter()
                    .any(|r| r.contains_with_padding(lx, ly, 2.0))
            }
        } else {
            false
        };

        CursorEvaluation {
            should_capture,
            top_notch_hovered,
        }
    }

    pub fn should_capture_cursor(&self, lx: f64, ly: f64, viewport_w_dip: f64) -> bool {
        self.evaluate_cursor(lx, ly, viewport_w_dip).should_capture
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeMonitorInfo {
    pub index: usize,
    pub id: String,
    pub name: String,
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub is_primary: bool,
    pub scale_factor: f64,
}

impl NativeMonitorInfo {
    pub fn right(&self) -> i32 {
        self.left.saturating_add(self.width)
    }

    pub fn bottom(&self) -> i32 {
        self.top.saturating_add(self.height)
    }

    pub fn resolution_label(&self) -> String {
        format!("{} × {}", self.width, self.height)
    }
}

#[cfg(windows)]
pub fn enumerate_windows_monitors() -> Vec<NativeMonitorInfo> {
    use std::mem::size_of;
    use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
    };
    use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, MONITORINFOF_PRIMARY, SM_CXSCREEN, SM_CYSCREEN,
    };

    unsafe extern "system" fn enum_monitor_proc(
        hmonitor: HMONITOR,
        _hdc: HDC,
        _clip: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<NativeMonitorInfo>);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmonitor, &mut info).as_bool() {
            let rc = info.rcMonitor;
            let mut dpi_x: u32 = 96;
            let mut dpi_y: u32 = 96;
            let scale_factor = if GetDpiForMonitor(
                hmonitor,
                MDT_EFFECTIVE_DPI,
                &mut dpi_x,
                &mut dpi_y,
            )
            .is_ok()
            {
                (dpi_x.max(96) as f64) / 96.0
            } else {
                1.0
            };
            list.push(NativeMonitorInfo {
                index: 0,
                id: String::new(),
                name: String::new(),
                left: rc.left,
                top: rc.top,
                width: (rc.right - rc.left).max(1),
                height: (rc.bottom - rc.top).max(1),
                is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
                scale_factor,
            });
        }
        BOOL(1)
    }

    let mut monitors: Vec<NativeMonitorInfo> = Vec::new();
    let ptr = &mut monitors as *mut Vec<NativeMonitorInfo>;
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(enum_monitor_proc),
            LPARAM(ptr as isize),
        );
    }

    if monitors.is_empty() {
        let w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(800);
        let h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(600);
        monitors.push(NativeMonitorInfo {
            index: 0,
            id: "display-1".to_string(),
            name: "Pantalla 1".to_string(),
            left: 0,
            top: 0,
            width: w,
            height: h,
            is_primary: true,
            scale_factor: 1.0,
        });
        return monitors;
    }

    sort_and_label_monitors(&mut monitors);
    monitors
}

#[cfg(not(windows))]
pub fn enumerate_windows_monitors() -> Vec<NativeMonitorInfo> {
    vec![NativeMonitorInfo {
        index: 0,
        id: "display-1".to_string(),
        name: "Pantalla 1".to_string(),
        left: 0,
        top: 0,
        width: 1920,
        height: 1080,
        is_primary: true,
        scale_factor: 1.0,
    }]
}

pub fn sort_and_label_monitors(monitors: &mut [NativeMonitorInfo]) {
    monitors.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.left.cmp(&b.left))
            .then_with(|| a.top.cmp(&b.top))
    });
    for (idx, mon) in monitors.iter_mut().enumerate() {
        mon.index = idx;
        mon.id = format!("display-{}", idx + 1);
        mon.name = format!("Pantalla {}", idx + 1);
    }
}

pub fn resolve_target_monitor(
    monitors: &[NativeMonitorInfo],
    display_index: i32,
) -> NativeMonitorInfo {
    if display_index >= 0 {
        if let Some(mon) = monitors.get(display_index as usize) {
            return mon.clone();
        }
    }
    monitors
        .iter()
        .find(|m| m.is_primary)
        .or_else(|| monitors.first())
        .cloned()
        .unwrap_or(NativeMonitorInfo {
            index: 0,
            id: "display-1".to_string(),
            name: "Pantalla 1".to_string(),
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
            scale_factor: 1.0,
        })
}

pub fn rect_covers_monitor_bounds(
    fg_left: i32,
    fg_top: i32,
    fg_right: i32,
    fg_bottom: i32,
    mon: &NativeMonitorInfo,
) -> bool {
    fg_left <= mon.left
        && fg_top <= mon.top
        && fg_right >= mon.right()
        && fg_bottom >= mon.bottom()
}

fn is_ignored_fullscreen_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
    )
}

fn is_titled_window_style(style: u32) -> bool {
    const WS_CAPTION_U32: u32 = 0x00C0_0000;
    (style & WS_CAPTION_U32) != 0
}

#[cfg(windows)]
pub fn is_fullscreen_on_monitor(
    mon: &NativeMonitorInfo,
    ignore_hwnd_raw: isize,
) -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, IsIconic,
        IsWindowVisible, GWL_STYLE,
    };

    let fg = unsafe { GetForegroundWindow() };
    if fg.0.is_null() || (fg.0 as isize) == ignore_hwnd_raw {
        return false;
    }
    if !unsafe { IsWindowVisible(fg) }.as_bool() || unsafe { IsIconic(fg) }.as_bool() {
        return false;
    }
    // Normal titled maximized windows (e.g. Chrome/IDE) must not hide the notch.
    let style = unsafe { GetWindowLongW(fg, GWL_STYLE) } as u32;
    if is_titled_window_style(style) {
        return false;
    }
    let mut class_buf = [0u16; 128];
    let class_len = unsafe { GetClassNameW(fg, &mut class_buf) };
    if class_len > 0 {
        let class_name = String::from_utf16_lossy(&class_buf[..class_len as usize]);
        if is_ignored_fullscreen_class(&class_name) {
            return false;
        }
    }
    let mut fg_rect = RECT::default();
    if unsafe { GetWindowRect(fg, &mut fg_rect) }.is_err() {
        return false;
    }
    rect_covers_monitor_bounds(
        fg_rect.left,
        fg_rect.top,
        fg_rect.right,
        fg_rect.bottom,
        mon,
    )
}

#[cfg(not(windows))]
pub fn is_fullscreen_on_monitor(_mon: &NativeMonitorInfo, _ignore_hwnd_raw: isize) -> bool {
    false
}

/// Applies Win32 non-intrusive topmost overlay styles (`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST`)
/// and disables Windows 11 DWM border/corner rounding without resizing the HWND.
#[cfg(windows)]
pub fn apply_notch_overlay_chrome_styles(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_DONOTROUND,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);

    // SAFETY: `hwnd` is the live Tauri main window handle on Windows.
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let desired_ex = ex_style
            | (WS_EX_TOOLWINDOW.0 as isize)
            | (WS_EX_NOACTIVATE.0 as isize)
            | (WS_EX_TOPMOST.0 as isize);
        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired_ex);

        // Disable Windows 11 automatic window rounding & hairline DWM border on overlay
        let corner_pref = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const _ as *const std::ffi::c_void,
            std::mem::size_of_val(&corner_pref) as u32,
        );
        let border_none: u32 = 0xFFFF_FFFE; // DWMWA_COLOR_NONE
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_none as *const _ as *const std::ffi::c_void,
            std::mem::size_of_val(&border_none) as u32,
        );

        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_notch_overlay_chrome_styles(_hwnd_raw: isize) {}

/// Applies Win32 non-intrusive topmost overlay styles and positions the overlay on `target_monitor`.
#[cfg(windows)]
pub fn apply_notch_overlay_window_styles(
    hwnd_raw: isize,
    target_monitor: Option<&NativeMonitorInfo>,
) {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    };

    apply_notch_overlay_chrome_styles(hwnd_raw);

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);

    // SAFETY: `hwnd` is the live Tauri main window handle on Windows.
    unsafe {
        if let Some(mon) = target_monitor {
            apply_notch_monitor_placement(hwnd_raw, mon);
            return;
        }

        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT::default(),
            rcWork: RECT::default(),
            dwFlags: 0,
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let x = info.rcMonitor.left;
            let y = info.rcMonitor.top;
            let w = (info.rcMonitor.right - info.rcMonitor.left).max(800);
            let h = (info.rcMonitor.bottom - info.rcMonitor.top).max(600);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn apply_notch_overlay_window_styles(
    _hwnd_raw: isize,
    _target_monitor: Option<&NativeMonitorInfo>,
) {
}

#[cfg(windows)]
pub fn apply_notch_monitor_placement(hwnd_raw: isize, monitor: &NativeMonitorInfo) {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let x = monitor.left;
    let y = monitor.top;
    let w = monitor.width.max(800);
    let h = monitor.height.max(600);

    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        // Re-apply once if moving across monitors with differing DPI adjusted the frame size.
        let mut actual = RECT::default();
        if GetWindowRect(hwnd, &mut actual).is_ok()
            && (actual.left != x
                || actual.top != y
                || (actual.right - actual.left) != w
                || (actual.bottom - actual.top) != h)
        {
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn apply_notch_monitor_placement(_hwnd_raw: isize, _monitor: &NativeMonitorInfo) {}

pub const COMPACT_IDLE_STRIP_HEIGHT_DIP: f64 = 112.0;

/// Computes physical `(x, y, width, height)` bounds for the compact top strip on `monitor`.
pub fn compute_compact_top_strip_bounds(monitor: &NativeMonitorInfo) -> (i32, i32, i32, i32) {
    let x = monitor.left;
    let y = monitor.top;
    let w = monitor.width.max(800);
    let scale = if monitor.scale_factor.is_finite() && monitor.scale_factor >= 1.0 {
        monitor.scale_factor
    } else {
        1.0
    };
    let h = ((COMPACT_IDLE_STRIP_HEIGHT_DIP * scale).round() as i32)
        .max(64)
        .min(monitor.height.max(64));
    (x, y, w, h)
}

/// Shrinks or restores the `main` overlay HWND between a compact top strip (when `SideNotch`
/// and overlays are idle) and full-monitor bounds, trimming DWM/WebView2 swapchain memory.
#[cfg(windows)]
pub fn apply_notch_compact_top_strip(
    hwnd_raw: isize,
    monitor: &NativeMonitorInfo,
    compact: bool,
) {
    if !compact {
        apply_notch_monitor_placement(hwnd_raw, monitor);
        return;
    }

    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let (x, y, w, h) = compute_compact_top_strip_bounds(monitor);

    unsafe {
        let mut actual = RECT::default();
        if GetWindowRect(hwnd, &mut actual).is_ok()
            && actual.left == x
            && actual.top == y
            && (actual.right - actual.left) == w
            && (actual.bottom - actual.top) == h
        {
            return;
        }
        let _ = SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE);
    }
}

#[cfg(not(windows))]
pub fn apply_notch_compact_top_strip(
    _hwnd_raw: isize,
    _monitor: &NativeMonitorInfo,
    _compact: bool,
) {
}

/// Ensures `WS_EX_TOOLWINDOW` stays set after Tao style updates so the overlay never appears in Alt+Tab.
#[cfg(windows)]
pub fn ensure_toolwindow_ex_style(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is the live Tauri window handle.
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let desired = ex_style | (WS_EX_TOOLWINDOW.0 as isize);
        if desired != ex_style {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired);
        }
    }
}

#[cfg(not(windows))]
pub fn ensure_toolwindow_ex_style(_hwnd_raw: isize) {}

/// Applies Windows 11 rounded corners and dark DWM frame to the standalone Settings window.
#[cfg(windows)]
pub fn apply_settings_window_styles(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    unsafe {
        let dark: u32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const std::ffi::c_void,
            std::mem::size_of_val(&dark) as u32,
        );
        let corner_pref = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner_pref as *const _ as *const std::ffi::c_void,
            std::mem::size_of_val(&corner_pref) as u32,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_settings_window_styles(_hwnd_raw: isize) {}

/// Toggles `WS_EX_NOACTIVATE` so passive Notch clicks never steal focus while text-input views
/// (`Ask AI`, `Todo`, `ClipboardStrip`, `SettingsModal`) can accept keyboard input seamlessly.
#[cfg(windows)]
pub fn set_hwnd_focusable(hwnd_raw: isize, focusable: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetWindowLongPtrW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos,
        GWL_EXSTYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    // SAFETY: `hwnd` is the live Tauri window handle.
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let base_ex = ex_style | (WS_EX_TOOLWINDOW.0 as isize);
        let next_ex = if focusable {
            base_ex & !(WS_EX_NOACTIVATE.0 as isize)
        } else {
            base_ex | (WS_EX_NOACTIVATE.0 as isize)
        };
        if next_ex != ex_style {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_ex);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        if focusable {
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
pub fn set_hwnd_focusable(_hwnd_raw: isize, _focusable: bool) {}

/// Resolves effective DPI scale factor preferring the active monitor's `scale_factor`.
#[inline]
pub fn effective_monitor_dpi_scale(monitor: Option<&NativeMonitorInfo>, hwnd_dpi: u32) -> f64 {
    if let Some(m) = monitor {
        if m.scale_factor.is_finite() && m.scale_factor >= 1.0 {
            return m.scale_factor;
        }
    }
    if hwnd_dpi >= 96 {
        (hwnd_dpi as f64) / 96.0
    } else {
        1.0
    }
}

/// Ensures the parent HWND keeps overlay ExStyles (`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST`).
#[cfg(windows)]
fn enforce_non_intrusive_overlay_ex_style(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST,
    };

    if hwnd_raw == 0 {
        return;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let desired = ex_style
            | (WS_EX_TOOLWINDOW.0 as isize)
            | (WS_EX_NOACTIVATE.0 as isize)
            | (WS_EX_TOPMOST.0 as isize);
        if desired != ex_style {
            let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, desired);
        }
    }
}

/// Ensures direct child container HWNDs (such as wry's WebView2 host) are visible and fill parent client rect.
#[cfg(windows)]
unsafe fn sync_child_container_hwnds(parent_hwnd_raw: isize, client_w: i32, client_h: i32) {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumChildWindows, GetParent, GetWindowRect, IsWindowVisible, SetWindowPos, ShowWindow,
        SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOWNOACTIVATE,
    };

    struct ChildSyncCtx {
        parent_raw: isize,
        client_w: i32,
        client_h: i32,
    }

    unsafe extern "system" fn sync_child_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &*(lparam.0 as *const ChildSyncCtx);
        if GetParent(hwnd).map(|p| p.0 as isize).unwrap_or(0) == ctx.parent_raw {
            if !IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() {
                let cw = rc.right - rc.left;
                let ch = rc.bottom - rc.top;
                if cw <= 0 || ch <= 0 {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        0,
                        0,
                        ctx.client_w.max(1),
                        ctx.client_h.max(1),
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
        BOOL(1)
    }

    if parent_hwnd_raw == 0 || client_w <= 0 || client_h <= 0 {
        return;
    }
    let ctx = ChildSyncCtx {
        parent_raw: parent_hwnd_raw,
        client_w,
        client_h,
    };
    let parent_hwnd = HWND(parent_hwnd_raw as *mut std::ffi::c_void);
    let _ = EnumChildWindows(parent_hwnd, Some(sync_child_proc), LPARAM(&ctx as *const _ as isize));
}

/// Monotonic visibility epoch guarding rapid fullscreen enter/exit transitions so a delayed
/// `ICoreWebView2_3::TrySuspend` completion callback never leaves a visible overlay suspended.
pub struct WebViewVisibilityEpoch {
    generation: AtomicU64,
    desired_visible: AtomicBool,
}

impl WebViewVisibilityEpoch {
    pub const fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
            desired_visible: AtomicBool::new(false),
        }
    }

    pub fn begin_hide(&self) -> u64 {
        self.desired_visible.store(false, Ordering::Release);
        self.generation.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn begin_show(&self) -> u64 {
        self.desired_visible.store(true, Ordering::Release);
        self.generation.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn is_stale(&self, token: u64) -> bool {
        self.generation.load(Ordering::Acquire) != token
    }

    pub fn should_recover_after_suspend(&self, hide_token: u64) -> bool {
        self.is_stale(hide_token) && self.desired_visible.load(Ordering::Acquire)
    }
}

#[cfg(windows)]
static WEBVIEW_VISIBILITY_EPOCH: WebViewVisibilityEpoch = WebViewVisibilityEpoch::new();

/// Shows the `main` overlay window and activates WebView2 (`Resume`, `SetMemoryUsageTargetLevel(NORMAL)`,
/// `ShowWindow`, `SetIsVisible(true)`, `Bounds` sync) on the main thread without stealing focus
/// (`WS_EX_NOACTIVATE`) and without holding locks.
#[cfg(windows)]
pub fn show_overlay_window_noactivate(app: &AppHandle, hwnd_raw: isize, _source: &str) {
    let show_gen = WEBVIEW_VISIBILITY_EPOCH.begin_show();
    if let Some(win) = app.get_webview_window("main") {
        let win_for_ui = win.clone();
        let _ = app.run_on_main_thread(move || {
            if WEBVIEW_VISIBILITY_EPOCH.is_stale(show_gen) {
                return;
            }

            use webview2_com::Microsoft::Web::WebView2::Win32::{
                ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            };
            use windows::Win32::Foundation::{HWND, RECT};
            use windows::Win32::UI::WindowsAndMessaging::{
                GetClientRect, SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_FRAMECHANGED,
                SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_SHOWNOACTIVATE,
            };
            use windows_core::Interface;

            let actual_hwnd_raw = if hwnd_raw != 0 {
                hwnd_raw
            } else {
                win_for_ui.hwnd().map(|h| h.0 as isize).unwrap_or(0)
            };

            enforce_non_intrusive_overlay_ex_style(actual_hwnd_raw);
            let _ = win_for_ui.show();

            let wv_res = win_for_ui.with_webview(move |wv| {
                if WEBVIEW_VISIBILITY_EPOCH.is_stale(show_gen) {
                    return;
                }

                enforce_non_intrusive_overlay_ex_style(actual_hwnd_raw);
                let target_hwnd = HWND(actual_hwnd_raw as *mut std::ffi::c_void);

                let mut client_rect = RECT::default();

                unsafe {
                    let _ = ShowWindow(target_hwnd, SW_SHOWNOACTIVATE);
                    let _ = SetWindowPos(
                        target_hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
                    );
                    let _ = GetClientRect(target_hwnd, &mut client_rect);
                }

                let client_w = client_rect.right - client_rect.left;
                let client_h = client_rect.bottom - client_rect.top;
                unsafe {
                    sync_child_container_hwnds(actual_hwnd_raw, client_w, client_h);
                }

                let controller = wv.controller();
                unsafe {
                    if let Ok(core_webview) = controller.CoreWebView2() {
                        if let Ok(webview3) = core_webview.cast::<ICoreWebView2_3>() {
                            let _ = webview3.Resume();
                        }
                        if let Ok(webview19) = core_webview.cast::<ICoreWebView2_19>() {
                            let _ = webview19.SetMemoryUsageTargetLevel(
                                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
                            );
                        }
                    }

                    let mut host_hwnd = std::mem::zeroed();
                    if controller.ParentWindow(&mut host_hwnd).is_ok() {
                        let host_raw = host_hwnd.0 as isize;
                        if host_raw != 0 {
                            let host_win32 = HWND(host_raw as *mut std::ffi::c_void);
                            let _ = ShowWindow(host_win32, SW_SHOWNOACTIVATE);
                        }
                    }

                    let mut wv2_bounds = std::mem::zeroed();
                    let _ = controller.Bounds(&mut wv2_bounds);
                    let bw = wv2_bounds.right - wv2_bounds.left;
                    let bh = wv2_bounds.bottom - wv2_bounds.top;
                    if (bw <= 0 || bh <= 0) && client_w > 0 && client_h > 0 {
                        wv2_bounds.left = 0;
                        wv2_bounds.top = 0;
                        wv2_bounds.right = client_w;
                        wv2_bounds.bottom = client_h;
                        let _ = controller.SetBounds(wv2_bounds);
                    }

                    let _ = controller.SetIsVisible(true);
                    let _ = controller.NotifyParentWindowPositionChanged();
                }
            });

            if wv_res.is_err() && actual_hwnd_raw != 0 {
                let target_hwnd = HWND(actual_hwnd_raw as *mut std::ffi::c_void);
                unsafe {
                    let _ = ShowWindow(target_hwnd, SW_SHOWNOACTIVATE);
                    let _ = SetWindowPos(
                        target_hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
                    );
                }
            }
        });
    }
}

/// Symmetrically hides the `main` overlay window, drops WebView2 memory target to `LOW`,
/// and suspends the renderer (`TrySuspend`) on fullscreen transition.
#[cfg(windows)]
fn hide_overlay_window_for_fullscreen(app: &AppHandle, hwnd_raw: isize) {
    let hide_gen = WEBVIEW_VISIBILITY_EPOCH.begin_hide();
    if let Some(win) = app.get_webview_window("main") {
        let win_for_ui = win.clone();
        let _ = app.run_on_main_thread(move || {
            if WEBVIEW_VISIBILITY_EPOCH.is_stale(hide_gen) {
                return;
            }

            use webview2_com::Microsoft::Web::WebView2::Win32::{
                ICoreWebView2_19, ICoreWebView2_3, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            };
            use webview2_com::TrySuspendCompletedHandler;
            use windows_core::Interface;

            let _ = win_for_ui.with_webview(move |wv| unsafe {
                if WEBVIEW_VISIBILITY_EPOCH.is_stale(hide_gen) {
                    return;
                }

                let controller = wv.controller();
                let _ = controller.SetIsVisible(false);

                if let Ok(core_webview) = controller.CoreWebView2() {
                    if let Ok(webview19) = core_webview.cast::<ICoreWebView2_19>() {
                        let _ = webview19.SetMemoryUsageTargetLevel(
                            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                        );
                    }
                    if let Ok(webview3) = core_webview.cast::<ICoreWebView2_3>() {
                        let wv3_for_cb = webview3.clone();
                        let ctrl_for_cb = controller.clone();
                        let handler = TrySuspendCompletedHandler::create(Box::new(
                            move |_err, is_successful| {
                                if is_successful
                                    && WEBVIEW_VISIBILITY_EPOCH
                                        .should_recover_after_suspend(hide_gen)
                                {
                                    let _ = wv3_for_cb.Resume();
                                    if let Ok(wv19) = wv3_for_cb.cast::<ICoreWebView2_19>() {
                                        let _ = wv19.SetMemoryUsageTargetLevel(
                                            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
                                        );
                                    }
                                    let _ = ctrl_for_cb.SetIsVisible(true);
                                }
                                Ok(())
                            },
                        ));
                        let _ = webview3.TrySuspend(&handler);
                    }
                }
            });
            let _ = win_for_ui.hide();
        });
    } else if hwnd_raw != 0 {
        let _ = app.run_on_main_thread(move || {
            if WEBVIEW_VISIBILITY_EPOCH.is_stale(hide_gen) {
                return;
            }
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            let target_hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
            unsafe {
                let _ = ShowWindow(target_hwnd, SW_HIDE);
            }
        });
    }
}

#[cfg(not(windows))]
pub fn show_overlay_window_noactivate(_app: &AppHandle, _hwnd_raw: isize, _source: &str) {}

#[cfg(not(windows))]
fn hide_overlay_window_for_fullscreen(_app: &AppHandle, _hwnd_raw: isize) {}

#[cfg(any(windows, test))]
const TAURI_TRUSTED_MEDIA_ORIGINS: &[&str] = &[
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
];

#[cfg(any(windows, test))]
const DEV_LOOPBACK_MEDIA_ORIGINS: &[&str] = &[
    "http://localhost:3000",
    "http://127.0.0.1:3000",
];

#[cfg(any(windows, test))]
fn fallback_trusted_media_origins(allow_dev_localhost: bool) -> Vec<&'static str> {
    let mut origins = TAURI_TRUSTED_MEDIA_ORIGINS.to_vec();
    if allow_dev_localhost {
        origins.extend_from_slice(DEV_LOOPBACK_MEDIA_ORIGINS);
    }
    origins
}

#[cfg(any(windows, test))]
fn stale_media_origins_to_reset(allow_dev_localhost: bool) -> &'static [&'static str] {
    if allow_dev_localhost {
        &[]
    } else {
        DEV_LOOPBACK_MEDIA_ORIGINS
    }
}

fn extract_trusted_local_media_origin_with_policy(
    uri: &str,
    allow_dev_localhost: bool,
) -> Option<String> {
    let trimmed = uri.trim();
    let (scheme_raw, rest) = trimmed.split_once("://")?;
    let scheme = scheme_raw.to_ascii_lowercase();
    if !matches!(scheme.as_str(), "http" | "https" | "tauri") {
        return None;
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }

    let (host_raw, port_opt) = match authority.split_once(':') {
        Some((h, p)) => {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (h, Some(p))
        }
        None => (authority, None),
    };

    let host = host_raw.to_ascii_lowercase();
    let allowed = match (scheme.as_str(), host.as_str(), port_opt) {
        ("http" | "https", "tauri.localhost", None) => true,
        ("tauri", "localhost", None) => true,
        ("http", "localhost" | "127.0.0.1", Some("3000")) => allow_dev_localhost,
        _ => false,
    };
    if !allowed {
        return None;
    }

    Some(match port_opt {
        Some(port) => format!("{scheme}://{host}:{port}"),
        None => format!("{scheme}://{host}"),
    })
}

/// Extracts a normalized `scheme://host[:port]` origin only for trusted local app hosts.
/// Release builds allow only bundled Tauri origins without ports (`http://tauri.localhost`,
/// `https://tauri.localhost`, `tauri://localhost`); debug builds additionally allow the Vite dev
/// server on port `3000` (`http://localhost:3000`, `http://127.0.0.1:3000`). Rejects arbitrary
/// origins, userinfo (`@`), subdomains (`localhost.evil.com`), and malformed or unexpected ports.
pub fn extract_trusted_local_media_origin(uri: &str) -> Option<String> {
    extract_trusted_local_media_origin_with_policy(uri, cfg!(debug_assertions))
}

/// Returns `true` only when `uri` belongs to a trusted local Tauri origin (or Vite port `3000`
/// in debug builds).
pub fn is_trusted_local_media_origin(uri: &str) -> bool {
    extract_trusted_local_media_origin(uri).is_some()
}

/// Grants `CAMERA` and `MICROPHONE` permissions in WebView2 for trusted local app origins on both
/// live `PermissionRequested` events and persisted `EBWebView` profile settings (clearing any
/// cached `DENY` state from earlier non-interactive sessions). In release builds, only bundled
/// Tauri origins are granted and any stale persisted grants for port `3000` loopback origins are
/// reset to `COREWEBVIEW2_PERMISSION_STATE_DEFAULT`.
#[cfg(windows)]
pub fn configure_webview2_media_permissions(window: &WebviewWindow) {
    let initial_origin = window
        .url()
        .ok()
        .and_then(|url| extract_trusted_local_media_origin(url.as_str()));

    let _ = window.with_webview(move |platform_webview| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2PermissionRequestedEventArgs2, ICoreWebView2Profile4, ICoreWebView2_13,
            COREWEBVIEW2_PERMISSION_KIND_CAMERA, COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
            COREWEBVIEW2_PERMISSION_STATE_ALLOW, COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
        };
        use webview2_com::{
            take_pwstr, PermissionRequestedEventHandler, SetPermissionStateCompletedHandler,
        };
        use windows_core::{Interface, PCWSTR, PWSTR};

        unsafe {
            let Ok(core_webview) = platform_webview.controller().CoreWebView2() else {
                return;
            };

            let handler = PermissionRequestedEventHandler::create(Box::new(|_, args| {
                let Some(args) = args else {
                    return Ok(());
                };

                let mut kind = Default::default();
                args.PermissionKind(&mut kind)?;
                if kind != COREWEBVIEW2_PERMISSION_KIND_CAMERA
                    && kind != COREWEBVIEW2_PERMISSION_KIND_MICROPHONE
                {
                    return Ok(());
                }

                let mut uri_raw = PWSTR::null();
                args.Uri(&mut uri_raw)?;
                let uri = take_pwstr(uri_raw);

                if is_trusted_local_media_origin(&uri) {
                    args.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
                    if let Ok(args2) = args.cast::<ICoreWebView2PermissionRequestedEventArgs2>() {
                        let _ = args2.SetHandled(true);
                    }
                }
                Ok(())
            }));

            let mut token: i64 = 0;
            let _ = core_webview.add_PermissionRequested(&handler, &mut token);

            let mut origins: Vec<String> = Vec::new();
            let mut push_origin = |candidate: Option<String>| {
                if let Some(origin) = candidate {
                    if !origins.iter().any(|existing| existing == &origin) {
                        origins.push(origin);
                    }
                }
            };

            push_origin(initial_origin);
            let mut source_raw = PWSTR::null();
            if core_webview.Source(&mut source_raw).is_ok() {
                let source_uri = take_pwstr(source_raw);
                push_origin(extract_trusted_local_media_origin(&source_uri));
            }
            for fallback_origin in fallback_trusted_media_origins(cfg!(debug_assertions)) {
                push_origin(Some(fallback_origin.to_string()));
            }

            if let Ok(webview13) = core_webview.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = webview13.Profile() {
                    if let Ok(profile4) = profile.cast::<ICoreWebView2Profile4>() {
                        let apply_media_permission = |origin: &str, state| {
                            let origin_wide: Vec<u16> =
                                origin.encode_utf16().chain(std::iter::once(0)).collect();
                            let origin_pcwstr = PCWSTR::from_raw(origin_wide.as_ptr());

                            for kind in [
                                COREWEBVIEW2_PERMISSION_KIND_CAMERA,
                                COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
                            ] {
                                let completed = SetPermissionStateCompletedHandler::create(
                                    Box::new(|_| Ok(())),
                                );
                                let _ = profile4.SetPermissionState(
                                    kind,
                                    origin_pcwstr,
                                    state,
                                    &completed,
                                );
                            }
                        };

                        for origin in &origins {
                            apply_media_permission(origin, COREWEBVIEW2_PERMISSION_STATE_ALLOW);
                        }
                        for stale_origin in stale_media_origins_to_reset(cfg!(debug_assertions)) {
                            apply_media_permission(
                                stale_origin,
                                COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
                            );
                        }
                    }
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn configure_webview2_media_permissions(_window: &WebviewWindow) {}

/// Marks `main` as painted/revealed and displays it non-intrusively unless fullscreen covers the monitor.
pub fn reveal_main_overlay_window(
    app: &AppHandle,
    hwnd_raw: isize,
    state: &ClickThroughState,
    source: &str,
) -> bool {
    let active_mon = state.active_monitor();
    let in_fullscreen = state.is_currently_fullscreen()
        || active_mon
            .as_ref()
            .is_some_and(|mon| is_fullscreen_on_monitor(mon, hwnd_raw));
    if state.mark_main_window_revealed(in_fullscreen) {
        show_overlay_window_noactivate(app, hwnd_raw, source);
        return true;
    }
    false
}

const CURSOR_GAZE_DEADBAND_PX: i32 = 4;
const CURSOR_GAZE_THROTTLE_MS: u64 = 50;

/// Filters and throttles passive global cursor emissions for `ExpressiveEyes`.
#[derive(Debug, Clone)]
pub struct CursorGazeEmitter {
    last_x: i32,
    last_y: i32,
    last_emit_at: Option<std::time::Instant>,
}

impl Default for CursorGazeEmitter {
    fn default() -> Self {
        Self {
            last_x: i32::MIN,
            last_y: i32::MIN,
            last_emit_at: None,
        }
    }
}

impl CursorGazeEmitter {
    pub fn should_emit(
        &mut self,
        gaze_enabled: bool,
        currently_fullscreen: bool,
        px: i32,
        py: i32,
        now: std::time::Instant,
    ) -> bool {
        if !gaze_enabled || currently_fullscreen {
            return false;
        }
        if self.last_x != i32::MIN {
            let dist = px.saturating_sub(self.last_x).saturating_abs()
                + py.saturating_sub(self.last_y).saturating_abs();
            if dist < CURSOR_GAZE_DEADBAND_PX {
                return false;
            }
        }
        if let Some(prev) = self.last_emit_at {
            if now.saturating_duration_since(prev)
                < Duration::from_millis(CURSOR_GAZE_THROTTLE_MS)
            {
                return false;
            }
        }
        self.last_x = px;
        self.last_y = py;
        self.last_emit_at = Some(now);
        true
    }
}

/// Logical viewport-relative cursor position (DIP / CSS pixels) for the overlay HWND.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowCursorPos {
    pub x: f64,
    pub y: f64,
}

/// Reads the live global Win32 cursor position and converts it into logical DIP coordinates
/// relative to `hwnd_raw` (matching the WebView viewport coordinate space).
#[cfg(windows)]
pub fn get_cursor_pos_in_window(hwnd_raw: isize) -> Option<WindowCursorPos> {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

    if hwnd_raw == 0 {
        return None;
    }

    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let mut pt = POINT::default();
    let mut rect = RECT::default();

    // SAFETY: Valid pointers and live window handle.
    unsafe {
        GetCursorPos(&mut pt).ok()?;
        GetWindowRect(hwnd, &mut rect).ok()?;
        let dpi = GetDpiForWindow(hwnd).max(96) as f64;
        let scale = dpi / 96.0;
        Some(WindowCursorPos {
            x: (pt.x - rect.left) as f64 / scale,
            y: (pt.y - rect.top) as f64 / scale,
        })
    }
}

#[cfg(not(windows))]
pub fn get_cursor_pos_in_window(_hwnd_raw: isize) -> Option<WindowCursorPos> {
    None
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NativeHoverPayload {
    hovered: bool,
}

const TRACKER_FULLSCREEN_CHECK_INTERVAL_MS: u64 = 240;
const TRACKER_NEAR_TOP_EDGE_DIP: f64 = 96.0;
const TRACKER_CURSOR_IDLE_THRESHOLD_MS: u64 = 2000;
const TRACKER_SLEEP_ACTIVE_MS: u64 = 16;
const TRACKER_SLEEP_NORMAL_MS: u64 = 32;
const TRACKER_SLEEP_IDLE_MS: u64 = 100;
const TRACKER_SLEEP_FULLSCREEN_MS: u64 = 200;

/// Computes adaptive polling sleep interval (ms) for the native click-through tracker.
/// Keeps 16ms (~60Hz) responsiveness near the notch/active hover while backing off during
/// fullscreen playback or extended cursor idle away from the top edge.
pub fn resolve_tracker_sleep_ms(
    currently_fullscreen: bool,
    should_capture: bool,
    top_hovered: bool,
    near_top_edge: bool,
    cursor_idle_ms: u64,
) -> u64 {
    if currently_fullscreen {
        return TRACKER_SLEEP_FULLSCREEN_MS;
    }
    if should_capture || top_hovered || near_top_edge {
        return TRACKER_SLEEP_ACTIVE_MS;
    }
    if cursor_idle_ms >= TRACKER_CURSOR_IDLE_THRESHOLD_MS {
        return TRACKER_SLEEP_IDLE_MS;
    }
    TRACKER_SLEEP_NORMAL_MS
}

/// Starts the low-overhead native cursor hit-tester that flips `set_ignore_cursor_events`
/// dynamically on the UI thread and emits `notch:native_hover` on top-notch entry/exit.
pub fn spawn_click_through_tracker(
    app: AppHandle,
    window: WebviewWindow,
    hwnd_raw: isize,
    state: Arc<ClickThroughState>,
) {
    // Always start with desktop click-through enabled so startup never blocks desktop clicks.
    let _ = window.set_ignore_cursor_events(true);
    ensure_toolwindow_ex_style(hwnd_raw);

    #[cfg(windows)]
    {
        thread::Builder::new()
            .name("luixiang-clickthrough".to_string())
            .spawn(move || {
                use std::time::Instant;
                use windows::Win32::Foundation::{HWND, POINT, RECT};
                use windows::Win32::UI::HiDpi::GetDpiForWindow;
                use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

                let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
                let mut currently_ignoring = true;
                let mut last_top_hovered = false;
                let mut currently_fullscreen = false;
                // Evaluate fullscreen on the very first loop tick, then every 240ms wall-clock.
                let mut last_fullscreen_check: Option<Instant> = None;
                let mut last_cursor_move_at = Instant::now();
                let mut last_near_top_edge = false;
                let mut leave_deadline: Option<Instant> = None;
                let mut last_px = i32::MIN;
                let mut last_py = i32::MIN;
                let mut last_version = 0u64;
                let mut gaze_emitter = CursorGazeEmitter::default();
                let mut last_eval = CursorEvaluation {
                    should_capture: false,
                    top_notch_hovered: false,
                };

                while state.running.load(Ordering::Acquire) {
                    let loop_now = Instant::now();
                    let should_check_fullscreen = last_fullscreen_check
                        .map(|t| {
                            loop_now.saturating_duration_since(t)
                                >= Duration::from_millis(TRACKER_FULLSCREEN_CHECK_INTERVAL_MS)
                        })
                        .unwrap_or(true);
                    if should_check_fullscreen {
                        last_fullscreen_check = Some(loop_now);
                        if let Some(mon) = state.active_monitor() {
                            let was_fullscreen = currently_fullscreen;
                            let fs_now = is_fullscreen_on_monitor(&mon, hwnd_raw);
                            if fs_now != was_fullscreen {
                                currently_fullscreen = fs_now;
                                state.set_currently_fullscreen(fs_now);
                                if !was_fullscreen && currently_fullscreen {
                                    leave_deadline = None;
                                    if last_top_hovered {
                                        last_top_hovered = false;
                                        let _ = app.emit(
                                            "notch:native_hover",
                                            NativeHoverPayload { hovered: false },
                                        );
                                    }
                                    if !currently_ignoring {
                                        currently_ignoring = true;
                                        let win_clone = window.clone();
                                        let _ = app.run_on_main_thread(move || {
                                            let _ = win_clone.set_ignore_cursor_events(true);
                                        });
                                    }
                                    hide_overlay_window_for_fullscreen(&app, hwnd_raw);
                                } else if was_fullscreen && !currently_fullscreen {
                                    last_px = i32::MIN;
                                    if state.is_main_window_revealed() {
                                        show_overlay_window_noactivate(
                                            &app,
                                            hwnd_raw,
                                            "fullscreen_exit",
                                        );
                                    }
                                }
                            }
                        }
                    }

                    if currently_fullscreen {
                        let sleep_ms = resolve_tracker_sleep_ms(true, false, false, false, 0);
                        thread::sleep(Duration::from_millis(sleep_ms));
                        continue;
                    }

                    let mut pt = POINT::default();
                    let cur_version = state.version();
                    let got_pos = unsafe { GetCursorPos(&mut pt).is_ok() };

                    if got_pos
                        && (pt.x != last_px || pt.y != last_py || cur_version != last_version)
                    {
                        let moved = pt.x != last_px || pt.y != last_py;
                        if moved {
                            last_cursor_move_at = loop_now;
                        }
                        last_px = pt.x;
                        last_py = pt.y;
                        last_version = cur_version;

                        let mut rect = RECT::default();
                        if unsafe { GetWindowRect(hwnd, &mut rect).is_ok() } {
                            let hwnd_dpi = unsafe { GetDpiForWindow(hwnd) };
                            let mon = state.active_monitor();
                            let scale = effective_monitor_dpi_scale(mon.as_ref(), hwnd_dpi);
                            let lx = (pt.x - rect.left) as f64 / scale;
                            let ly = (pt.y - rect.top) as f64 / scale;
                            let viewport_w_dip = ((rect.right - rect.left).max(1) as f64) / scale;
                            last_near_top_edge = ly <= TRACKER_NEAR_TOP_EDGE_DIP;

                            last_eval = state.evaluate_cursor(lx, ly, viewport_w_dip);

                            if last_eval.top_notch_hovered != last_top_hovered {
                                last_top_hovered = last_eval.top_notch_hovered;
                                let _ = app.emit(
                                    "notch:native_hover",
                                    NativeHoverPayload {
                                        hovered: last_top_hovered,
                                    },
                                );
                            }

                            if moved
                                && gaze_emitter.should_emit(
                                    state.is_cursor_gaze_enabled(),
                                    currently_fullscreen,
                                    pt.x,
                                    pt.y,
                                    Instant::now(),
                                )
                            {
                                let _ = app.emit(
                                    "notch:native_cursor",
                                    WindowCursorPos { x: lx, y: ly },
                                );
                            }
                        }
                    }

                    if last_eval.should_capture {
                        leave_deadline = None;
                        if currently_ignoring {
                            currently_ignoring = false;
                            let win_clone = window.clone();
                            let _ = app.run_on_main_thread(move || {
                                let _ = win_clone.set_ignore_cursor_events(false);
                                ensure_toolwindow_ex_style(hwnd_raw);
                            });
                        }
                    } else if !currently_ignoring {
                        let deadline = leave_deadline.get_or_insert_with(|| {
                            Instant::now() + Duration::from_millis(100)
                        });
                        if Instant::now() >= *deadline {
                            currently_ignoring = true;
                            leave_deadline = None;
                            if !last_eval.top_notch_hovered {
                                last_top_hovered = false;
                                let _ = app.emit(
                                    "notch:native_hover",
                                    NativeHoverPayload { hovered: false },
                                );
                            }
                            let win_clone = window.clone();
                            let _ = app.run_on_main_thread(move || {
                                let _ = win_clone.set_ignore_cursor_events(true);
                                ensure_toolwindow_ex_style(hwnd_raw);
                            });
                        }
                    }

                    let cursor_idle_ms = Instant::now()
                        .saturating_duration_since(last_cursor_move_at)
                        .as_millis() as u64;
                    let sleep_ms = resolve_tracker_sleep_ms(
                        false,
                        last_eval.should_capture || leave_deadline.is_some(),
                        last_top_hovered,
                        last_near_top_edge,
                        cursor_idle_ms,
                    );
                    thread::sleep(Duration::from_millis(sleep_ms));
                }
            })
            .ok();
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct HotkeyTriggeredPayload {
    action_id: String,
}

pub fn quick_action_id_str(id: NotchQuickActionId) -> &'static str {
    match id {
        NotchQuickActionId::CameraVoice => "camera_voice",
        NotchQuickActionId::OpenCamera => "open_camera",
        NotchQuickActionId::ToggleExpand => "toggle_expand",
        NotchQuickActionId::PlayPause => "play_pause",
        NotchQuickActionId::StartDictation => "start_dictation",
        NotchQuickActionId::ToggleClipboard => "toggle_clipboard",
    }
}

fn quick_action_from_hotkey_id(id: i32) -> Option<NotchQuickActionId> {
    match id {
        1 => Some(NotchQuickActionId::CameraVoice),
        2 => Some(NotchQuickActionId::OpenCamera),
        3 => Some(NotchQuickActionId::ToggleExpand),
        4 => Some(NotchQuickActionId::PlayPause),
        6 => Some(NotchQuickActionId::StartDictation),
        7 => Some(NotchQuickActionId::ToggleClipboard),
        _ => None,
    }
}

struct SyncHotkeysRequest {
    shortcuts: QuickActionShortcutMap,
    reply: mpsc::SyncSender<(Vec<String>, Vec<String>)>,
}

/// Handle to communicate with the hidden Win32 hotkey & `WTS_SESSION_LOCK` message-loop thread.
#[derive(Clone)]
pub struct HotkeyThreadHandle {
    msg_hwnd: Arc<AtomicIsize>,
    pending_sync: Arc<Mutex<Option<SyncHotkeysRequest>>>,
}

impl HotkeyThreadHandle {
    pub fn sync_hotkeys(&self, shortcuts: QuickActionShortcutMap) -> (Vec<String>, Vec<String>) {
        #[cfg(windows)]
        {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

            let raw = self.msg_hwnd.load(Ordering::Acquire);
            if raw == 0 {
                return (Vec::new(), vec!["Hotkey message loop not ready".to_string()]);
            }

            let (tx, rx) = mpsc::sync_channel(1);
            if let Ok(mut guard) = self.pending_sync.lock() {
                *guard = Some(SyncHotkeysRequest {
                    shortcuts,
                    reply: tx,
                });
            }
            unsafe {
                let _ = PostMessageW(
                    HWND(raw as *mut std::ffi::c_void),
                    WM_APP + 1,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
            rx.recv_timeout(Duration::from_secs(2))
                .unwrap_or_else(|_| (Vec::new(), vec!["Timeout syncing hotkeys".to_string()]))
        }

        #[cfg(not(windows))]
        {
            let _ = shortcuts;
            (Vec::new(), Vec::new())
        }
    }

    pub fn shutdown(&self) {
        #[cfg(windows)]
        {
            use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

            let raw = self.msg_hwnd.load(Ordering::Acquire);
            if raw != 0 {
                unsafe {
                    let _ = PostMessageW(
                        HWND(raw as *mut std::ffi::c_void),
                        WM_CLOSE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            }
        }
    }
}

#[cfg(windows)]
struct TauriWindowEventSink(AppHandle);

#[cfg(windows)]
impl RuntimeEventSink for TauriWindowEventSink {
    fn emit_json(&self, event: &str, payload: serde_json::Value) {
        let _ = self.0.emit(event, payload);
    }
}

/// Handles `WTS_SESSION_LOCK` (`Win+L`): immediately revokes any active Windows Hello unlock
/// lease, clears session `AlwaysAllow` grants, resolves any pending approval as `LockedOut`
/// in < 1s, notifies Notch + DeskDeck Android, and records a zero-payload `Blocked` audit row (`MCP-07`).
pub fn handle_workstation_session_lock(
    approval: &ApprovalCoordinator,
    auto_deny_on_lock: bool,
    events: &dyn RuntimeEventSink,
    android_outbound_tx: Option<&tokio::sync::broadcast::Sender<String>>,
    db: &Mutex<LocalDatabase>,
    hello_unlock_lease: Option<&HelloUnlockLease>,
) {
    if let Some(lease) = hello_unlock_lease {
        lease.revoke();
    }

    if !auto_deny_on_lock {
        approval.clear_always_allowed();
        events.emit_json("notch:session_locked", serde_json::json!({ "locked": true }));
        return;
    }

    if let Some(outcome) = approval.on_workstation_locked() {
        emit_prompt_resolved(events, android_outbound_tx, &outcome);
        if let Ok(guard) = db.lock() {
            if let Ok(entry) = guard.append_audit(
                CommandChannel::Mcp,
                "windows-session",
                "wts_session_lock",
                AuditOutcome::Blocked,
            ) {
                events.emit_json("audit:entry_appended", serde_json::json!({ "entry": entry }));
            }
        }
    }
    events.emit_json("notch:session_locked", serde_json::json!({ "locked": true }));
}

/// Handles `WTS_SESSION_UNLOCK`: clears the persistent workstation-locked flag in
/// `ApprovalCoordinator` and notifies the UI via `notch:session_locked` (`locked: false`).
pub fn handle_workstation_session_unlock(
    approval: &ApprovalCoordinator,
    events: &dyn RuntimeEventSink,
) {
    approval.on_workstation_unlocked();
    events.emit_json("notch:session_locked", serde_json::json!({ "locked": false }));
}

#[cfg(windows)]
struct HotkeyThreadContext {
    app: AppHandle,
    events: Arc<dyn RuntimeEventSink>,
    approval: Arc<ApprovalCoordinator>,
    auto_deny_on_lock: Arc<AtomicBool>,
    android_outbound_tx: tokio::sync::broadcast::Sender<String>,
    pending_sync: Arc<Mutex<Option<SyncHotkeysRequest>>>,
    db: Arc<Mutex<LocalDatabase>>,
    hello_unlock_lease: Arc<HelloUnlockLease>,
    settings: Arc<Mutex<crate::storage::AppPersistedSettings>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardCapturedEvent {
    pub entry_id: String,
    pub kind: String,
    pub title: String,
    pub preview: String,
    pub source_app: String,
    pub captured_at_ms: i64,
}

pub fn classify_clipboard_text(raw: &str) -> (&'static str, String) {
    let trimmed = raw.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let host = trimmed
            .split("//")
            .nth(1)
            .and_then(|s| s.split('/').next())
            .unwrap_or("Enlace");
        return ("link", host.to_string());
    }
    if trimmed.starts_with('#')
        && (trimmed.len() == 4 || trimmed.len() == 7 || trimmed.len() == 9)
        && trimmed[1..].chars().all(|c| c.is_ascii_hexdigit())
    {
        return ("color", format!("Color {}", trimmed.to_uppercase()));
    }
    if trimmed.contains('\n')
        || trimmed.contains("fn ")
        || trimmed.contains("function ")
        || trimmed.contains("const ")
        || trimmed.contains("import ")
        || trimmed.contains("=>")
    {
        return ("code", "Fragmento de código".to_string());
    }
    ("text", "Texto copiado".to_string())
}

#[cfg(windows)]
fn capture_clipboard_update(ctx: &HotkeyThreadContext) {
    use windows::Win32::Foundation::{HANDLE, HGLOBAL};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardFormatNameW,
        OpenClipboard,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT_ID: u32 = 13;

    unsafe {
        if OpenClipboard(None).is_err() {
            return;
        }

        let mut format_names: Vec<String> = Vec::new();
        let mut fmt = EnumClipboardFormats(0);
        while fmt != 0 {
            let mut name_buf = [0u16; 128];
            let len = GetClipboardFormatNameW(fmt, &mut name_buf);
            if len > 0 {
                format_names.push(String::from_utf16_lossy(&name_buf[..len as usize]));
            }
            fmt = EnumClipboardFormats(fmt);
        }

        let fmt_refs: Vec<&str> = format_names.iter().map(String::as_str).collect();
        if is_clipboard_concealed(&fmt_refs) {
            let _ = CloseClipboard();
            return;
        }

        let mut text_value = String::new();
        if let Ok(HANDLE(ptr)) = GetClipboardData(CF_UNICODETEXT_ID) {
            if !ptr.is_null() {
                let hglobal = HGLOBAL(ptr);
                let locked = GlobalLock(hglobal) as *const u16;
                if !locked.is_null() {
                    let mut len = 0usize;
                    while len < 16_384 && *locked.add(len) != 0 {
                        len += 1;
                    }
                    let slice = std::slice::from_raw_parts(locked, len);
                    text_value = String::from_utf16_lossy(slice);
                    let _ = GlobalUnlock(hglobal);
                }
            }
        }
        let _ = CloseClipboard();

        let trimmed = text_value.trim();
        if trimmed.is_empty() {
            return;
        }

        let preview: String = trimmed.chars().take(280).collect();
        let (kind, title) = classify_clipboard_text(&preview);
        let now_ms = unix_timestamp_ms();
        let seq = CLIP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let entry_id = format!("clip-{now_ms}-{seq}");

        let inserted = ctx
            .db
            .lock()
            .ok()
            .and_then(|db| {
                db.insert_clipboard_if_allowed(&entry_id, kind, &preview, false, &fmt_refs)
                    .ok()
            })
            .unwrap_or(false);

        if inserted {
            // SEC-M3: Do not emit plaintext clipboard previews into the WebView while locked.
            let protect_clipboard = ctx
                .settings
                .lock()
                .map(|s| s.face_id_hello_config.protect_clipboard)
                .unwrap_or(true);
            if !protect_clipboard || ctx.hello_unlock_lease.is_unlocked() {
                let _ = ctx.app.emit(
                    "clipboard:entry_added",
                    ClipboardCapturedEvent {
                        entry_id,
                        kind: kind.to_string(),
                        title,
                        preview,
                        source_app: "Windows".to_string(),
                        captured_at_ms: now_ms,
                    },
                );
            }
        }
    }
}

#[cfg(windows)]
static CLIP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[cfg(windows)]
static HOTKEY_CTX: OnceLock<HotkeyThreadContext> = OnceLock::new();

#[cfg(windows)]
fn register_all_hotkeys(
    hwnd: windows::Win32::Foundation::HWND,
    shortcuts: &QuickActionShortcutMap,
) -> (Vec<String>, Vec<String>) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS,
    };

    for id in 1..=7 {
        unsafe {
            let _ = UnregisterHotKey(hwnd, id);
        }
    }

    let mut registered = Vec::new();
    let mut failed = Vec::new();

    for binding in shortcuts.to_win32_bindings() {
        let label = quick_action_from_hotkey_id(binding.id)
            .map(|a| format!("{}:{}", quick_action_id_str(a), shortcuts.get(a)))
            .unwrap_or_else(|| format!("id:{}", binding.id));

        let ok = unsafe {
            RegisterHotKey(
                hwnd,
                binding.id,
                HOT_KEY_MODIFIERS(binding.modifiers),
                binding.vk_code,
            )
            .is_ok()
        };
        if ok {
            registered.push(label);
        } else {
            failed.push(label);
        }
    }

    (registered, failed)
}

#[cfg(windows)]
unsafe extern "system" fn hotkey_wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, DestroyWindow, PostQuitMessage, WM_APP, WM_CLOSE, WM_DESTROY, WM_HOTKEY,
        WM_WTSSESSION_CHANGE,
    };

    const WTS_SESSION_LOCK_EVENT: usize = 0x7;
    const WTS_SESSION_UNLOCK_EVENT: usize = 0x8;
    const WM_CLIPBOARDUPDATE_MSG: u32 = 0x031D;

    match msg {
        WM_HOTKEY => {
            if let (Some(action), Some(ctx)) = (
                quick_action_from_hotkey_id(wparam.0 as i32),
                HOTKEY_CTX.get(),
            ) {
                let _ = ctx.app.emit(
                    "notch:hotkey_triggered",
                    HotkeyTriggeredPayload {
                        action_id: quick_action_id_str(action).to_string(),
                    },
                );
            }
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            if let Some(ctx) = HOTKEY_CTX.get() {
                match wparam.0 {
                    WTS_SESSION_LOCK_EVENT => {
                        handle_workstation_session_lock(
                            &ctx.approval,
                            ctx.auto_deny_on_lock.load(Ordering::Acquire),
                            &*ctx.events,
                            Some(&ctx.android_outbound_tx),
                            &ctx.db,
                            Some(&ctx.hello_unlock_lease),
                        );
                    }
                    WTS_SESSION_UNLOCK_EVENT => {
                        handle_workstation_session_unlock(&ctx.approval, &*ctx.events);
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLIPBOARDUPDATE_MSG => {
            if let Some(ctx) = HOTKEY_CTX.get() {
                capture_clipboard_update(ctx);
            }
            LRESULT(0)
        }
        x if x == WM_APP + 1 => {
            if let Some(ctx) = HOTKEY_CTX.get() {
                let req = ctx
                    .pending_sync
                    .lock()
                    .ok()
                    .and_then(|mut g| g.take());
                if let Some(req) = req {
                    let result = register_all_hotkeys(hwnd, &req.shortcuts);
                    let _ = req.reply.send(result);
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn spawn_hotkey_and_session_thread(
    app: AppHandle,
    initial_shortcuts: QuickActionShortcutMap,
    approval: Arc<ApprovalCoordinator>,
    auto_deny_on_lock: Arc<AtomicBool>,
    android_outbound_tx: tokio::sync::broadcast::Sender<String>,
    db: Arc<Mutex<LocalDatabase>>,
    hello_unlock_lease: Arc<HelloUnlockLease>,
    settings: Arc<Mutex<crate::storage::AppPersistedSettings>>,
) -> HotkeyThreadHandle {
    let msg_hwnd = Arc::new(AtomicIsize::new(0));
    let pending_sync: Arc<Mutex<Option<SyncHotkeysRequest>>> = Arc::new(Mutex::new(None));

    #[cfg(windows)]
    {
        let msg_hwnd_bg = Arc::clone(&msg_hwnd);
        let pending_sync_bg = Arc::clone(&pending_sync);
        let events: Arc<dyn RuntimeEventSink> = Arc::new(TauriWindowEventSink(app.clone()));

        let _ = HOTKEY_CTX.set(HotkeyThreadContext {
            app,
            events,
            approval,
            auto_deny_on_lock,
            android_outbound_tx,
            pending_sync: Arc::clone(&pending_sync_bg),
            db,
            hello_unlock_lease,
            settings,
        });

        let _ = thread::Builder::new()
            .name("luixiang-hotkeys-wts".to_string())
            .spawn(move || {
                use windows::core::PCWSTR;
                use windows::Win32::Foundation::HINSTANCE;
                use windows::Win32::System::DataExchange::{
                    AddClipboardFormatListener, RemoveClipboardFormatListener,
                };
                use windows::Win32::System::LibraryLoader::GetModuleHandleW;
                use windows::Win32::System::RemoteDesktop::{
                    WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
                    NOTIFY_FOR_THIS_SESSION,
                };
                use windows::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey;
                use windows::Win32::UI::WindowsAndMessaging::{
                    CreateWindowExW, DispatchMessageW, GetMessageW, RegisterClassW,
                    TranslateMessage, HWND_MESSAGE, MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
                };

                unsafe {
                    let hmodule = match GetModuleHandleW(None) {
                        Ok(h) => HINSTANCE(h.0),
                        Err(_) => return,
                    };

                    let class_name: Vec<u16> =
                        "LuixiangHotkeyMsgWin\0".encode_utf16().collect();
                    let wc = WNDCLASSW {
                        lpfnWndProc: Some(hotkey_wnd_proc),
                        hInstance: hmodule,
                        lpszClassName: PCWSTR(class_name.as_ptr()),
                        ..Default::default()
                    };
                    let _ = RegisterClassW(&wc);

                    let Ok(hwnd) = CreateWindowExW(
                        WINDOW_EX_STYLE(0),
                        PCWSTR(class_name.as_ptr()),
                        PCWSTR(class_name.as_ptr()),
                        WINDOW_STYLE(0),
                        0,
                        0,
                        0,
                        0,
                        HWND_MESSAGE,
                        None,
                        hmodule,
                        None,
                    ) else {
                        return;
                    };

                    msg_hwnd_bg.store(hwnd.0 as isize, Ordering::Release);
                    let _ = register_all_hotkeys(hwnd, &initial_shortcuts);
                    let _ = WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION);
                    let _ = AddClipboardFormatListener(hwnd);

                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }

                    let _ = RemoveClipboardFormatListener(hwnd);
                    let _ = WTSUnRegisterSessionNotification(hwnd);
                    for id in 1..=7 {
                        let _ = UnregisterHotKey(hwnd, id);
                    }
                    msg_hwnd_bg.store(0, Ordering::Release);
                }
            });
    }

    #[cfg(not(windows))]
    {
        let _ = (
            app,
            initial_shortcuts,
            approval,
            auto_deny_on_lock,
            android_outbound_tx,
            db,
        );
    }

    HotkeyThreadHandle {
        msg_hwnd,
        pending_sync,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_through_captures_only_inside_hit_rects_or_full_capture() {
        let state = ClickThroughState::default();

        // Fallback top-center zone before React mounts
        assert!(state.should_capture_cursor(960.0, 20.0, 1920.0));
        assert!(!state.should_capture_cursor(400.0, 400.0, 1920.0));

        // Reported Notch rect at top center
        state.update_regions(
            vec![HitRect {
                x: 860.0,
                y: 0.0,
                width: 200.0,
                height: 38.0,
            }],
            false,
        );
        assert!(state.should_capture_cursor(950.0, 15.0, 1920.0));
        assert!(state.should_capture_cursor(857.0, 15.0, 1920.0)); // within 4 DIP halo
        assert!(!state.should_capture_cursor(500.0, 500.0, 1920.0));
        assert!(state.evaluate_cursor(950.0, 15.0, 1920.0).top_notch_hovered);

        // Full capture when a modal is open
        state.set_full_capture(true);
        assert!(state.should_capture_cursor(500.0, 500.0, 1920.0));
        assert!(!state.evaluate_cursor(950.0, 15.0, 1920.0).top_notch_hovered);
    }

    #[test]
    fn empty_client_rects_preserves_top_center_fallback_strip() {
        let state = ClickThroughState::default();
        state.update_regions_with_top(Vec::new(), Vec::new(), false);

        let center = state.evaluate_cursor(960.0, 14.0, 1920.0);
        assert!(center.should_capture);
        assert!(center.top_notch_hovered);

        let outside = state.evaluate_cursor(300.0, 400.0, 1920.0);
        assert!(!outside.should_capture);
        assert!(!outside.top_notch_hovered);
    }

    #[test]
    fn side_notch_captures_cursor_without_opening_top_notch() {
        let state = ClickThroughState::default();
        let top = HitRect {
            x: 888.0,
            y: 0.0,
            width: 144.0,
            height: 30.0,
        };
        let side = HitRect {
            x: 1890.0,
            y: 420.0,
            width: 30.0,
            height: 120.0,
        };
        state.update_regions_with_top(vec![top, side], vec![top], false);

        let on_side = state.evaluate_cursor(1900.0, 460.0, 1920.0);
        assert!(on_side.should_capture);
        assert!(!on_side.top_notch_hovered);

        let on_top = state.evaluate_cursor(950.0, 16.0, 1920.0);
        assert!(on_top.should_capture);
        assert!(on_top.top_notch_hovered);
    }

    #[test]
    fn classifies_clipboard_text_variants() {
        assert_eq!(classify_clipboard_text("https://tauri.app/v2").0, "link");
        assert_eq!(classify_clipboard_text("#818cf8").0, "color");
        assert_eq!(classify_clipboard_text("const x = () => 1;").0, "code");
        assert_eq!(classify_clipboard_text("hola mundo").0, "text");
    }

    #[tokio::test]
    async fn mcp07_workstation_session_lock_resolves_prompt_broadcasts_and_audits_blocked() {
        use crate::command_bus::PendingApproval;
        use crate::storage::StoragePaths;

        struct TestSink(Mutex<Vec<(String, serde_json::Value)>>);
        impl RuntimeEventSink for TestSink {
            fn emit_json(&self, event: &str, payload: serde_json::Value) {
                if let Ok(mut g) = self.0.lock() {
                    g.push((event.to_string(), payload));
                }
            }
        }

        let dir = std::env::temp_dir().join(format!("luixiang-wts-{}", unix_timestamp_ms()));
        let _ = std::fs::create_dir_all(&dir);
        let paths = StoragePaths::in_directory(&dir);
        let db = Mutex::new(LocalDatabase::open(&paths.sqlite_file).expect("sqlite"));

        let approval = ApprovalCoordinator::new();
        let prompt = PendingApproval::new_permission(
            "req-wts-1",
            "Claude Code",
            "OCR",
            true,
            false,
            true,
        );
        let rx = approval.open_gate(prompt, "claude_code", "screen_capture_ocr", true);

        let (android_tx, mut android_rx) = tokio::sync::broadcast::channel(16);
        let events = TestSink(Mutex::new(Vec::new()));

        let lease = HelloUnlockLease::new();
        lease.grant_for_minutes(5);
        assert!(lease.is_unlocked());

        let started = std::time::Instant::now();
        handle_workstation_session_lock(
            &approval,
            true,
            &events,
            Some(&android_tx),
            &db,
            Some(&lease),
        );
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(
            !lease.is_unlocked(),
            "WTS_SESSION_LOCK must immediately revoke the backend Windows Hello unlock lease"
        );

        let outcome = rx.await.expect("waiting tool call cancelled");
        assert_eq!(outcome.state, crate::command_bus::ApprovalState::LockedOut);

        let android_msg = android_rx.try_recv().expect("android broadcast");
        assert!(android_msg.contains("agent_prompt_resolved"));
        assert!(android_msg.contains("locked_out"));

        let emitted = events.0.lock().unwrap().clone();
        assert!(emitted.iter().any(|(e, p)| e == "agent:prompt_resolved" && p["resolution"] == "locked_out"));
        assert!(emitted.iter().any(|(e, _)| e == "notch:session_locked"));
        assert!(emitted.iter().any(|(e, _)| e == "audit:entry_appended"));

        let audit_rows = db.lock().unwrap().list_audit("mcp", "blocked", 10).unwrap();
        assert_eq!(audit_rows.len(), 1);
        assert_eq!(audit_rows[0].action, "wts_session_lock");
        assert!(approval.is_workstation_locked());

        // Unlock clears ApprovalCoordinator lock flag and emits notch:session_locked { locked: false }
        handle_workstation_session_unlock(&approval, &events);
        assert!(!approval.is_workstation_locked());
        let emitted_after_unlock = events.0.lock().unwrap().clone();
        assert!(emitted_after_unlock
            .iter()
            .any(|(e, p)| e == "notch:session_locked" && p["locked"] == false));

        // When auto_deny_on_lock is disabled, lock clears AlwaysAllow but does not set workstation_locked
        let p_allow = PendingApproval::new_permission(
            "req-wts-allow",
            "Claude Code",
            "Shelf",
            true,
            false,
            false,
        );
        let _rx_allow = approval.open_gate(p_allow, "claude_code", "shelf_list", true);
        let _ = approval.resolve(
            "req-wts-allow",
            crate::command_bus::ApprovalState::AlwaysAllowed,
            None,
            crate::command_bus::ResolutionSource::Notch,
        );
        assert!(approval.is_always_allowed("claude_code", "shelf_list"));

        handle_workstation_session_lock(&approval, false, &events, Some(&android_tx), &db, None);
        assert!(!approval.is_always_allowed("claude_code", "shelf_list"));
        assert!(
            !approval.is_workstation_locked(),
            "auto_deny_on_lock=false must not set workstation_locked"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sorts_monitors_primary_first_and_resolves_target_with_safe_fallback() {
        let mut monitors = vec![
            NativeMonitorInfo {
                index: 0,
                id: String::new(),
                name: String::new(),
                left: 2560,
                top: 0,
                width: 1920,
                height: 1080,
                is_primary: false,
                scale_factor: 1.0,
            },
            NativeMonitorInfo {
                index: 0,
                id: String::new(),
                name: String::new(),
                left: -1920,
                top: 0,
                width: 1920,
                height: 1080,
                is_primary: false,
                scale_factor: 1.25,
            },
            NativeMonitorInfo {
                index: 0,
                id: String::new(),
                name: String::new(),
                left: 0,
                top: 0,
                width: 2560,
                height: 1440,
                is_primary: true,
                scale_factor: 1.0,
            },
        ];

        sort_and_label_monitors(&mut monitors);
        assert_eq!(monitors[0].left, 0);
        assert!(monitors[0].is_primary);
        assert_eq!(monitors[0].id, "display-1");
        assert_eq!(monitors[1].left, -1920);
        assert_eq!(monitors[1].id, "display-2");
        assert_eq!(monitors[2].left, 2560);
        assert_eq!(monitors[2].id, "display-3");

        // -1 selects primary
        assert_eq!(resolve_target_monitor(&monitors, -1).id, "display-1");
        // Valid index selects that monitor
        assert_eq!(resolve_target_monitor(&monitors, 1).id, "display-2");
        // Disconnected/out-of-range index falls back to primary
        assert_eq!(resolve_target_monitor(&monitors, 99).id, "display-1");
    }

    #[test]
    fn fullscreen_cover_and_titled_style_checks_match_expected_windows() {
        let mon = NativeMonitorInfo {
            index: 0,
            id: "display-1".to_string(),
            name: "Pantalla 1".to_string(),
            left: 1920,
            top: 0,
            width: 1920,
            height: 1080,
            is_primary: false,
            scale_factor: 1.0,
        };

        assert!(rect_covers_monitor_bounds(1920, 0, 3840, 1080, &mon));
        assert!(!rect_covers_monitor_bounds(0, 0, 1920, 1080, &mon));
        assert!(is_titled_window_style(0x14CF_0000));
        assert!(!is_titled_window_style(0x9400_0000));
        assert!(is_ignored_fullscreen_class("Progman"));
        assert!(!is_ignored_fullscreen_class("UnityWndClass"));
    }

    #[test]
    fn reveal_gate_defers_display_during_fullscreen_and_prevents_duplicate_shows() {
        let state = ClickThroughState::default();
        assert!(!state.is_main_window_revealed());

        // Fullscreen blocks immediate ShowWindow while still recording revealed = true
        assert!(!state.mark_main_window_revealed(true));
        assert!(state.is_main_window_revealed());
        assert!(state.is_currently_fullscreen());

        // Subsequent reveal calls are idempotent and do not trigger duplicate shows
        assert!(!state.mark_main_window_revealed(false));

        // Normal startup transitions unrevealed -> revealed -> show = true once
        let normal_state = ClickThroughState::default();
        assert!(normal_state.mark_main_window_revealed(false));
        assert!(!normal_state.mark_main_window_revealed(false));
    }

    #[test]
    fn cursor_gaze_emitter_enforces_enable_flag_deadband_throttle_and_dpi_scale() {
        let mut emitter = CursorGazeEmitter::default();
        let t0 = std::time::Instant::now();

        // Disabled flag or fullscreen always blocks emissions
        assert!(!emitter.should_emit(false, false, 100, 100, t0));
        assert!(!emitter.should_emit(true, true, 100, 100, t0));

        // First active emission succeeds
        assert!(emitter.should_emit(true, false, 100, 100, t0));

        // Movement below 4px deadband is ignored even after throttle elapsed
        assert!(!emitter.should_emit(true, false, 102, 101, t0 + Duration::from_millis(80)));

        // Movement >= 4px within 50ms throttle is ignored
        assert!(!emitter.should_emit(true, false, 110, 100, t0 + Duration::from_millis(20)));

        // Movement >= 4px after 50ms throttle succeeds
        assert!(emitter.should_emit(true, false, 110, 100, t0 + Duration::from_millis(55)));

        // Monitor scale factor takes precedence for 125% / 150% DPI displays
        let mon_150 = NativeMonitorInfo {
            index: 0,
            id: "display-1".to_string(),
            name: "150%".to_string(),
            left: 0,
            top: 0,
            width: 3840,
            height: 2160,
            is_primary: true,
            scale_factor: 1.5,
        };
        assert!((effective_monitor_dpi_scale(Some(&mon_150), 96) - 1.5).abs() < 1e-6);
        assert!((effective_monitor_dpi_scale(None, 120) - 1.25).abs() < 1e-6);
    }

    #[test]
    fn evaluate_cursor_tracks_dock_popover_and_detects_exit_after_module_resize() {
        let state = ClickThroughState::default();
        let top_shell = HitRect {
            x: 700.0,
            y: 0.0,
            width: 520.0,
            height: 156.0,
        };
        let dock_bridge = HitRect {
            x: 790.0,
            y: 156.0,
            width: 340.0,
            height: 12.0,
        };
        let dock_pill = HitRect {
            x: 840.0,
            y: 164.0,
            width: 240.0,
            height: 44.0,
        };
        let more_popover = HitRect {
            x: 834.0,
            y: 212.0,
            width: 252.0,
            height: 180.0,
        };

        state.update_regions_with_top(
            vec![top_shell, dock_bridge, dock_pill, more_popover],
            vec![top_shell, dock_bridge, dock_pill, more_popover],
            false,
        );

        // Inside bridge between expanded notch and dock: stays captured + hovered
        let in_bridge = state.evaluate_cursor(960.0, 160.0, 1920.0);
        assert!(in_bridge.should_capture);
        assert!(in_bridge.top_notch_hovered);

        // Inside "More" popover (y > 212): stays captured + hovered
        let in_popover = state.evaluate_cursor(900.0, 300.0, 1920.0);
        assert!(in_popover.should_capture);
        assert!(in_popover.top_notch_hovered);

        // After switching to Pomodoro and shrinking height / closing dock, cursor outside clears hover
        let pomodoro_shell = HitRect {
            x: 780.0,
            y: 0.0,
            width: 360.0,
            height: 146.0,
        };
        state.update_regions_with_top(vec![pomodoro_shell], vec![pomodoro_shell], false);
        let exited = state.evaluate_cursor(900.0, 220.0, 1920.0);
        assert!(!exited.should_capture);
        assert!(!exited.top_notch_hovered);
    }

    #[test]
    fn trusted_local_media_origin_allows_local_hosts_and_rejects_spoofed_origins() {
        // Release policy: allow only bundled Tauri origins without ports.
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://tauri.localhost/index.html",
                false
            )
            .as_deref(),
            Some("http://tauri.localhost")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "https://tauri.localhost/index.html?tab=audio",
                false
            )
            .as_deref(),
            Some("https://tauri.localhost")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("tauri://localhost/index.html", false)
                .as_deref(),
            Some("tauri://localhost")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("http://localhost:3000/index.html", false),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://127.0.0.1:3000/?window=settings",
                false
            ),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://127.0.0.1:5173/?window=settings",
                false
            ),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://tauri.localhost:3000/index.html",
                false
            ),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "https://tauri.localhost:443/index.html",
                false
            ),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "tauri://localhost:3000/index.html",
                false
            ),
            None
        );

        // Debug policy: additionally allow Vite dev server strictly on port 3000.
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("http://localhost:3000/index.html", true)
                .as_deref(),
            Some("http://localhost:3000")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://127.0.0.1:3000/?window=settings",
                true
            )
            .as_deref(),
            Some("http://127.0.0.1:3000")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "http://127.0.0.1:5173/?window=settings",
                true
            ),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("http://localhost:5173/", true),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("http://localhost/", true),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("https://localhost:3000/", true),
            None
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("http://tauri.localhost/index.html", true)
                .as_deref(),
            Some("http://tauri.localhost")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy(
                "https://tauri.localhost/index.html?tab=audio",
                true
            )
            .as_deref(),
            Some("https://tauri.localhost")
        );
        assert_eq!(
            extract_trusted_local_media_origin_with_policy("tauri://localhost/index.html", true)
                .as_deref(),
            Some("tauri://localhost")
        );

        // Spoofed and malformed origins are rejected in both modes.
        for allow_dev in [false, true] {
            for rejected in [
                "http://localhost.evil.com:3000/index.html",
                "http://localhost.evil.com/index.html",
                "http://127.0.0.1.attacker.test:3000",
                "http://user@localhost:3000/",
                "https://example.com",
                "file:///C:/Windows/System32",
                "http://localhost:abc/",
                "tauri://tauri.localhost/index.html",
                "",
            ] {
                assert_eq!(
                    extract_trusted_local_media_origin_with_policy(rejected, allow_dev),
                    None,
                    "expected {rejected:?} to be rejected (allow_dev={allow_dev})"
                );
            }
        }

        // Public wrapper follows cfg!(debug_assertions).
        assert!(is_trusted_local_media_origin("http://tauri.localhost/index.html"));
        assert_eq!(
            is_trusted_local_media_origin("http://localhost:3000/index.html"),
            cfg!(debug_assertions)
        );
        assert!(!is_trusted_local_media_origin("http://127.0.0.1:5173/?window=settings"));

        // Persisted fallback origins and stale-entry resets match build mode.
        assert_eq!(
            fallback_trusted_media_origins(false),
            vec![
                "http://tauri.localhost",
                "https://tauri.localhost",
                "tauri://localhost",
            ]
        );
        assert_eq!(
            fallback_trusted_media_origins(true),
            vec![
                "http://tauri.localhost",
                "https://tauri.localhost",
                "tauri://localhost",
                "http://localhost:3000",
                "http://127.0.0.1:3000",
            ]
        );
        assert_eq!(
            stale_media_origins_to_reset(false),
            &["http://localhost:3000", "http://127.0.0.1:3000"]
        );
        assert!(stale_media_origins_to_reset(true).is_empty());
    }

    #[test]
    fn resolve_tracker_sleep_ms_applies_adaptive_backoff_tiers() {
        // Fullscreen always backs off to 200ms regardless of other flags
        assert_eq!(resolve_tracker_sleep_ms(true, true, true, true, 0), 200);

        // Active capture, top hover, or proximity to top edge keeps 16ms (~60Hz)
        assert_eq!(resolve_tracker_sleep_ms(false, true, false, false, 5000), 16);
        assert_eq!(resolve_tracker_sleep_ms(false, false, true, false, 5000), 16);
        assert_eq!(resolve_tracker_sleep_ms(false, false, false, true, 5000), 16);

        // Normal movement away from top edge uses 32ms
        assert_eq!(resolve_tracker_sleep_ms(false, false, false, false, 0), 32);
        assert_eq!(resolve_tracker_sleep_ms(false, false, false, false, 1999), 32);

        // Extended cursor idle away from top edge backs off to 100ms
        assert_eq!(resolve_tracker_sleep_ms(false, false, false, false, 2000), 100);
        assert_eq!(resolve_tracker_sleep_ms(false, false, false, false, 10000), 100);
    }

    #[test]
    fn compute_compact_top_strip_bounds_scales_with_monitor_dpi_and_clamps_safely() {
        let mon_100 = NativeMonitorInfo {
            index: 0,
            id: "display-1".to_string(),
            name: "100%".to_string(),
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
            scale_factor: 1.0,
        };
        assert_eq!(compute_compact_top_strip_bounds(&mon_100), (0, 0, 1920, 112));

        let mon_150 = NativeMonitorInfo {
            left: 1920,
            top: 0,
            width: 3840,
            height: 2160,
            scale_factor: 1.5,
            ..mon_100.clone()
        };
        assert_eq!(compute_compact_top_strip_bounds(&mon_150), (1920, 0, 3840, 168));

        let mon_tiny = NativeMonitorInfo {
            width: 640,
            height: 80,
            scale_factor: 2.0,
            ..mon_100
        };
        assert_eq!(compute_compact_top_strip_bounds(&mon_tiny), (0, 0, 800, 80));
    }

    #[test]
    fn webview_visibility_epoch_guards_rapid_fullscreen_hide_show_toggles() {
        let epoch = WebViewVisibilityEpoch::new();

        // Hide begins -> token 1 is current, should not recover
        let hide_1 = epoch.begin_hide();
        assert!(!epoch.is_stale(hide_1));
        assert!(!epoch.should_recover_after_suspend(hide_1));

        // Fullscreen exits before TrySuspend callback completes -> token 1 is stale and visible -> must recover
        let show_1 = epoch.begin_show();
        assert!(epoch.is_stale(hide_1));
        assert!(!epoch.is_stale(show_1));
        assert!(epoch.should_recover_after_suspend(hide_1));

        // Rapid re-enter fullscreen before hide_1 callback completes -> desired_visible is false -> must NOT resume
        let hide_2 = epoch.begin_hide();
        assert!(epoch.is_stale(show_1));
        assert!(!epoch.is_stale(hide_2));
        assert!(!epoch.should_recover_after_suspend(hide_1));
        assert!(!epoch.should_recover_after_suspend(hide_2));
    }
}
