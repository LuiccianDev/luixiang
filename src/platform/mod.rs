//! Windows OS platform abstractions (single instance, DPAPI, hotkeys, clipboard, power, local services).

pub mod audio;
pub mod bluetooth;
pub mod clipboard;
pub mod clock;
pub mod display;
pub mod dpapi;
pub mod gemini;
pub mod hotkeys;
pub mod icon;
pub mod lyrics;
pub mod notifications;
pub mod ocr;
pub mod power;
pub mod services;
pub mod smtc;
pub mod system;

#[allow(unused_imports)]
pub use audio::{AudioController, AudioSnapshot};
#[allow(unused_imports)]
pub use bluetooth::{poll_connected_headset, BluetoothHeadset};
#[allow(unused_imports)]
pub use clipboard::{read_clipboard_dib_bytes, ClipboardHistory, ClipboardMonitor};
#[allow(unused_imports)]
pub use clock::LocalClock;
#[allow(unused_imports)]
pub use display::{
    enumerate_monitors, project_monitors_into_box, resolve_target_monitor, MonitorInfo,
};
#[allow(unused_imports)]
pub use dpapi::{protect_bytes, unprotect_bytes};
#[allow(unused_imports)]
pub use gemini::{
    ask_gemini, clear_gemini_api_key, has_gemini_api_key, load_gemini_api_key,
    save_gemini_api_key, GEMINI_ENDPOINT,
};
#[allow(unused_imports)]
pub use hotkeys::{HotkeyManager, HOTKEY_AI, HOTKEY_OCR};
#[allow(unused_imports)]
pub use icon::{build_ico_bytes, create_app_hicon, icon_bitmap_128, render_icon_bgra, write_ico_file};
#[allow(unused_imports)]
pub use lyrics::{
    build_lrclib_get_url, build_lrclib_search_url, clean_track_query,
    extract_synced_lyrics_from_json, fetch_synced_lyrics, parse_lrc_lines, percent_encode_query,
    ALLOWED_LRCLIB_HOSTS, MAX_LYRICS_BODY_BYTES,
};
#[allow(unused_imports)]
pub use notifications::{parse_toast_texts, ToastDeduplicator, ToastListener};
#[allow(unused_imports)]
pub use ocr::{build_bmp_from_dib, ocr_available, run_ocr_on_bmp_bytes};
#[allow(unused_imports)]
pub use power::BatteryStatus;
#[allow(unused_imports)]
pub use services::{ServiceBridge, ServiceCommand, ServiceEvent, WM_APP_SERVICE_EVENT};
#[allow(unused_imports)]
pub use smtc::{compute_timeline_secs, AlbumArtwork, MediaSnapshot, SmtcClient};
#[allow(unused_imports)]
pub use system::{
    is_fullscreen_on_monitor, lang_id_to_label, play_chime, query_caps_lock_on,
    query_keyboard_layout_label, rect_covers_monitor, set_start_with_windows,
};

use windows::core::{w, Error};
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows::Win32::System::Threading::CreateMutexW;

/// Ensures only one instance of the desktop notch runs per user session.
pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl SingleInstanceGuard {
    /// Acquires the named mutex `Local\Luixiang.SingleInstance`.
    /// Returns `Ok(None)` if another instance is already running.
    pub fn acquire() -> windows::core::Result<Option<Self>> {
        let handle = unsafe { CreateMutexW(None, true, w!("Local\\Luixiang.SingleInstance"))? };
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let _ = unsafe { CloseHandle(handle) };
            return Ok(None);
        }
        Ok(Some(Self { handle }))
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            let _ = unsafe { CloseHandle(self.handle) };
        }
    }
}

/// Helper to build a `windows::core::Error` from the last Win32 error if needed.
pub fn last_error() -> Error {
    Error::from_win32()
}
