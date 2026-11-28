//! Global hotkey registration (`Ctrl+Alt+Space`, `Ctrl+Alt+T`).

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_SPACE, VK_T,
};

/// Hotkey ID for Ask/AI assistant (`Ctrl + Alt + Space`).
pub const HOTKEY_AI: i32 = 0x4E41;
/// Hotkey ID for Smart OCR (`Ctrl + Alt + T`).
pub const HOTKEY_OCR: i32 = 0x4E42;

/// Tracks registered global hotkeys and unregisters them on drop.
#[derive(Debug, Default)]
pub struct HotkeyManager {
    hwnd: Option<HWND>,
    registered_ids: Vec<i32>,
}

impl HotkeyManager {
    /// Registers default global hotkeys on the target window.
    pub fn register_defaults(&mut self, hwnd: HWND) {
        self.hwnd = Some(hwnd);
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;

        if unsafe { RegisterHotKey(hwnd, HOTKEY_AI, mods, VK_SPACE.0 as u32) }.is_ok() {
            self.registered_ids.push(HOTKEY_AI);
        }
        if unsafe { RegisterHotKey(hwnd, HOTKEY_OCR, mods, VK_T.0 as u32) }.is_ok() {
            self.registered_ids.push(HOTKEY_OCR);
        }
    }

    /// Unregisters all registered hotkeys.
    pub fn unregister_all(&mut self) {
        if let Some(hwnd) = self.hwnd {
            for id in self.registered_ids.drain(..) {
                let _ = unsafe { UnregisterHotKey(hwnd, id) };
            }
        }
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        self.unregister_all();
    }
}
