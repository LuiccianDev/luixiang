//! Native Windows Dictation Text Injection (Wispr-Flow-style hybrid strategy)
//!
//! Injects transcribed dictation directly into the active external Windows text field
//! (WhatsApp, Word, Instagram, Chrome, VS Code, Notion, Warp, etc.) without requiring
//! manual Ctrl+C / Ctrl+V:
//! - Detects whether an external editable text control has keyboard focus via Windows
//!   UI Automation (`IUIAutomation::GetFocusedElement`) with `GetGUIThreadInfo` caret fallback.
//! - Never injects into Luixiang's own process window.
//! - Uses `SendInput` + `KEYEVENTF_UNICODE` for short single-line phrases (<= 80 chars)
//!   so the clipboard is untouched.
//! - Uses Atomic Paste + Restore (`Ctrl+V` with `ExcludeClipboardContentFromMonitorProcessing`
//!   + `CanIncludeInClipboardHistory = 0`) for long or multi-line dictations so 500+ word
//!   transcripts paste instantaneously without triggering accidental Enter presses in chats
//!   and without clobbering the user's previous clipboard.
//! - Safely falls back to copying to the clipboard when no editable field is focused.

use serde::{Deserialize, Serialize};

/// Threshold (in Unicode scalar values) below which single-line text is typed directly via
/// `KEYEVENTF_UNICODE` instead of Atomic Paste + Restore.
pub const UNICODE_DIRECT_MAX_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DictationInjectionMethod {
    Unicode,
    PasteRestore,
    ClipboardOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DictationInjectResult {
    pub injected: bool,
    pub method: DictationInjectionMethod,
    pub copied_to_clipboard: bool,
    pub target_label: Option<String>,
    pub reason: String,
}

/// Pure strategy selector used both in production and unit tests.
pub fn select_injection_method(text: &str, editable_focus: bool) -> DictationInjectionMethod {
    if !editable_focus {
        return DictationInjectionMethod::ClipboardOnly;
    }
    let has_newline = text.contains('\n') || text.contains('\r');
    let char_count = text.chars().count();
    if !has_newline && char_count <= UNICODE_DIRECT_MAX_CHARS {
        DictationInjectionMethod::Unicode
    } else {
        DictationInjectionMethod::PasteRestore
    }
}

/// Normalizes line endings so pasted text does not emit double newlines on Windows editors.
pub fn normalize_injection_text(raw: &str) -> String {
    raw.trim().replace("\r\n", "\n").replace('\r', "\n")
}

/// Entry point called from Tauri IPC (`run_blocking_ipc`).
pub fn inject_dictation_text(
    raw_text: &str,
    keep_clipboard_backup: bool,
) -> DictationInjectResult {
    let text = normalize_injection_text(raw_text);
    if text.is_empty() {
        return DictationInjectResult {
            injected: false,
            method: DictationInjectionMethod::ClipboardOnly,
            copied_to_clipboard: false,
            target_label: None,
            reason: "empty_text".to_string(),
        };
    }

    #[cfg(target_os = "windows")]
    {
        inject_dictation_text_windows(&text, keep_clipboard_backup)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = keep_clipboard_backup;
        DictationInjectResult {
            injected: false,
            method: DictationInjectionMethod::ClipboardOnly,
            copied_to_clipboard: false,
            target_label: None,
            reason: "unsupported_platform".to_string(),
        }
    }
}

#[cfg(target_os = "windows")]
#[derive(Debug, Clone)]
struct EditableFocusInfo {
    is_editable: bool,
    target_label: Option<String>,
    reason: &'static str,
}

#[cfg(target_os = "windows")]
fn inject_dictation_text_windows(
    text: &str,
    keep_clipboard_backup: bool,
) -> DictationInjectResult {
    let own_pid = std::process::id();
    let focus = detect_external_editable_focus(own_pid);
    let method = select_injection_method(text, focus.is_editable);

    match method {
        DictationInjectionMethod::ClipboardOnly => {
            let copied = write_clipboard_unicode_text(text, false).is_ok();
            DictationInjectResult {
                injected: false,
                method,
                copied_to_clipboard: copied,
                target_label: focus.target_label,
                reason: focus.reason.to_string(),
            }
        }
        DictationInjectionMethod::Unicode => {
            wait_for_modifiers_release(150);
            let typed = send_unicode_text(text);
            let mut copied = false;
            if keep_clipboard_backup || !typed {
                copied = write_clipboard_unicode_text(text, false).is_ok();
            }
            DictationInjectResult {
                injected: typed,
                method: if typed {
                    DictationInjectionMethod::Unicode
                } else {
                    DictationInjectionMethod::ClipboardOnly
                },
                copied_to_clipboard: copied,
                target_label: focus.target_label,
                reason: if typed {
                    "injected_unicode".to_string()
                } else {
                    "send_input_failed".to_string()
                },
            }
        }
        DictationInjectionMethod::PasteRestore => {
            wait_for_modifiers_release(150);
            match inject_via_atomic_paste(text, keep_clipboard_backup) {
                Ok(copied_kept) => DictationInjectResult {
                    injected: true,
                    method: DictationInjectionMethod::PasteRestore,
                    copied_to_clipboard: copied_kept,
                    target_label: focus.target_label,
                    reason: "injected_paste_restore".to_string(),
                },
                Err(_) => {
                    let copied = write_clipboard_unicode_text(text, false).is_ok();
                    DictationInjectResult {
                        injected: false,
                        method: DictationInjectionMethod::ClipboardOnly,
                        copied_to_clipboard: copied,
                        target_label: focus.target_label,
                        reason: "atomic_paste_failed".to_string(),
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn detect_external_editable_focus(own_pid: u32) -> EditableFocusInfo {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern, IUIAutomationValuePattern,
        UIA_ComboBoxControlTypeId, UIA_DocumentControlTypeId, UIA_EditControlTypeId,
        UIA_TextPatternId, UIA_ValuePatternId,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetGUIThreadInfo, GetWindowTextLengthW, GetWindowTextW,
        GetWindowThreadProcessId, GUITHREADINFO,
    };

    let fg_hwnd = unsafe { GetForegroundWindow() };
    if fg_hwnd.0.is_null() {
        return EditableFocusInfo {
            is_editable: false,
            target_label: None,
            reason: "no_foreground_window",
        };
    }

    let mut fg_pid: u32 = 0;
    let fg_thread = unsafe { GetWindowThreadProcessId(fg_hwnd, Some(&mut fg_pid)) };
    if fg_pid == own_pid {
        return EditableFocusInfo {
            is_editable: false,
            target_label: None,
            reason: "own_window_focused",
        };
    }

    // Read foreground window title as human-friendly fallback label.
    let window_title = unsafe {
        let len = GetWindowTextLengthW(fg_hwnd);
        if len > 0 {
            let mut buf = vec![0u16; (len as usize) + 1];
            let copied = GetWindowTextW(fg_hwnd, &mut buf);
            if copied > 0 {
                let s = String::from_utf16_lossy(&buf[..copied as usize]);
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    Some(trimmed.chars().take(48).collect::<String>())
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    };

    // 1. Primary detection: Windows UI Automation (handles Chromium, Electron, WhatsApp, Word, Instagram, VS Code).
    let com_hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let should_uninit = com_hr.is_ok();
    let uia_result: Option<EditableFocusInfo> = (|| {
        let automation: IUIAutomation =
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()? };
        let focused = unsafe { automation.GetFocusedElement().ok()? };

        let enabled = unsafe { focused.CurrentIsEnabled().ok()?.as_bool() };
        if !enabled {
            return Some(EditableFocusInfo {
                is_editable: false,
                target_label: window_title.clone(),
                reason: "focused_control_disabled",
            });
        }

        let control_type = unsafe { focused.CurrentControlType().ok()? };
        let elem_name = unsafe {
            focused
                .CurrentName()
                .ok()
                .map(|b| b.to_string())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .map(|s| s.chars().take(48).collect::<String>())
        };
        let label = elem_name.or_else(|| window_title.clone());

        // Check ValuePattern read-only state if available.
        let value_pattern_res =
            unsafe { focused.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId) };
        let has_writable_value = match value_pattern_res {
            Ok(vp) => unsafe { !vp.CurrentIsReadOnly().map(|b| b.as_bool()).unwrap_or(true) },
            Err(_) => false,
        };

        let has_text_pattern = unsafe {
            focused
                .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                .is_ok()
        };

        let is_edit_control = control_type == UIA_EditControlTypeId
            || control_type == UIA_DocumentControlTypeId
            || control_type == UIA_ComboBoxControlTypeId;

        if has_writable_value || (is_edit_control && has_text_pattern) || is_edit_control {
            // If ValuePattern explicitly marked it read-only, respect that.
            if let Ok(vp) = unsafe {
                focused.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            } {
                if unsafe { vp.CurrentIsReadOnly().map(|b| b.as_bool()).unwrap_or(false) } {
                    return Some(EditableFocusInfo {
                        is_editable: false,
                        target_label: label,
                        reason: "focused_control_readonly",
                    });
                }
            }
            return Some(EditableFocusInfo {
                is_editable: true,
                target_label: label,
                reason: "uia_editable_focus",
            });
        }

        // Some Electron/web rich editors expose TextPattern + keyboard focus on custom controls.
        let kb_focusable = unsafe {
            focused
                .CurrentIsKeyboardFocusable()
                .map(|b| b.as_bool())
                .unwrap_or(false)
        };
        if has_text_pattern && kb_focusable {
            return Some(EditableFocusInfo {
                is_editable: true,
                target_label: label,
                reason: "uia_text_pattern_focus",
            });
        }

        None
    })();
    if should_uninit {
        unsafe { CoUninitialize() };
    }

    if let Some(info) = uia_result {
        return info;
    }

    // 2. Fallback: classic Win32 caret check via GetGUIThreadInfo.
    let mut gti = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetGUIThreadInfo(fg_thread, &mut gti).is_ok() } && !gti.hwndCaret.0.is_null() {
        return EditableFocusInfo {
            is_editable: true,
            target_label: window_title,
            reason: "win32_caret_focus",
        };
    }

    EditableFocusInfo {
        is_editable: false,
        target_label: window_title,
        reason: "no_editable_focus",
    }
}

#[cfg(target_os = "windows")]
fn wait_for_modifiers_release(max_wait_ms: u64) {
    use std::time::{Duration, Instant};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };

    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    let keys = [
        VK_MENU.0 as i32,
        VK_CONTROL.0 as i32,
        VK_SHIFT.0 as i32,
        VK_LWIN.0 as i32,
        VK_RWIN.0 as i32,
    ];
    while Instant::now() < deadline {
        let any_down = keys
            .iter()
            .any(|&vk| unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 });
        if !any_down {
            return;
        }
        std::thread::sleep(Duration::from_millis(12));
    }
}

#[cfg(target_os = "windows")]
fn send_unicode_text(text: &str) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VIRTUAL_KEY,
    };

    let units: Vec<u16> = text.encode_utf16().collect();
    if units.is_empty() {
        return false;
    }

    let mut inputs: Vec<INPUT> = Vec::with_capacity(units.len() * 2);
    for code_unit in units {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code_unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }

    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    sent == inputs.len() as u32
}

#[cfg(target_os = "windows")]
fn send_ctrl_v() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VK_CONTROL, VK_V,
    };

    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_V,
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_V,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_CONTROL,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];

    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    sent == inputs.len() as u32
}

#[cfg(target_os = "windows")]
fn inject_via_atomic_paste(text: &str, keep_clipboard_backup: bool) -> Result<bool, String> {
    use std::time::Duration;
    use windows::Win32::System::DataExchange::GetClipboardSequenceNumber;

    let previous_text = if keep_clipboard_backup {
        None
    } else {
        read_clipboard_unicode_text()
    };

    write_clipboard_unicode_text(text, !keep_clipboard_backup)?;
    let seq_after_write = unsafe { GetClipboardSequenceNumber() };

    // Brief settle so target app sees the updated clipboard before Ctrl+V.
    std::thread::sleep(Duration::from_millis(18));

    if !send_ctrl_v() {
        return Err("SendInput Ctrl+V failed".to_string());
    }

    if !keep_clipboard_backup {
        // Allow target app (Word / Electron / Chrome) time to consume CF_UNICODETEXT.
        std::thread::sleep(Duration::from_millis(120));
        let current_seq = unsafe { GetClipboardSequenceNumber() };
        if current_seq == seq_after_write {
            if let Some(prev) = previous_text {
                let _ = write_clipboard_unicode_text(&prev, true);
            }
        }
        Ok(false)
    } else {
        Ok(true)
    }
}

#[cfg(target_os = "windows")]
fn open_clipboard_with_retry() -> bool {
    use std::time::Duration;
    use windows::Win32::System::DataExchange::OpenClipboard;

    for _ in 0..8 {
        if unsafe { OpenClipboard(None).is_ok() } {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[cfg(target_os = "windows")]
fn read_clipboard_unicode_text() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData};
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};

    const CF_UNICODETEXT_ID: u32 = 13;

    if !open_clipboard_with_retry() {
        return None;
    }

    let result = (|| unsafe {
        let handle = GetClipboardData(CF_UNICODETEXT_ID).ok()?;
        let hglobal = HGLOBAL(handle.0);
        let ptr = GlobalLock(hglobal) as *const u16;
        if ptr.is_null() {
            return None;
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
            if len > 2_000_000 {
                break;
            }
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let text = String::from_utf16_lossy(slice);
        let _ = GlobalUnlock(hglobal);
        Some(text)
    })();

    unsafe {
        let _ = CloseClipboard();
    }
    result
}

#[cfg(target_os = "windows")]
fn write_clipboard_unicode_text(text: &str, conceal_from_history: bool) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    const CF_UNICODETEXT_ID: u32 = 13;

    if !open_clipboard_with_retry() {
        return Err("Unable to open Windows clipboard".to_string());
    }

    let write_res = (|| -> Result<(), String> {
        unsafe {
            EmptyClipboard().map_err(|e| format!("EmptyClipboard failed: {e}"))?;

            let mut utf16: Vec<u16> = text.encode_utf16().collect();
            utf16.push(0);
            let byte_len = utf16.len() * std::mem::size_of::<u16>();

            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len)
                .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
            let dst = GlobalLock(hmem) as *mut u16;
            if dst.is_null() {
                return Err("GlobalLock failed".to_string());
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
            let _ = GlobalUnlock(hmem);

            SetClipboardData(CF_UNICODETEXT_ID, HANDLE(hmem.0))
                .map_err(|e| format!("SetClipboardData failed: {e}"))?;

            if conceal_from_history {
                // Mark transient injection clipboard content so Windows Win+V and Luixiang's
                // clipboard monitor skip it.
                for fmt_name in [
                    "ExcludeClipboardContentFromMonitorProcessing\0",
                    "CanIncludeInClipboardHistory\0",
                ] {
                    let wide: Vec<u16> = fmt_name.encode_utf16().collect();
                    let fmt_id = RegisterClipboardFormatW(PCWSTR(wide.as_ptr()));
                    if fmt_id != 0 {
                        if let Ok(flag_mem) = GlobalAlloc(GMEM_MOVEABLE, std::mem::size_of::<u32>())
                        {
                            let ptr = GlobalLock(flag_mem) as *mut u32;
                            if !ptr.is_null() {
                                *ptr = 0u32;
                                let _ = GlobalUnlock(flag_mem);
                                let _ = SetClipboardData(fmt_id, HANDLE(flag_mem.0));
                            }
                        }
                    }
                }
            }
            Ok(())
        }
    })();

    unsafe {
        let _ = CloseClipboard();
    }
    write_res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_clipboard_only_when_no_editable_focus() {
        assert_eq!(
            select_injection_method("hola mundo", false),
            DictationInjectionMethod::ClipboardOnly
        );
    }

    #[test]
    fn selects_unicode_for_short_single_line_text() {
        assert_eq!(
            select_injection_method("Hola, ¿cómo estás hoy?", true),
            DictationInjectionMethod::Unicode
        );
    }

    #[test]
    fn selects_paste_restore_for_long_or_multiline_text() {
        let long_text = "a".repeat(UNICODE_DIRECT_MAX_CHARS + 1);
        assert_eq!(
            select_injection_method(&long_text, true),
            DictationInjectionMethod::PasteRestore
        );
        assert_eq!(
            select_injection_method("línea uno\nlínea dos", true),
            DictationInjectionMethod::PasteRestore
        );
    }

    #[test]
    fn normalizes_crlf_and_trims_whitespace() {
        assert_eq!(
            normalize_injection_text("  hola\r\nmundo\r!  "),
            "hola\nmundo\n!"
        );
    }

    #[test]
    fn empty_text_returns_non_injected_result() {
        let res = inject_dictation_text("   \n  ", false);
        assert!(!res.injected);
        assert_eq!(res.reason, "empty_text");
    }
}
