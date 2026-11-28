use crate::platform::display::MonitorInfo;

use windows::core::w;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, HWND, RECT};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, GetKeyboardLayout, VK_CAPITAL};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, IsIconic, IsWindowVisible,
    GWL_STYLE, MB_OK, WS_CAPTION,
};

pub fn set_start_with_windows(enabled: bool) -> Result<(), String> {
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut hkey,
            None,
        )
    };
    if status.is_err() {
        return Err(format!("failed to open Run registry key: {status:?}"));
    }

    let result = if enabled {
        match std::env::current_exe() {
            Ok(exe_path) => {
                let quoted = format!("\"{}\"", exe_path.display());
                let mut wide: Vec<u16> = quoted.encode_utf16().collect();
                wide.push(0);
                let bytes = unsafe {
                    std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2)
                };
                let set_status =
                    unsafe { RegSetValueExW(hkey, w!("Luixiang"), 0, REG_SZ, Some(bytes)) };
                if set_status.is_ok() {
                    Ok(())
                } else {
                    Err(format!("failed to write Run registry value: {set_status:?}"))
                }
            }
            Err(e) => Err(format!("failed to resolve current executable path: {e}")),
        }
    } else {
        let del_status = unsafe { RegDeleteValueW(hkey, w!("Luixiang")) };
        if del_status.is_ok() || del_status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(format!("failed to delete Run registry value: {del_status:?}"))
        }
    };

    let _ = unsafe { RegCloseKey(hkey) };
    result
}

pub fn rect_covers_monitor(fg: RECT, mon: MonitorInfo) -> bool {
    fg.left <= mon.left && fg.top <= mon.top && fg.right >= mon.right && fg.bottom >= mon.bottom
}

fn is_ignored_fullscreen_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "LuixiangNotchWindow"
            | "LuixiangSettingsWindow"
    )
}

fn is_titled_window_style(style: u32) -> bool {
    (style & WS_CAPTION.0) != 0
}

pub fn is_fullscreen_on_monitor(mon: MonitorInfo, ignore_hwnds: &[HWND]) -> bool {
    let fg = unsafe { GetForegroundWindow() };
    if fg.0.is_null() || ignore_hwnds.contains(&fg) {
        return false;
    }
    if !unsafe { IsWindowVisible(fg) }.as_bool() || unsafe { IsIconic(fg) }.as_bool() {
        return false;
    }
    // Normal titled maximized windows (e.g. browser/IDE with auto-hide taskbar) must not hide the notch.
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
    rect_covers_monitor(fg_rect, mon)
}

pub fn query_caps_lock_on() -> bool {
    (unsafe { GetKeyState(VK_CAPITAL.0 as i32) } & 1) != 0
}

pub fn lang_id_to_label(lang_id: u16) -> String {
    let primary = lang_id & 0x03FF;
    match primary {
        0x09 => "ENG".to_string(),
        0x0A => "ESP".to_string(),
        0x0C => "FRA".to_string(),
        0x07 => "DEU".to_string(),
        0x16 => "POR".to_string(),
        0x11 => "JPN".to_string(),
        _ => format!("L{primary:02X}"),
    }
}

pub fn query_keyboard_layout_label() -> String {
    let hkl = unsafe { GetKeyboardLayout(0) };
    let lang_id = ((hkl.0 as usize) & 0xFFFF) as u16;
    lang_id_to_label(lang_id)
}

pub fn play_chime() {
    let _ = unsafe { MessageBeep(MB_OK) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_primary_language_ids_and_unknown_fallback() {
        assert_eq!(lang_id_to_label(0x0409), "ENG");
        assert_eq!(lang_id_to_label(0x0809), "ENG");
        assert_eq!(lang_id_to_label(0x0C0A), "ESP");
        assert_eq!(lang_id_to_label(0x040C), "FRA");
        assert_eq!(lang_id_to_label(0x0407), "DEU");
        assert_eq!(lang_id_to_label(0x0416), "POR");
        assert_eq!(lang_id_to_label(0x0411), "JPN");
        assert_eq!(lang_id_to_label(0x0419), "L19");
    }

    #[test]
    fn rect_covers_monitor_detects_exact_and_oversized_on_target_monitor_only() {
        let mon1 = MonitorInfo {
            index: 0,
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
            is_primary: true,
        };
        let mon2 = MonitorInfo {
            index: 1,
            left: 1920,
            top: 385,
            right: 3840,
            bottom: 1465,
            is_primary: false,
        };

        let exact_mon1 = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert!(rect_covers_monitor(exact_mon1, mon1));
        assert!(!rect_covers_monitor(exact_mon1, mon2));

        let exact_mon2 = RECT {
            left: 1920,
            top: 385,
            right: 3840,
            bottom: 1465,
        };
        assert!(rect_covers_monitor(exact_mon2, mon2));
        assert!(!rect_covers_monitor(exact_mon2, mon1));

        let oversized_mon2 = RECT {
            left: 1912,
            top: 377,
            right: 3848,
            bottom: 1473,
        };
        assert!(rect_covers_monitor(oversized_mon2, mon2));

        let maximized_with_taskbar = RECT {
            left: 1920,
            top: 385,
            right: 3840,
            bottom: 1425,
        };
        assert!(!rect_covers_monitor(maximized_with_taskbar, mon2));
    }

    #[test]
    fn ignored_fullscreen_classes_filter_shell_and_own_windows() {
        assert!(is_ignored_fullscreen_class("Progman"));
        assert!(is_ignored_fullscreen_class("WorkerW"));
        assert!(is_ignored_fullscreen_class("Shell_TrayWnd"));
        assert!(is_ignored_fullscreen_class("Shell_SecondaryTrayWnd"));
        assert!(is_ignored_fullscreen_class("LuixiangNotchWindow"));
        assert!(is_ignored_fullscreen_class("LuixiangSettingsWindow"));
        assert!(!is_ignored_fullscreen_class("Chrome_WidgetWin_1"));
    }

    #[test]
    fn titled_window_style_is_filtered_from_fullscreen_detection() {
        assert!(is_titled_window_style(WS_CAPTION.0));
        assert!(!is_titled_window_style(0));
    }
}
