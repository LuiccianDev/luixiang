use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrayLocalizationStrings {
    pub toggle_notch: &'static str,
    pub display_menu: &'static str,
    pub display_primary: &'static str,
    pub primary_suffix: &'static str,
    pub open_settings: &'static str,
    pub open_devtools: &'static str,
    pub quit: &'static str,
}

#[cfg(windows)]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn detect_system_tray_language() -> &'static str {
    #[cfg(windows)]
    {
        // SAFETY: `GetUserDefaultUILanguage` takes no pointers and returns the Win32 LANGID integer.
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        if (lang_id & 0x03FF) == 0x0A {
            return "es";
        }
    }
    "en"
}

pub fn resolve_tray_language(configured_language: Option<&str>) -> &'static str {
    match configured_language
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_ascii_lowercase())
    {
        Some(code) if code == "es" || code.starts_with("es-") || code.starts_with("es_") => "es",
        Some(_) => "en",
        None => detect_system_tray_language(),
    }
}

pub fn tray_localization_strings(language: Option<&str>) -> TrayLocalizationStrings {
    if resolve_tray_language(language) == "es" {
        TrayLocalizationStrings {
            toggle_notch: "Expandir / Contraer Notch",
            display_menu: "Pantalla",
            display_primary: "Principal",
            primary_suffix: " · Principal",
            open_settings: "Configuración de Luixiang",
            open_devtools: "Abrir DevTools (Debug)",
            quit: "Salir de Luixiang",
        }
    } else {
        TrayLocalizationStrings {
            toggle_notch: "Expand / Collapse Notch",
            display_menu: "Display",
            display_primary: "Primary",
            primary_suffix: " · Primary",
            open_settings: "Luixiang Settings",
            open_devtools: "Open DevTools (Debug)",
            quit: "Quit Luixiang",
        }
    }
}

pub struct TrayMonitorMenuItem {
    pub name: String,
    pub resolution: String,
    pub is_primary: bool,
    pub item: CheckMenuItem<tauri::Wry>,
}

pub struct TrayMenuHandles {
    pub toggle_item: MenuItem<tauri::Wry>,
    pub display_submenu: Submenu<tauri::Wry>,
    pub display_primary_item: CheckMenuItem<tauri::Wry>,
    pub monitor_items: Vec<TrayMonitorMenuItem>,
    pub settings_item: MenuItem<tauri::Wry>,
    pub devtools_item: Option<MenuItem<tauri::Wry>>,
    pub quit_item: MenuItem<tauri::Wry>,
}

pub fn format_tray_monitor_label(
    name: &str,
    resolution: &str,
    is_primary: bool,
    strings: TrayLocalizationStrings,
) -> String {
    let suffix = if is_primary {
        strings.primary_suffix
    } else {
        ""
    };
    format!("{name} ({resolution}{suffix})")
}

pub fn apply_tray_menu_language(handles: &TrayMenuHandles, language: Option<&str>) {
    let strings = tray_localization_strings(language);
    let _ = handles.toggle_item.set_text(strings.toggle_notch);
    let _ = handles.display_submenu.set_text(strings.display_menu);
    let _ = handles
        .display_primary_item
        .set_text(strings.display_primary);
    for mon in &handles.monitor_items {
        let label = format_tray_monitor_label(&mon.name, &mon.resolution, mon.is_primary, strings);
        let _ = mon.item.set_text(label);
    }
    let _ = handles.settings_item.set_text(strings.open_settings);
    if let Some(devtools_item) = &handles.devtools_item {
        let _ = devtools_item.set_text(strings.open_devtools);
    }
    let _ = handles.quit_item.set_text(strings.quit);
}
