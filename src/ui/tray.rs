//! System tray icon and popup menu (`Shell_NotifyIconW`).

use crate::config::settings::NOTCH_SIZE_LABELS;
use crate::config::Settings;
use crate::platform::{create_app_hicon, MonitorInfo};
use std::mem::size_of;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, LoadIconW,
    SetForegroundWindow, TrackPopupMenu, HICON, IDI_APPLICATION, MF_CHECKED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_USER,
};

pub const WM_TRAYICON: u32 = WM_USER + 9;

pub const CMD_SETTINGS: usize = 1001;
pub const CMD_TOGGLE_STARTUP: usize = 1002;
pub const CMD_TOGGLE_MASCOT: usize = 1003;
pub const CMD_TOGGLE_MINIMAL: usize = 1004;
pub const CMD_NOTCH_SIZE_BASE: usize = 1010;
pub const CMD_NOTCH_SIZE_LAST: usize = CMD_NOTCH_SIZE_BASE + 4;
pub const CMD_DISPLAY_MAIN: usize = 1018;
pub const CMD_DISPLAY_BASE: usize = 1030;
pub const CMD_DISPLAY_LAST: usize = CMD_DISPLAY_BASE + 31;
pub const CMD_ABOUT: usize = 1020;
pub const CMD_EXIT: usize = 1021;

#[derive(Debug, Default)]
pub struct TrayIcon {
    hwnd: Option<HWND>,
    icon: Option<HICON>,
    added: bool,
}

impl TrayIcon {
    pub fn add(&mut self, hwnd: HWND) {
        if self.added {
            return;
        }
        let owned_icon = create_app_hicon(32);
        let hicon = owned_icon
            .unwrap_or_else(|| unsafe { LoadIconW(None, IDI_APPLICATION).unwrap_or_default() });
        let mut nid = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAYICON,
            hIcon: hicon,
            ..Default::default()
        };

        let tip: Vec<u16> = "Luixiang".encode_utf16().collect();
        let copy_len = tip.len().min(nid.szTip.len().saturating_sub(1));
        nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

        if unsafe { Shell_NotifyIconW(NIM_ADD, &nid) }.as_bool() {
            self.hwnd = Some(hwnd);
            self.icon = owned_icon;
            self.added = true;
        } else if let Some(icon) = owned_icon {
            let _ = unsafe { DestroyIcon(icon) };
        }
    }

    pub fn show_context_menu(&self, hwnd: HWND, settings: &Settings, monitors: &[MonitorInfo]) {
        let lang = settings.app_lang();
        unsafe {
            let Ok(menu) = CreatePopupMenu() else {
                return;
            };
            append_menu_str(menu, MF_STRING, CMD_SETTINGS, lang.tr("Settings...", "Ajustes..."));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

            let startup_flag = if settings.start_with_windows {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            let mascot_flag = if settings.mascot_enabled {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            let minimal_flag = if settings.minimal_notch {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };

            append_menu_str(
                menu,
                MF_STRING | startup_flag,
                CMD_TOGGLE_STARTUP,
                lang.tr("Start with Windows", "Iniciar con Windows"),
            );
            append_menu_str(
                menu,
                MF_STRING | mascot_flag,
                CMD_TOGGLE_MASCOT,
                lang.tr("Luixiang Mascot", "Mascota Luixiang"),
            );
            append_menu_str(
                menu,
                MF_STRING | minimal_flag,
                CMD_TOGGLE_MINIMAL,
                lang.tr("Minimal notch", "Notch minimalista"),
            );

            if let Ok(size_menu) = CreatePopupMenu() {
                for (idx, label) in NOTCH_SIZE_LABELS.iter().enumerate() {
                    let check = if settings.notch_size_index as usize == idx {
                        MF_CHECKED
                    } else {
                        MF_UNCHECKED
                    };
                    append_menu_str(
                        size_menu,
                        MF_STRING | check,
                        CMD_NOTCH_SIZE_BASE + idx,
                        label,
                    );
                }
                append_menu_str(
                    menu,
                    MF_POPUP,
                    size_menu.0 as usize,
                    lang.tr("Notch size", "Tamaño del notch"),
                );
            }

            if let Ok(display_menu) = CreatePopupMenu() {
                let main_check = if settings.display_index < 0 {
                    MF_CHECKED
                } else {
                    MF_UNCHECKED
                };
                append_menu_str(
                    display_menu,
                    MF_STRING | main_check,
                    CMD_DISPLAY_MAIN,
                    lang.tr("Main display", "Pantalla principal"),
                );
                for mon in monitors.iter().take(32) {
                    let check = if settings.display_index == mon.index as i32 {
                        MF_CHECKED
                    } else {
                        MF_UNCHECKED
                    };
                    append_menu_str(
                        display_menu,
                        MF_STRING | check,
                        CMD_DISPLAY_BASE + mon.index,
                        &mon.tray_label(),
                    );
                }
                append_menu_str(
                    menu,
                    MF_POPUP,
                    display_menu.0 as usize,
                    lang.tr("Display", "Pantalla"),
                );
            }

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            append_menu_str(
                menu,
                MF_STRING,
                CMD_ABOUT,
                lang.tr("About Luixiang", "Acerca de Luixiang"),
            );
            append_menu_str(menu, MF_STRING, CMD_EXIT, lang.tr("Exit", "Salir"));

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, None);
            let _ = DestroyMenu(menu);
        }
    }

    pub fn remove(&mut self) {
        if let Some(hwnd) = self.hwnd.take() {
            if self.added {
                let nid = NOTIFYICONDATAW {
                    cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                    hWnd: hwnd,
                    uID: 1,
                    ..Default::default()
                };
                let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &nid) };
                self.added = false;
            }
        }
        if let Some(icon) = self.icon.take() {
            let _ = unsafe { DestroyIcon(icon) };
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        self.remove();
    }
}

unsafe fn append_menu_str(
    menu: windows::Win32::UI::WindowsAndMessaging::HMENU,
    flags: windows::Win32::UI::WindowsAndMessaging::MENU_ITEM_FLAGS,
    id: usize,
    text: &str,
) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let _ = AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr()));
}
