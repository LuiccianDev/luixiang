//! Key-value settings persistence (`settings.txt`).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLang {
    En = 0,
    Es = 1,
}

impl AppLang {
    pub const fn from_u32(v: u32) -> Self {
        if v == 1 {
            Self::Es
        } else {
            Self::En
        }
    }

    #[inline]
    pub const fn tr(self, en: &'static str, es: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Es => es,
        }
    }

    #[inline]
    pub fn tr_owned(self, en: &str, es: &str) -> String {
        match self {
            Self::En => en.to_string(),
            Self::Es => es.to_string(),
        }
    }
}

pub const NOTCH_SIZE_LABELS: [&str; 5] = ["Auto", "100%", "115%", "130%", "150%"];
pub const MAX_NOTCH_SIZE_INDEX: u32 = 4;

pub const WIDGET_NAMES: [&str; 8] = [
    "This week",
    "Water",
    "Focus today",
    "World clock",
    "Battery",
    "Moon",
    "Countdown",
    "Weather",
];

pub const WORLD_CLOCK_CITIES: [(&str, i32); 8] = [
    ("Tokyo", 9),
    ("London", 0),
    ("New York", -5),
    ("Jakarta", 7),
    ("Singapore", 8),
    ("Dubai", 4),
    ("Paris", 1),
    ("Sydney", 10),
];

pub const COUNTDOWN_TARGETS: [(&str, u16, u16); 5] = [
    ("New Year", 1, 1),
    ("Ramadan", 3, 1),
    ("Mid-Year", 6, 30),
    ("Autumn", 9, 22),
    ("Year End", 12, 31),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub language: u32,
    pub start_with_windows: bool,
    pub notch_size_index: u32,
    pub minimal_notch: bool,
    pub mascot_enabled: bool,
    pub sound: bool,
    pub lyrics: bool,
    pub todo_start: bool,
    pub todo_end: bool,
    pub snooze_minutes: u32,
    pub week_monday: bool,
    pub focus_minutes: u32,
    pub short_break_minutes: u32,
    pub long_break_minutes: u32,
    pub hud_volume: bool,
    pub hud_brightness: bool,
    pub hud_caps: bool,
    pub hud_language: bool,
    pub popup_battery: bool,
    pub popup_wifi: bool,
    pub popup_bluetooth: bool,
    pub open_click: bool,
    pub page_icons: bool,
    pub fast_animation: bool,
    pub shelf_clear: bool,
    pub calendar_week: bool,
    pub hide_fullscreen: bool,
    pub clipboard_enabled: bool,
    pub clipboard_max: u32,
    pub clipboard_keep: bool,
    pub status_ring: bool,
    pub todo_ordered: bool,
    pub notch_style: u32,
    pub glass: bool,
    pub glass_tint: u32,
    pub notifications: bool,
    pub notification_preview: bool,
    pub motion_blur: bool,
    pub show_clock: bool,
    pub widget_left: u32,
    pub widget_right: u32,
    pub display_index: i32,
    pub ring_mode: u32,
    pub today_page: bool,
    pub widgets_enabled: bool,
    pub world_clock_1: u32,
    pub world_clock_2: u32,
    pub countdown_target: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: 0,
            start_with_windows: false,
            notch_size_index: 0,
            minimal_notch: false,
            mascot_enabled: true,
            sound: true,
            lyrics: true,
            todo_start: true,
            todo_end: true,
            snooze_minutes: 10,
            week_monday: false,
            focus_minutes: 25,
            short_break_minutes: 5,
            long_break_minutes: 15,
            hud_volume: true,
            hud_brightness: true,
            hud_caps: true,
            hud_language: true,
            popup_battery: true,
            popup_wifi: true,
            popup_bluetooth: true,
            open_click: false,
            page_icons: true,
            fast_animation: false,
            shelf_clear: false,
            calendar_week: false,
            hide_fullscreen: true,
            clipboard_enabled: false,
            clipboard_max: 5,
            clipboard_keep: false,
            status_ring: false,
            todo_ordered: false,
            notch_style: 0,
            glass: false,
            glass_tint: 40,
            notifications: true,
            notification_preview: false,
            motion_blur: false,
            show_clock: true,
            widget_left: 0,
            widget_right: 4,
            display_index: -1,
            ring_mode: 0,
            today_page: false,
            widgets_enabled: true,
            world_clock_1: 0,
            world_clock_2: 1,
            countdown_target: 0,
        }
    }
}

impl Settings {
    /// Parses `key=integer` lines, keeping defaults for missing or invalid entries.
    pub fn parse_str(input: &str) -> Self {
        let mut settings = Self::default();
        let map = parse_kv(input);

        apply_u32(&map, "language", &mut settings.language);
        settings.language = settings.language.min(1);
        apply_bool(&map, "startup", &mut settings.start_with_windows);
        apply_u32(&map, "notch_size", &mut settings.notch_size_index);
        settings.notch_size_index = settings.notch_size_index.min(MAX_NOTCH_SIZE_INDEX);
        apply_bool(&map, "minimal_notch", &mut settings.minimal_notch);
        apply_bool(&map, "mascot", &mut settings.mascot_enabled);
        apply_bool(&map, "sound", &mut settings.sound);
        apply_bool(&map, "lyrics", &mut settings.lyrics);
        apply_bool(&map, "todo_start", &mut settings.todo_start);
        apply_bool(&map, "todo_end", &mut settings.todo_end);
        apply_u32(&map, "snooze", &mut settings.snooze_minutes);
        apply_bool(&map, "week_monday", &mut settings.week_monday);
        apply_u32(&map, "focus", &mut settings.focus_minutes);
        apply_u32(&map, "short_break", &mut settings.short_break_minutes);
        apply_u32(&map, "long_break", &mut settings.long_break_minutes);
        apply_bool(&map, "hud_volume", &mut settings.hud_volume);
        apply_bool(&map, "hud_brightness", &mut settings.hud_brightness);
        apply_bool(&map, "hud_caps", &mut settings.hud_caps);
        apply_bool(&map, "hud_language", &mut settings.hud_language);
        apply_bool(&map, "popup_battery", &mut settings.popup_battery);
        apply_bool(&map, "popup_wifi", &mut settings.popup_wifi);
        apply_bool(&map, "popup_bluetooth", &mut settings.popup_bluetooth);
        apply_bool(&map, "open_click", &mut settings.open_click);
        apply_bool(&map, "page_icons", &mut settings.page_icons);
        apply_bool(&map, "fast_animation", &mut settings.fast_animation);
        apply_bool(&map, "shelf_clear", &mut settings.shelf_clear);
        apply_bool(&map, "calendar_week", &mut settings.calendar_week);
        apply_bool(&map, "hide_fullscreen", &mut settings.hide_fullscreen);
        apply_bool(&map, "clipboard", &mut settings.clipboard_enabled);
        apply_u32(&map, "clipboard_max", &mut settings.clipboard_max);
        apply_bool(&map, "clipboard_keep", &mut settings.clipboard_keep);
        apply_bool(&map, "status_ring", &mut settings.status_ring);
        apply_bool(&map, "todo_ordered", &mut settings.todo_ordered);
        apply_u32(&map, "notch_style", &mut settings.notch_style);
        apply_bool(&map, "glass", &mut settings.glass);
        apply_u32(&map, "glass_tint", &mut settings.glass_tint);
        apply_bool(&map, "notifications", &mut settings.notifications);
        apply_bool(&map, "notification_preview", &mut settings.notification_preview);
        apply_bool(&map, "motion_blur", &mut settings.motion_blur);
        apply_bool(&map, "show_clock", &mut settings.show_clock);
        apply_u32(&map, "widget_left", &mut settings.widget_left);
        apply_u32(&map, "widget_right", &mut settings.widget_right);
        apply_i32(&map, "display", &mut settings.display_index);
        apply_u32(&map, "ring_mode", &mut settings.ring_mode);
        settings.ring_mode = settings.ring_mode.min(3);
        apply_bool(&map, "today_page", &mut settings.today_page);
        apply_bool(&map, "widgets_enabled", &mut settings.widgets_enabled);
        apply_u32(&map, "world_clock_1", &mut settings.world_clock_1);
        apply_u32(&map, "world_clock_2", &mut settings.world_clock_2);
        apply_u32(&map, "countdown_target", &mut settings.countdown_target);

        settings
    }

    /// Serializes settings into deterministic `key=integer` lines.
    pub fn to_kv_string(&self) -> String {
        let mut lines = Vec::new();
        push_u32(&mut lines, "language", self.language.min(1));
        push_bool(&mut lines, "startup", self.start_with_windows);
        push_u32(
            &mut lines,
            "notch_size",
            self.notch_size_index.min(MAX_NOTCH_SIZE_INDEX),
        );
        push_bool(&mut lines, "minimal_notch", self.minimal_notch);
        push_bool(&mut lines, "mascot", self.mascot_enabled);
        push_bool(&mut lines, "sound", self.sound);
        push_bool(&mut lines, "lyrics", self.lyrics);
        push_bool(&mut lines, "todo_start", self.todo_start);
        push_bool(&mut lines, "todo_end", self.todo_end);
        push_u32(&mut lines, "snooze", self.snooze_minutes);
        push_bool(&mut lines, "week_monday", self.week_monday);
        push_u32(&mut lines, "focus", self.focus_minutes);
        push_u32(&mut lines, "short_break", self.short_break_minutes);
        push_u32(&mut lines, "long_break", self.long_break_minutes);
        push_bool(&mut lines, "hud_volume", self.hud_volume);
        push_bool(&mut lines, "hud_brightness", self.hud_brightness);
        push_bool(&mut lines, "hud_caps", self.hud_caps);
        push_bool(&mut lines, "hud_language", self.hud_language);
        push_bool(&mut lines, "popup_battery", self.popup_battery);
        push_bool(&mut lines, "popup_wifi", self.popup_wifi);
        push_bool(&mut lines, "popup_bluetooth", self.popup_bluetooth);
        push_bool(&mut lines, "open_click", self.open_click);
        push_bool(&mut lines, "page_icons", self.page_icons);
        push_bool(&mut lines, "fast_animation", self.fast_animation);
        push_bool(&mut lines, "shelf_clear", self.shelf_clear);
        push_bool(&mut lines, "calendar_week", self.calendar_week);
        push_bool(&mut lines, "hide_fullscreen", self.hide_fullscreen);
        push_bool(&mut lines, "clipboard", self.clipboard_enabled);
        push_u32(&mut lines, "clipboard_max", self.clipboard_max);
        push_bool(&mut lines, "clipboard_keep", self.clipboard_keep);
        push_bool(&mut lines, "status_ring", self.status_ring);
        push_bool(&mut lines, "todo_ordered", self.todo_ordered);
        push_u32(&mut lines, "notch_style", self.notch_style);
        push_bool(&mut lines, "glass", self.glass);
        push_u32(&mut lines, "glass_tint", self.glass_tint);
        push_bool(&mut lines, "notifications", self.notifications);
        push_bool(&mut lines, "notification_preview", self.notification_preview);
        push_bool(&mut lines, "motion_blur", self.motion_blur);
        push_bool(&mut lines, "show_clock", self.show_clock);
        push_u32(&mut lines, "widget_left", self.widget_left);
        push_u32(&mut lines, "widget_right", self.widget_right);
        push_i32(&mut lines, "display", self.display_index);
        push_u32(&mut lines, "ring_mode", self.ring_mode.min(3));
        push_bool(&mut lines, "today_page", self.today_page);
        push_bool(&mut lines, "widgets_enabled", self.widgets_enabled);
        push_u32(&mut lines, "world_clock_1", self.world_clock_1);
        push_u32(&mut lines, "world_clock_2", self.world_clock_2);
        push_u32(&mut lines, "countdown_target", self.countdown_target);
        lines.join("\n") + "\n"
    }

    /// Loads `settings.txt` from disk, returning defaults if missing.
    pub fn load_from(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(content) => Ok(Self::parse_str(&content)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    /// Saves `settings.txt` to disk.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_kv_string())
    }

    pub fn app_lang(&self) -> AppLang {
        AppLang::from_u32(self.language)
    }

    pub fn notch_scale(&self, monitor_height: i32) -> f32 {
        match self.notch_size_index {
            0 => {
                if monitor_height >= 2000 {
                    1.25
                } else if monitor_height >= 1350 {
                    1.12
                } else {
                    1.0
                }
            }
            1 => 1.0,
            2 => 1.15,
            3 => 1.30,
            _ => 1.50,
        }
    }
}

fn parse_kv(input: &str) -> BTreeMap<&str, i32> {
    let mut map = BTreeMap::new();
    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            if let Ok(num) = v.trim().parse::<i32>() {
                map.insert(k.trim(), num);
            }
        }
    }
    map
}

fn apply_bool(map: &BTreeMap<&str, i32>, key: &str, target: &mut bool) {
    if let Some(&val) = map.get(key) {
        *target = val != 0;
    }
}

fn apply_u32(map: &BTreeMap<&str, i32>, key: &str, target: &mut u32) {
    if let Some(&val) = map.get(key) {
        if val >= 0 {
            *target = val as u32;
        }
    }
}

fn apply_i32(map: &BTreeMap<&str, i32>, key: &str, target: &mut i32) {
    if let Some(&val) = map.get(key) {
        *target = val;
    }
}

fn push_bool(lines: &mut Vec<String>, key: &str, value: bool) {
    lines.push(format!("{key}={}", u8::from(value)));
}

fn push_u32(lines: &mut Vec<String>, key: &str, value: u32) {
    lines.push(format!("{key}={value}"));
}

fn push_i32(lines: &mut Vec<String>, key: &str, value: i32) {
    lines.push(format!("{key}={value}"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip() {
        let mut original = Settings::default();
        original.language = 1;
        original.start_with_windows = true;
        original.notch_size_index = 3;
        original.minimal_notch = true;
        original.mascot_enabled = false;
        original.focus_minutes = 45;
        original.glass = true;
        original.glass_tint = 65;
        original.sound = false;
        original.display_index = -1;
        original.ring_mode = 2;
        original.today_page = true;
        original.widgets_enabled = false;
        original.world_clock_1 = 3;
        original.world_clock_2 = 5;
        original.countdown_target = 2;

        let serialized = original.to_kv_string();
        assert!(serialized.contains("language=1"));
        assert!(serialized.contains("startup=1"));
        assert!(serialized.contains("notch_size=3"));
        assert!(serialized.contains("minimal_notch=1"));
        assert!(serialized.contains("mascot=0"));
        assert!(serialized.contains("display=-1"));
        assert!(serialized.contains("ring_mode=2"));
        assert!(serialized.contains("today_page=1"));
        assert!(serialized.contains("widgets_enabled=0"));
        assert!(serialized.contains("world_clock_1=3"));
        assert!(serialized.contains("world_clock_2=5"));
        assert!(serialized.contains("countdown_target=2"));

        let parsed = Settings::parse_str(&serialized);
        assert_eq!(parsed, original);

        let specific = Settings::parse_str("language=99\ndisplay=1\nring_mode=99\n");
        assert_eq!(specific.language, 1);
        assert_eq!(specific.app_lang(), AppLang::Es);
        assert_eq!(specific.display_index, 1);
        assert_eq!(specific.ring_mode, 3);
    }

    #[test]
    fn settings_clamps_notch_size_at_boundary() {
        let parsed = Settings::parse_str("notch_size=99\nmascot=1\nstartup=0\nminimal_notch=1\n");
        assert_eq!(parsed.notch_size_index, MAX_NOTCH_SIZE_INDEX);
        assert!(parsed.mascot_enabled);
        assert!(!parsed.start_with_windows);
        assert!(parsed.minimal_notch);
    }

    #[test]
    fn settings_ignores_malformed_lines() {
        let raw = "focus=30\ninvalid_line\nglass=notanumber\n# comment\nshow_clock=0\n";
        let parsed = Settings::parse_str(raw);
        assert_eq!(parsed.focus_minutes, 30);
        assert!(!parsed.glass);
        assert!(!parsed.show_clock);
    }

    #[test]
    fn notch_scale_resolves_auto_and_fixed_presets() {
        let mut s = Settings::default();
        s.notch_size_index = 0;
        assert!((s.notch_scale(1080) - 1.0).abs() < f32::EPSILON);
        assert!((s.notch_scale(1440) - 1.12).abs() < f32::EPSILON);
        assert!((s.notch_scale(2160) - 1.25).abs() < f32::EPSILON);

        s.notch_size_index = 1;
        assert!((s.notch_scale(2160) - 1.0).abs() < f32::EPSILON);
        s.notch_size_index = 2;
        assert!((s.notch_scale(1080) - 1.15).abs() < f32::EPSILON);
        s.notch_size_index = 3;
        assert!((s.notch_scale(1080) - 1.30).abs() < f32::EPSILON);
        s.notch_size_index = 4;
        assert!((s.notch_scale(1080) - 1.50).abs() < f32::EPSILON);
    }
}
