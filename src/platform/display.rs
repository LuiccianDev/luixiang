//! Multi-monitor enumeration, target resolution, and proportional diagram projection.

use crate::ui::layout::RectF;
use std::mem::size_of;
use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MONITORINFOF_PRIMARY, SM_CXSCREEN, SM_CYSCREEN,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorInfo {
    pub index: usize,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub is_primary: bool,
}

impl MonitorInfo {
    pub fn width(self) -> i32 {
        (self.right - self.left).max(1)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(1)
    }

    pub fn resolution_label(self) -> String {
        format!("{}×{}", self.width(), self.height())
    }

    pub fn tray_label(self) -> String {
        format!("Display {} ({})", self.index + 1, self.resolution_label())
    }
}

pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();
    let ptr = &mut monitors as *mut Vec<MonitorInfo>;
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
        monitors.push(MonitorInfo {
            index: 0,
            left: 0,
            top: 0,
            right: w,
            bottom: h,
            is_primary: true,
        });
        return monitors;
    }

    monitors.sort_by(|a, b| {
        b.is_primary
            .cmp(&a.is_primary)
            .then_with(|| a.left.cmp(&b.left))
            .then_with(|| a.top.cmp(&b.top))
    });
    for (idx, mon) in monitors.iter_mut().enumerate() {
        mon.index = idx;
    }
    monitors
}

unsafe extern "system" fn enum_monitor_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _clip: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let list = &mut *(lparam.0 as *mut Vec<MonitorInfo>);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmonitor, &mut info).as_bool() {
        let rc = info.rcMonitor;
        list.push(MonitorInfo {
            index: 0,
            left: rc.left,
            top: rc.top,
            right: rc.right,
            bottom: rc.bottom,
            is_primary: (info.dwFlags & MONITORINFOF_PRIMARY) != 0,
        });
    }
    BOOL(1)
}

pub fn resolve_target_monitor(monitors: &[MonitorInfo], display_index: i32) -> MonitorInfo {
    if display_index >= 0 {
        if let Some(&mon) = monitors.get(display_index as usize) {
            return mon;
        }
    }
    monitors
        .iter()
        .find(|m| m.is_primary)
        .or_else(|| monitors.first())
        .copied()
        .unwrap_or(MonitorInfo {
            index: 0,
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
            is_primary: true,
        })
}

pub fn project_monitors_into_box(monitors: &[MonitorInfo], bounds: RectF) -> Vec<(usize, RectF)> {
    if monitors.is_empty() || bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return Vec::new();
    }

    let mut min_x = i64::MAX;
    let mut min_y = i64::MAX;
    let mut max_x = i64::MIN;
    let mut max_y = i64::MIN;

    for m in monitors {
        min_x = min_x.min(m.left as i64);
        min_y = min_y.min(m.top as i64);
        max_x = max_x.max(m.right as i64);
        max_y = max_y.max(m.bottom as i64);
    }

    let total_w = (max_x - min_x).max(1) as f32;
    let total_h = (max_y - min_y).max(1) as f32;
    let scale = (bounds.width() / total_w).min(bounds.height() / total_h);
    let draw_w = total_w * scale;
    let draw_h = total_h * scale;
    let origin_x = bounds.left + (bounds.width() - draw_w) * 0.5;
    let origin_y = bounds.top + (bounds.height() - draw_h) * 0.5;

    monitors
        .iter()
        .map(|m| {
            let left = origin_x + ((m.left as i64 - min_x) as f32) * scale;
            let top = origin_y + ((m.top as i64 - min_y) as f32) * scale;
            let right = origin_x + ((m.right as i64 - min_x) as f32) * scale;
            let bottom = origin_y + ((m.bottom as i64 - min_y) as f32) * scale;
            (m.index, RectF::new(left, top, right, bottom))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_target_monitor_picks_primary_or_requested_index_with_fallback() {
        let monitors = vec![
            MonitorInfo {
                index: 0,
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
                is_primary: true,
            },
            MonitorInfo {
                index: 1,
                left: -1920,
                top: 0,
                right: 0,
                bottom: 1080,
                is_primary: false,
            },
        ];

        assert_eq!(resolve_target_monitor(&monitors, -1), monitors[0]);
        assert_eq!(resolve_target_monitor(&monitors, 0), monitors[0]);
        assert_eq!(resolve_target_monitor(&monitors, 1), monitors[1]);
        assert_eq!(resolve_target_monitor(&monitors, 99), monitors[0]);
        assert_eq!(monitors[0].tray_label(), "Display 1 (1920×1080)");
        assert_eq!(monitors[1].tray_label(), "Display 2 (1920×1080)");
    }

    #[test]
    fn project_monitors_handles_negative_horizontal_and_stacked_layouts() {
        let bounds = RectF::new(20.0, 10.0, 420.0, 170.0);

        let dual_neg = vec![
            MonitorInfo {
                index: 0,
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
                is_primary: true,
            },
            MonitorInfo {
                index: 1,
                left: -1920,
                top: 0,
                right: 0,
                bottom: 1080,
                is_primary: false,
            },
        ];
        let projected = project_monitors_into_box(&dual_neg, bounds);
        assert_eq!(projected.len(), 2);
        let (_, r0) = projected[0];
        let (_, r1) = projected[1];
        assert!(r1.right <= r0.left + 0.01);
        assert!((r0.width() - r1.width()).abs() < 0.01);
        assert!(r1.left >= bounds.left - 0.01 && r0.right <= bounds.right + 0.01);
        assert!(r0.top >= bounds.top - 0.01 && r0.bottom <= bounds.bottom + 0.01);

        let stacked = vec![
            MonitorInfo {
                index: 0,
                left: 0,
                top: 0,
                right: 2560,
                bottom: 1440,
                is_primary: true,
            },
            MonitorInfo {
                index: 1,
                left: 320,
                top: -1080,
                right: 2240,
                bottom: 0,
                is_primary: false,
            },
        ];
        let proj_stack = project_monitors_into_box(&stacked, bounds);
        assert_eq!(proj_stack.len(), 2);
        let (_, bottom_r) = proj_stack[0];
        let (_, top_r) = proj_stack[1];
        assert!(top_r.bottom <= bottom_r.top + 0.01);
        assert!(top_r.left > bottom_r.left);
        assert!(top_r.right < bottom_r.right);
        assert!(top_r.top >= bounds.top - 0.01 && bottom_r.bottom <= bounds.bottom + 0.01);
    }
}
