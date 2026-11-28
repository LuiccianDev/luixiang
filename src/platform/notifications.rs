use std::time::{Duration, Instant};

use windows::core::VARIANT;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ControlTypePropertyId,
    UIA_TextControlTypeId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, IsWindowVisible,
};

const DEFAULT_TOAST_COOLDOWN: Duration = Duration::from_secs(15);

fn is_toast_chrome_label(lower: &str) -> bool {
    matches!(
        lower,
        "close"
            | "dismiss"
            | "cerrar"
            | "descartar"
            | "settings"
            | "configuración"
            | "configuracion"
            | "notification"
            | "nueva notificación"
            | "nueva notificacion"
            | "new notification"
            | "more options"
            | "más opciones"
            | "mas opciones"
            | "expand"
            | "expandir"
            | "collapse"
            | "contraer"
    )
}

pub fn parse_toast_texts(texts: &[String]) -> Option<(String, String, String)> {
    let mut cleaned: Vec<String> = Vec::new();
    for raw in texts {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_lowercase();
        if is_toast_chrome_label(&lower) {
            continue;
        }
        if cleaned.last().map(|prev| prev.as_str()) == Some(trimmed) {
            continue;
        }
        cleaned.push(trimmed.to_string());
    }

    match cleaned.len() {
        0 => None,
        1 => Some(("Windows".to_string(), cleaned.remove(0), String::new())),
        2 => {
            let mut it = cleaned.into_iter();
            let title = it.next().unwrap_or_default();
            let body = it.next().unwrap_or_default();
            Some(("Windows".to_string(), title, body))
        }
        _ => {
            let mut it = cleaned.into_iter();
            let app = it.next().unwrap_or_default();
            let title = it.next().unwrap_or_default();
            let body = it.next().unwrap_or_default();
            Some((app, title, body))
        }
    }
}

pub struct ToastDeduplicator {
    cooldown: Duration,
    recent: Vec<((String, String, String), Instant)>,
}

impl ToastDeduplicator {
    pub fn new(cooldown: Duration) -> Self {
        Self {
            cooldown,
            recent: Vec::new(),
        }
    }

    pub fn should_emit(&mut self, key: &(String, String, String), now: Instant) -> bool {
        self.recent
            .retain(|(_, seen_at)| now.saturating_duration_since(*seen_at) < self.cooldown);
        if self.recent.iter().any(|(existing, _)| existing == key) {
            return false;
        }
        self.recent.push((key.clone(), now));
        true
    }
}

impl Default for ToastDeduplicator {
    fn default() -> Self {
        Self::new(DEFAULT_TOAST_COOLDOWN)
    }
}

pub struct ToastListener {
    automation: Option<IUIAutomation>,
    dedup: ToastDeduplicator,
}

impl ToastListener {
    pub fn init() -> Self {
        let automation =
            unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok();
        Self {
            automation,
            dedup: ToastDeduplicator::default(),
        }
    }

    pub fn poll(&mut self) -> Vec<(String, String, String)> {
        let windows = find_visible_toast_windows();
        if windows.is_empty() {
            return Vec::new();
        }
        if self.automation.is_none() {
            self.automation =
                unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok();
        }
        let Some(automation) = &self.automation else {
            return Vec::new();
        };

        let now = Instant::now();
        let mut emitted = Vec::new();
        for hwnd in windows {
            let texts = extract_uia_texts(automation, hwnd);
            if let Some(parsed) = parse_toast_texts(&texts) {
                if self.dedup.should_emit(&parsed, now) {
                    emitted.push(parsed);
                }
            }
        }
        emitted
    }
}

fn is_toast_window_title(title: &str) -> bool {
    let lower = title.to_lowercase();
    lower.contains("notification")
        || lower.contains("notificación")
        || lower.contains("notificacion")
}

fn find_visible_toast_windows() -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    let ptr = &mut found as *mut Vec<HWND>;
    unsafe {
        let _ = EnumWindows(Some(enum_toast_window_proc), LPARAM(ptr as isize));
    }
    found
}

unsafe extern "system" fn enum_toast_window_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let mut class_buf = [0u16; 128];
    let class_len = GetClassNameW(hwnd, &mut class_buf);
    if class_len <= 0 {
        return BOOL(1);
    }
    let class_name = String::from_utf16_lossy(&class_buf[..class_len as usize]);
    if class_name != "Windows.UI.Core.CoreWindow" {
        return BOOL(1);
    }

    let mut title_buf = [0u16; 256];
    let title_len = GetWindowTextW(hwnd, &mut title_buf);
    if title_len <= 0 {
        return BOOL(1);
    }
    let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
    if is_toast_window_title(&title) {
        let list = &mut *(lparam.0 as *mut Vec<HWND>);
        list.push(hwnd);
    }
    BOOL(1)
}

fn extract_uia_texts(automation: &IUIAutomation, hwnd: HWND) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(root) = (unsafe { automation.ElementFromHandle(hwnd) }) else {
        return out;
    };
    let control_type = VARIANT::from(UIA_TextControlTypeId.0);
    let Ok(cond) =
        (unsafe { automation.CreatePropertyCondition(UIA_ControlTypePropertyId, &control_type) })
    else {
        return out;
    };
    let Ok(elements) = (unsafe { root.FindAll(TreeScope_Descendants, &cond) }) else {
        return out;
    };
    let Ok(len) = (unsafe { elements.Length() }) else {
        return out;
    };
    for i in 0..len {
        let Ok(elem) = (unsafe { elements.GetElement(i) }) else {
            continue;
        };
        if let Ok(name) = unsafe { elem.CurrentName() } {
            let text = name.to_string();
            if !text.trim().is_empty() {
                out.push(text);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_toast_texts_filters_chrome_and_maps_arity() {
        let full = vec![
            "New notification".to_string(),
            "Discord".to_string(),
            "Alex".to_string(),
            "Are you joining the call?".to_string(),
            "Dismiss".to_string(),
            "Close".to_string(),
        ];
        assert_eq!(
            parse_toast_texts(&full),
            Some((
                "Discord".to_string(),
                "Alex".to_string(),
                "Are you joining the call?".to_string(),
            ))
        );

        let two_lines = vec![
            "Nueva notificación".to_string(),
            "Download complete".to_string(),
            "setup.exe finished".to_string(),
            "Cerrar".to_string(),
            "Configuración".to_string(),
        ];
        assert_eq!(
            parse_toast_texts(&two_lines),
            Some((
                "Windows".to_string(),
                "Download complete".to_string(),
                "setup.exe finished".to_string(),
            ))
        );

        let one_line = vec!["   ".to_string(), "Battery saver enabled".to_string()];
        assert_eq!(
            parse_toast_texts(&one_line),
            Some((
                "Windows".to_string(),
                "Battery saver enabled".to_string(),
                String::new(),
            ))
        );

        let chrome_only = vec![
            "Notification".to_string(),
            "Settings".to_string(),
            "Descartar".to_string(),
        ];
        assert_eq!(parse_toast_texts(&chrome_only), None);
    }

    #[test]
    fn toast_deduplicator_enforces_cooldown_window() {
        let mut dedup = ToastDeduplicator::new(Duration::from_secs(15));
        let key = (
            "Slack".to_string(),
            "Deploy".to_string(),
            "Production build succeeded".to_string(),
        );
        let other = (
            "Slack".to_string(),
            "Deploy".to_string(),
            "Staging build succeeded".to_string(),
        );

        let t0 = Instant::now();
        assert!(dedup.should_emit(&key, t0));
        assert!(!dedup.should_emit(&key, t0 + Duration::from_secs(5)));
        assert!(dedup.should_emit(&other, t0 + Duration::from_secs(5)));
        assert!(!dedup.should_emit(&key, t0 + Duration::from_secs(14)));
        assert!(dedup.should_emit(&key, t0 + Duration::from_secs(15)));
    }
}
