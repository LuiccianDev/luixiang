//! Windows clipboard listener (`WM_CLIPBOARDUPDATE`) and in-memory history.

use std::collections::VecDeque;
use std::ptr::copy_nonoverlapping;
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, EmptyClipboard, GetClipboardData,
    IsClipboardFormatAvailable, OpenClipboard, RemoveClipboardFormatListener, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};
use windows::Win32::System::Ole::{CF_DIB, CF_UNICODETEXT};

/// Registers a window for `WM_CLIPBOARDUPDATE` notifications.
#[derive(Debug, Default)]
pub struct ClipboardMonitor {
    hwnd: Option<HWND>,
    active: bool,
}

impl ClipboardMonitor {
    /// Enables or disables the Win32 clipboard format listener.
    pub fn set_enabled(&mut self, hwnd: HWND, enabled: bool) {
        if enabled && !self.active {
            if unsafe { AddClipboardFormatListener(hwnd) }.is_ok() {
                self.hwnd = Some(hwnd);
                self.active = true;
            }
        } else if !enabled && self.active {
            if let Some(h) = self.hwnd {
                let _ = unsafe { RemoveClipboardFormatListener(h) };
            }
            self.active = false;
        }
    }
}

impl Drop for ClipboardMonitor {
    fn drop(&mut self) {
        if self.active {
            if let Some(hwnd) = self.hwnd {
                let _ = unsafe { RemoveClipboardFormatListener(hwnd) };
            }
            self.active = false;
        }
    }
}

/// Reads plain UTF-16 text from the Windows clipboard if available.
pub fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    unsafe {
        if IsClipboardFormatAvailable(CF_UNICODETEXT.0 as u32).is_err() {
            return None;
        }
        if OpenClipboard(hwnd).is_err() {
            return None;
        }
        let result = (|| -> Option<String> {
            let handle: HANDLE = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

/// Reads raw `CF_DIB` bitmap bytes from the Windows clipboard if available.
pub fn read_clipboard_dib_bytes(hwnd: HWND) -> Option<Vec<u8>> {
    unsafe {
        if IsClipboardFormatAvailable(CF_DIB.0 as u32).is_err() {
            return None;
        }
        if OpenClipboard(hwnd).is_err() {
            return None;
        }
        let result = (|| -> Option<Vec<u8>> {
            let handle: HANDLE = GetClipboardData(CF_DIB.0 as u32).ok()?;
            let hglobal = HGLOBAL(handle.0);
            let byte_len = GlobalSize(hglobal);
            if byte_len < 40 {
                return None;
            }
            let ptr = GlobalLock(hglobal) as *const u8;
            if ptr.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(ptr, byte_len).to_vec();
            let _ = GlobalUnlock(hglobal);
            Some(bytes)
        })();
        let _ = CloseClipboard();
        result
    }
}

/// Writes plain UTF-16 text into the Windows clipboard.
pub fn write_clipboard_text(hwnd: HWND, text: &str) -> bool {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let byte_len = wide.len() * std::mem::size_of::<u16>();

    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return false;
        }
        let ok = (|| -> bool {
            if EmptyClipboard().is_err() {
                return false;
            }
            let Ok(hglobal) = GlobalAlloc(GMEM_MOVEABLE, byte_len) else {
                return false;
            };
            let ptr = GlobalLock(hglobal) as *mut u16;
            if ptr.is_null() {
                return false;
            }
            copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            let _ = GlobalUnlock(hglobal);
            SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(hglobal.0)).is_ok()
        })();
        let _ = CloseClipboard();
        ok
    }
}

/// Bounded recent clipboard text history.
#[derive(Debug, Clone)]
pub struct ClipboardHistory {
    max_items: usize,
    entries: VecDeque<String>,
}

impl ClipboardHistory {
    pub fn new(max_items: usize) -> Self {
        Self {
            max_items: max_items.max(1),
            entries: VecDeque::new(),
        }
    }

    pub fn push(&mut self, text: String) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        if self.entries.front().is_some_and(|top| top == trimmed) {
            return;
        }
        self.entries.push_front(trimmed.to_string());
        while self.entries.len() > self.max_items {
            self.entries.pop_back();
        }
    }

    pub fn set_max_items(&mut self, max_items: usize) {
        self.max_items = max_items.max(1);
        while self.entries.len() > self.max_items {
            self.entries.pop_back();
        }
    }

    pub fn entries(&self) -> &VecDeque<String> {
        &self.entries
    }
}
