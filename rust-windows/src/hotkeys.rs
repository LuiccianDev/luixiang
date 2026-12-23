//! Customizable Click-to-Record Quick Action Shortcuts (`RegisterHotKey` / `WH_KEYBOARD_LL` bridge).
//!
//! Supports `Ctrl`, `Alt`, `Ctrl+Shift`, and `Alt+Shift` + any letter (`A-Z`) or digit (`0-9`)
//! with automatic collision-free swap across all 6 active notch quick actions.

use serde::{Deserialize, Serialize};

/// Win32 modifier flags (`MOD_CONTROL`, `MOD_ALT`, `MOD_SHIFT`, `MOD_NOREPEAT`).
pub const MOD_ALT_FLAG: u32 = 0x0001;
pub const MOD_CONTROL_FLAG: u32 = 0x0002;
pub const MOD_SHIFT_FLAG: u32 = 0x0004;
pub const MOD_NOREPEAT_FLAG: u32 = 0x4000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NotchQuickActionId {
    /// Voice command listener for "Abrir cámara" (`Ctrl+K` default)
    CameraVoice = 1,
    /// Open Face Camera directly (`Alt+F` default)
    OpenCamera = 2,
    /// Expand or pin top notch (`Alt+N` default)
    ToggleExpand = 3,
    /// Play or pause active music (`Alt+P` default)
    PlayPause = 4,
    /// Start AI voice dictation (`Alt+D` default)
    StartDictation = 6,
    /// Show or hide visual Clipboard Strip (`Ctrl+Shift+V` default)
    ToggleClipboard = 7,
}

pub const ALL_QUICK_ACTIONS: [NotchQuickActionId; 6] = [
    NotchQuickActionId::CameraVoice,
    NotchQuickActionId::OpenCamera,
    NotchQuickActionId::ToggleExpand,
    NotchQuickActionId::PlayPause,
    NotchQuickActionId::StartDictation,
    NotchQuickActionId::ToggleClipboard,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Win32HotKeyBinding {
    pub id: i32,
    pub modifiers: u32,
    pub vk_code: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickActionShortcutMap {
    pub camera_voice: String,
    pub open_camera: String,
    pub toggle_expand: String,
    pub play_pause: String,
    pub start_dictation: String,
    pub toggle_clipboard: String,
}

impl Default for QuickActionShortcutMap {
    fn default() -> Self {
        Self {
            camera_voice: "Ctrl+K".to_string(),
            open_camera: "Alt+F".to_string(),
            toggle_expand: "Alt+N".to_string(),
            play_pause: "Alt+P".to_string(),
            start_dictation: "Alt+D".to_string(),
            toggle_clipboard: "Ctrl+Shift+V".to_string(),
        }
    }
}

impl QuickActionShortcutMap {
    pub fn get(&self, action: NotchQuickActionId) -> &str {
        match action {
            NotchQuickActionId::CameraVoice => &self.camera_voice,
            NotchQuickActionId::OpenCamera => &self.open_camera,
            NotchQuickActionId::ToggleExpand => &self.toggle_expand,
            NotchQuickActionId::PlayPause => &self.play_pause,
            NotchQuickActionId::StartDictation => &self.start_dictation,
            NotchQuickActionId::ToggleClipboard => &self.toggle_clipboard,
        }
    }

    pub fn set_raw(&mut self, action: NotchQuickActionId, combo: String) {
        match action {
            NotchQuickActionId::CameraVoice => self.camera_voice = combo,
            NotchQuickActionId::OpenCamera => self.open_camera = combo,
            NotchQuickActionId::ToggleExpand => self.toggle_expand = combo,
            NotchQuickActionId::PlayPause => self.play_pause = combo,
            NotchQuickActionId::StartDictation => self.start_dictation = combo,
            NotchQuickActionId::ToggleClipboard => self.toggle_clipboard = combo,
        }
    }

    /// Assigns a validated shortcut combination and automatically swaps bindings if another action
    /// already uses that combination.
    pub fn assign_shortcut(
        &mut self,
        target: NotchQuickActionId,
        raw_combo: &str,
    ) -> Option<NotchQuickActionId> {
        let normalized = normalize_shortcut_combo(raw_combo)?;
        let previous = self.get(target).to_string();

        let mut swapped_with = None;
        for candidate in ALL_QUICK_ACTIONS {
            if candidate != target && self.get(candidate) == normalized {
                self.set_raw(candidate, previous);
                swapped_with = Some(candidate);
                break;
            }
        }

        self.set_raw(target, normalized);
        swapped_with
    }

    /// Exports all 6 active quick actions as Win32 `RegisterHotKey` parameter structs.
    pub fn to_win32_bindings(&self) -> Vec<Win32HotKeyBinding> {
        ALL_QUICK_ACTIONS
            .iter()
            .filter_map(|&action| {
                parse_win32_hotkey(action as i32, self.get(action))
            })
            .collect()
    }
}

/// Validates and canonicalizes a shortcut string (`Ctrl+K`, `Alt+1`, `Ctrl+Shift+V`, `Alt+Shift+C`).
pub fn normalize_shortcut_combo(raw: &str) -> Option<String> {
    let binding = parse_win32_hotkey(0, raw)?;
    let has_ctrl = (binding.modifiers & MOD_CONTROL_FLAG) != 0;
    let has_alt = (binding.modifiers & MOD_ALT_FLAG) != 0;
    let has_shift = (binding.modifiers & MOD_SHIFT_FLAG) != 0;

    let prefix = match (has_ctrl, has_alt, has_shift) {
        (true, false, false) => "Ctrl",
        (false, true, false) => "Alt",
        (true, false, true) => "Ctrl+Shift",
        (false, true, true) => "Alt+Shift",
        _ => return None,
    };

    let key_char = char::from_u32(binding.vk_code)?;
    Some(format!("{}+{}", prefix, key_char))
}

/// Converts a canonical shortcut string into a `Win32HotKeyBinding` for `RegisterHotKey`.
pub fn parse_win32_hotkey(id: i32, raw: &str) -> Option<Win32HotKeyBinding> {
    let tokens: Vec<String> = raw
        .split('+')
        .map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .collect();

    if tokens.len() < 2 || tokens.len() > 3 {
        return None;
    }

    let key_token = tokens.last()?;
    if key_token.len() != 1 {
        return None;
    }
    let ch = key_token.chars().next()?;
    if !ch.is_ascii_alphanumeric() {
        return None;
    }

    let mut modifiers = MOD_NOREPEAT_FLAG;
    for m in &tokens[..tokens.len() - 1] {
        match m.as_str() {
            "CTRL" | "CONTROL" => modifiers |= MOD_CONTROL_FLAG,
            "ALT" => modifiers |= MOD_ALT_FLAG,
            "SHIFT" => modifiers |= MOD_SHIFT_FLAG,
            _ => return None,
        }
    }

    let has_ctrl = (modifiers & MOD_CONTROL_FLAG) != 0;
    let has_alt = (modifiers & MOD_ALT_FLAG) != 0;
    if has_ctrl == has_alt {
        // Must have either Ctrl or Alt as primary modifier, not both or neither.
        return None;
    }

    Some(Win32HotKeyBinding {
        id,
        modifiers,
        vk_code: ch as u32,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_map_exposes_exact_six_active_actions_and_accepts_legacy_open_ring() {
        let defaults = QuickActionShortcutMap::default();
        let serialized = serde_json::to_value(&defaults).expect("serialize QuickActionShortcutMap");
        let obj = serialized.as_object().expect("shortcut map JSON object");

        assert_eq!(obj.len(), 6);
        for key in [
            "camera_voice",
            "open_camera",
            "toggle_expand",
            "play_pause",
            "start_dictation",
            "toggle_clipboard",
        ] {
            assert!(obj.contains_key(key), "Missing shortcut key `{key}`");
        }
        assert!(
            !obj.contains_key("open_ring"),
            "Retired `open_ring` must not be serialized in QuickActionShortcutMap"
        );

        // Legacy config.json containing `open_ring` still deserializes without error
        let legacy: QuickActionShortcutMap = serde_json::from_str(
            r#"{
                "camera_voice": "Ctrl+K",
                "open_ring": "Alt+R",
                "toggle_clipboard": "Ctrl+Shift+V"
            }"#,
        )
        .expect("deserialize legacy QuickActionShortcutMap with open_ring");
        assert_eq!(legacy.camera_voice, "Ctrl+K");
        assert_eq!(legacy.open_camera, "Alt+F");
        assert_eq!(legacy.toggle_clipboard, "Ctrl+Shift+V");
        assert_eq!(legacy.to_win32_bindings().len(), 6);
    }

    #[test]
    fn parse_win32_hotkey_accepts_valid_modifier_combinations_and_alphanumerics() {
        let ctrl_k = parse_win32_hotkey(1, "Ctrl+K").expect("Ctrl+K");
        assert_eq!(
            ctrl_k,
            Win32HotKeyBinding {
                id: 1,
                modifiers: MOD_NOREPEAT_FLAG | MOD_CONTROL_FLAG,
                vk_code: 'K' as u32,
            }
        );

        let control_digit = parse_win32_hotkey(2, " control + 7 ").expect("Control+7");
        assert_eq!(
            control_digit,
            Win32HotKeyBinding {
                id: 2,
                modifiers: MOD_NOREPEAT_FLAG | MOD_CONTROL_FLAG,
                vk_code: '7' as u32,
            }
        );

        let alt_shift = parse_win32_hotkey(3, "shift + alt + c").expect("Shift+Alt+C");
        assert_eq!(
            alt_shift,
            Win32HotKeyBinding {
                id: 3,
                modifiers: MOD_NOREPEAT_FLAG | MOD_ALT_FLAG | MOD_SHIFT_FLAG,
                vk_code: 'C' as u32,
            }
        );

        let ctrl_shift = parse_win32_hotkey(4, "Ctrl+Shift+V").expect("Ctrl+Shift+V");
        assert_eq!(
            ctrl_shift,
            Win32HotKeyBinding {
                id: 4,
                modifiers: MOD_NOREPEAT_FLAG | MOD_CONTROL_FLAG | MOD_SHIFT_FLAG,
                vk_code: 'V' as u32,
            }
        );
    }

    #[test]
    fn parse_win32_hotkey_rejects_invalid_combinations() {
        for invalid in [
            "",
            "K",
            "Shift+K",
            "Ctrl+Alt+K",
            "Ctrl+Alt+Shift+K",
            "Win+K",
            "Ctrl+F1",
            "Ctrl+Space",
            "Alt+!",
            "Ctrl+",
            "+K",
            "Ctrl+Shift+Alt+Z",
        ] {
            assert!(
                parse_win32_hotkey(1, invalid).is_none(),
                "Expected `{invalid}` to be rejected"
            );
        }
    }

    #[test]
    fn normalize_shortcut_combo_canonicalizes_and_rejects_invalid() {
        assert_eq!(
            normalize_shortcut_combo(" control + k "),
            Some("Ctrl+K".to_string())
        );
        assert_eq!(
            normalize_shortcut_combo("alt + 1"),
            Some("Alt+1".to_string())
        );
        assert_eq!(
            normalize_shortcut_combo("shift+ctrl+v"),
            Some("Ctrl+Shift+V".to_string())
        );
        assert_eq!(
            normalize_shortcut_combo("shift + alt + x"),
            Some("Alt+Shift+X".to_string())
        );
        assert_eq!(normalize_shortcut_combo("Ctrl+Alt+X"), None);
        assert_eq!(normalize_shortcut_combo("Shift+X"), None);
    }

    #[test]
    fn assign_shortcut_swaps_on_collision_and_preserves_state_on_invalid() {
        let mut map = QuickActionShortcutMap::default();
        assert_eq!(map.get(NotchQuickActionId::CameraVoice), "Ctrl+K");
        assert_eq!(map.get(NotchQuickActionId::OpenCamera), "Alt+F");

        let no_swap = map.assign_shortcut(NotchQuickActionId::CameraVoice, "ctrl + shift + 9");
        assert_eq!(no_swap, None);
        assert_eq!(map.get(NotchQuickActionId::CameraVoice), "Ctrl+Shift+9");

        let swapped = map.assign_shortcut(NotchQuickActionId::CameraVoice, "alt + f");
        assert_eq!(swapped, Some(NotchQuickActionId::OpenCamera));
        assert_eq!(map.get(NotchQuickActionId::CameraVoice), "Alt+F");
        assert_eq!(map.get(NotchQuickActionId::OpenCamera), "Ctrl+Shift+9");

        let self_assign = map.assign_shortcut(NotchQuickActionId::CameraVoice, "ALT+F");
        assert_eq!(self_assign, None);
        assert_eq!(map.get(NotchQuickActionId::CameraVoice), "Alt+F");

        let invalid = map.assign_shortcut(NotchQuickActionId::PlayPause, "Ctrl+Alt+P");
        assert_eq!(invalid, None);
        assert_eq!(map.get(NotchQuickActionId::PlayPause), "Alt+P");
    }

    #[test]
    fn to_win32_bindings_exports_all_active_defaults_and_skips_corrupt_entries() {
        let mut map = QuickActionShortcutMap::default();
        let bindings = map.to_win32_bindings();
        assert_eq!(bindings.len(), ALL_QUICK_ACTIONS.len());
        for (binding, action) in bindings.iter().zip(ALL_QUICK_ACTIONS.iter()) {
            assert_eq!(binding.id, *action as i32);
            assert_ne!(binding.modifiers & MOD_NOREPEAT_FLAG, 0);
        }
        map.set_raw(NotchQuickActionId::ToggleClipboard, "INVALID".to_string());
        let filtered = map.to_win32_bindings();
        assert_eq!(filtered.len(), ALL_QUICK_ACTIONS.len() - 1);
        assert!(!filtered
            .iter()
            .any(|b| b.id == NotchQuickActionId::ToggleClipboard as i32));
    }
}
