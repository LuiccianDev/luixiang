use crate::config::settings::{
    COUNTDOWN_TARGETS, MAX_NOTCH_SIZE_INDEX, NOTCH_SIZE_LABELS, WIDGET_NAMES, WORLD_CLOCK_CITIES,
};
use crate::config::{AppLang, Settings};
use crate::modules::{ServiceId, ServiceRegistry, ServiceStatus, WaterTracker};
use crate::platform::{project_monitors_into_box, resolve_target_monitor, MonitorInfo};
use crate::ui::layout::RectF;
use crate::ui::state::enabled_pages;

pub const SETTINGS_WIDTH: u32 = 680;
pub const SETTINGS_HEIGHT: u32 = 560;
pub const SIDEBAR_WIDTH: f32 = 186.0;
pub const TITLE_STRIP_HEIGHT: f32 = 38.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Display,
    Pages,
    Appearance,
    MusicAndLyrics,
    Notifications,
    Widgets,
    AskLuixiang,
    Todo,
    Pomodoro,
    Water,
    Shelf,
    HudAndPopups,
    About,
}

impl SettingsSection {
    pub const ALL: [Self; 14] = [
        Self::General,
        Self::Display,
        Self::Pages,
        Self::Appearance,
        Self::MusicAndLyrics,
        Self::Notifications,
        Self::Widgets,
        Self::AskLuixiang,
        Self::Todo,
        Self::Pomodoro,
        Self::Water,
        Self::Shelf,
        Self::HudAndPopups,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        self.label_for(AppLang::En)
    }

    pub fn label_for(self, lang: AppLang) -> &'static str {
        match self {
            Self::General => "General",
            Self::Display => lang.tr("Display", "Pantalla"),
            Self::Pages => lang.tr("Pages", "Páginas"),
            Self::Appearance => lang.tr("Appearance", "Apariencia"),
            Self::MusicAndLyrics => lang.tr("Music and lyrics", "Música y letras"),
            Self::Notifications => lang.tr("Notifications", "Notificaciones"),
            Self::Widgets => "Widgets",
            Self::AskLuixiang => lang.tr("Ask Luixiang", "Preguntar"),
            Self::Todo => lang.tr("To-do", "Tareas"),
            Self::Pomodoro => "Pomodoro",
            Self::Water => lang.tr("Water", "Agua"),
            Self::Shelf => lang.tr("Shelf", "Bandeja"),
            Self::HudAndPopups => lang.tr("HUD & popups", "HUD y avisos"),
            Self::About => lang.tr("About", "Acerca de"),
        }
    }

    pub fn heading(self) -> &'static str {
        self.label()
    }

    pub fn heading_for(self, lang: AppLang) -> &'static str {
        match self {
            Self::AskLuixiang => lang.tr("Ask Luixiang", "Preguntar a Luixiang"),
            _ => self.label_for(lang),
        }
    }

    pub fn badge_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::General => (107, 114, 128),
            Self::Display => (88, 101, 242),
            Self::Pages => (37, 99, 235),
            Self::Appearance => (63, 66, 76),
            Self::MusicAndLyrics => (244, 63, 94),
            Self::Notifications => (239, 68, 68),
            Self::Widgets => (37, 99, 235),
            Self::AskLuixiang => (245, 158, 11),
            Self::Todo => (34, 197, 94),
            Self::Pomodoro => (139, 92, 246),
            Self::Water => (14, 165, 233),
            Self::Shelf => (245, 158, 11),
            Self::HudAndPopups => (56, 189, 248),
            Self::About => (107, 114, 128),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoolSetting {
    StartWithWindows,
    MinimalNotch,
    MascotEnabled,
    ShowClock,
    Sound,
    HideFullscreen,
    OpenClick,
    PageIcons,
    FastAnimation,
    StatusRing,
    Glass,
    MotionBlur,
    Lyrics,
    Notifications,
    NotificationPreview,
    TodayPage,
    WidgetsEnabled,
    TodoStart,
    TodoEnd,
    TodoOrdered,
    WeekMonday,
    WaterReminder,
    ShelfClear,
    ClipboardEnabled,
    ClipboardKeep,
    HudVolume,
    HudBrightness,
    HudCaps,
    HudLanguage,
    PopupBattery,
    PopupWifi,
    PopupBluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepSetting {
    FocusMinutes,
    ShortBreakMinutes,
    LongBreakMinutes,
    WaterGoalMl,
    SnoozeMinutes,
    GlassTint,
    ClipboardMax,
    WorldClock1,
    WorldClock2,
    CountdownTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    CloseWindow,
    SelectSection(SettingsSection),
    Toggle(BoolSetting),
    SetLanguage(u32),
    SetNotchSize(u32),
    SetNotchStyle(u32),
    SetRingMode(u32),
    SetDisplayIndex(i32),
    SetOpenClick(bool),
    SetFastAnimation(bool),
    SelectWidgetSlot(bool),
    PickWidget(u32),
    PasteGeminiKey,
    ClearGeminiKey,
    StepValue(StepSetting, i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettingsMutation {
    pub settings_changed: bool,
    pub water_changed: bool,
    pub selected_section: Option<SettingsSection>,
    pub close_requested: bool,
    pub paste_gemini_key: bool,
    pub clear_gemini_key: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct MonitorCard {
    pub index: usize,
    pub rect: RectF,
    pub resolution: String,
    pub is_primary: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub enum ControlVisual {
    Toggle {
        checked: bool,
        rect: RectF,
        action: SettingsAction,
    },
    Segmented {
        options: &'static [&'static str],
        selected: usize,
        container: RectF,
        segments: Vec<(RectF, SettingsAction)>,
    },
    InlineSegmented {
        options: &'static [&'static str],
        selected: usize,
        container: RectF,
        segments: Vec<(RectF, SettingsAction)>,
    },
    Stepper {
        value_label: String,
        dec_rect: RectF,
        dec_action: SettingsAction,
        inc_rect: RectF,
        inc_action: SettingsAction,
        value_rect: RectF,
    },
    Badge {
        label: String,
        tone: BadgeTone,
        rect: RectF,
    },
    InfoValue {
        text: String,
        rect: RectF,
    },
    RingGallery {
        selected: u32,
        cards: [(u32, &'static str, RectF); 4],
    },
    MonitorCanvas {
        canvas_rect: RectF,
        monitors: Vec<MonitorCard>,
        reset_pill: Option<RectF>,
        active_label: String,
    },
    StyleGallery {
        selected: u32,
        cards: [(u32, &'static str, &'static str, RectF); 2],
    },
    TodayPreview {
        rect: RectF,
    },
    WidgetPicker {
        editing_right: bool,
        left_tab: RectF,
        right_tab: RectF,
        left_widget: u32,
        right_widget: u32,
        tiles: Vec<(u32, &'static str, RectF)>,
    },
    GeminiKeyActions {
        configured: bool,
        status_text: String,
        status_is_error: bool,
        paste_rect: RectF,
        clear_rect: Option<RectF>,
    },
    AboutHero {
        version: String,
        subtitle: String,
        logo_rect: RectF,
        bounds: RectF,
    },
}

#[derive(Debug, Clone)]
pub struct LaidOutRow {
    pub title: String,
    pub subtitle: Option<String>,
    pub rect: RectF,
    pub control: ControlVisual,
}

#[derive(Debug, Clone)]
pub struct LaidOutGroup {
    pub header: String,
    pub header_rect: RectF,
    pub card_rect: RectF,
    pub borderless: bool,
    pub rows: Vec<LaidOutRow>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettingsHitRegion {
    pub rect: RectF,
    pub action: SettingsAction,
}

#[derive(Debug, Clone)]
pub struct SettingsLayout {
    pub lang: AppLang,
    pub close_rect: RectF,
    pub drag_strip: RectF,
    pub sidebar_items: Vec<(SettingsSection, RectF)>,
    pub heading: &'static str,
    pub heading_rect: RectF,
    pub groups: Vec<LaidOutGroup>,
    pub hit_regions: Vec<SettingsHitRegion>,
}

#[derive(Debug, Clone)]
pub struct SettingsWindowState {
    pub section: SettingsSection,
    pub hovered: Option<SettingsAction>,
    pub widget_slot_right: bool,
    pub gemini_feedback: Option<(String, bool)>,
}

impl Default for SettingsWindowState {
    fn default() -> Self {
        Self {
            section: SettingsSection::General,
            hovered: None,
            widget_slot_right: false,
            gemini_feedback: None,
        }
    }
}

enum RowSpec {
    Toggle {
        title: String,
        subtitle: Option<String>,
        setting: BoolSetting,
        checked: bool,
        compact: bool,
    },
    Segmented {
        title: String,
        subtitle: Option<String>,
        options: &'static [&'static str],
        selected: usize,
        make_action: fn(u32) -> SettingsAction,
    },
    InlineSegmented {
        title: String,
        subtitle: Option<String>,
        options: &'static [&'static str],
        selected: usize,
        actions: [SettingsAction; 2],
    },
    Stepper {
        title: String,
        subtitle: Option<String>,
        value_label: String,
        setting: StepSetting,
        step: i32,
        compact: bool,
    },
    Badge {
        title: String,
        subtitle: Option<String>,
        label: String,
        tone: BadgeTone,
        compact: bool,
    },
    Info {
        title: String,
        subtitle: Option<String>,
        value: String,
        compact: bool,
    },
    RingGallery {
        selected: u32,
    },
    MonitorCanvas {
        monitors: Vec<MonitorInfo>,
        display_index: i32,
    },
    StyleGallery {
        selected: u32,
    },
    TodayPreview,
    WidgetPicker {
        editing_right: bool,
        left_widget: u32,
        right_widget: u32,
    },
    GeminiKeyActions {
        configured: bool,
        status_text: String,
        status_is_error: bool,
    },
    AboutHero {
        version: String,
        subtitle: String,
    },
}

struct GroupSpec {
    header: &'static str,
    rows: Vec<RowSpec>,
}

const LANGUAGE_LABELS: [&str; 2] = ["English", "Español"];
const OPEN_MODES_EN: [&str; 2] = ["Hover", "Click"];
const OPEN_MODES_ES: [&str; 2] = ["Cursor", "Clic"];
const MOTION_SPEEDS_EN: [&str; 2] = ["Normal", "Fast"];
const MOTION_SPEEDS_ES: [&str; 2] = ["Normal", "Rápida"];

fn widget_name_for_lang(idx: usize, lang: AppLang) -> &'static str {
    match (lang, idx) {
        (AppLang::Es, 0) => "Esta semana",
        (AppLang::Es, 1) => "Agua",
        (AppLang::Es, 2) => "Enfoque hoy",
        (AppLang::Es, 3) => "Reloj mundial",
        (AppLang::Es, 4) => "Batería",
        (AppLang::Es, 5) => "Luna",
        (AppLang::Es, 6) => "Cuenta atrás",
        (AppLang::Es, 7) => "Clima",
        _ => WIDGET_NAMES.get(idx).copied().unwrap_or("Widget"),
    }
}

pub fn compute_settings_layout(
    ui: &SettingsWindowState,
    settings: &Settings,
    water: &WaterTracker,
    services: &ServiceRegistry,
    monitors: &[MonitorInfo],
) -> SettingsLayout {
    let close_rect = RectF::new(10.0, 10.0, 30.0, 30.0);
    let drag_strip = RectF::new(34.0, 0.0, SETTINGS_WIDTH as f32, TITLE_STRIP_HEIGHT);

    let mut hit_regions = Vec::with_capacity(56);
    hit_regions.push(SettingsHitRegion {
        rect: close_rect,
        action: SettingsAction::CloseWindow,
    });

    let mut sidebar_items = Vec::with_capacity(SettingsSection::ALL.len());
    let mut sy = 42.0;
    for item in SettingsSection::ALL {
        let rect = RectF::new(10.0, sy, SIDEBAR_WIDTH - 10.0, sy + 29.0);
        sidebar_items.push((item, rect));
        hit_regions.push(SettingsHitRegion {
            rect,
            action: SettingsAction::SelectSection(item),
        });
        sy += 33.2;
    }

    let content_left = SIDEBAR_WIDTH + 22.0;
    let content_right = (SETTINGS_WIDTH as f32) - 22.0;
    let heading_rect = RectF::new(content_left, 15.0, content_right, 43.0);

    let lang = settings.app_lang();
    let specs = build_section_specs(ui, settings, water, services, monitors);
    let mut groups = Vec::with_capacity(specs.len());
    let mut y = if ui.section == SettingsSection::About {
        28.0
    } else {
        48.0
    };

    for group_spec in specs {
        let borderless = group_spec.header.is_empty();
        let header_rect = if borderless {
            RectF::new(content_left + 2.0, y, content_right, y)
        } else {
            let r = RectF::new(content_left + 2.0, y, content_right, y + 15.0);
            y += 18.0;
            r
        };

        let card_top = y;
        let mut rows = Vec::with_capacity(group_spec.rows.len());

        for row_spec in group_spec.rows {
            let row_h = match &row_spec {
                RowSpec::Segmented { .. } => 70.0,
                RowSpec::InlineSegmented { subtitle, .. } => {
                    if subtitle.is_some() {
                        43.0
                    } else {
                        38.0
                    }
                }
                RowSpec::RingGallery { .. } => 96.0,
                RowSpec::MonitorCanvas { .. } => 196.0,
                RowSpec::StyleGallery { .. } => 108.0,
                RowSpec::TodayPreview => 94.0,
                RowSpec::WidgetPicker { .. } => 216.0,
                RowSpec::GeminiKeyActions { .. } => 60.0,
                RowSpec::AboutHero { .. } => 168.0,
                RowSpec::Toggle {
                    subtitle, compact, ..
                }
                | RowSpec::Stepper {
                    subtitle, compact, ..
                }
                | RowSpec::Badge {
                    subtitle, compact, ..
                }
                | RowSpec::Info {
                    subtitle, compact, ..
                } => {
                    if *compact {
                        29.0
                    } else if subtitle.is_some() {
                        42.0
                    } else {
                        36.0
                    }
                }
            };

            let row_rect = RectF::new(content_left, y, content_right, y + row_h);
            let cy = row_rect.center().1;

            let (title, subtitle, control) = match row_spec {
                RowSpec::Toggle {
                    title,
                    subtitle,
                    setting,
                    checked,
                    ..
                } => {
                    let action = SettingsAction::Toggle(setting);
                    let toggle_rect = RectF::new(
                        row_rect.right - 52.0,
                        cy - 10.5,
                        row_rect.right - 14.0,
                        cy + 10.5,
                    );
                    hit_regions.push(SettingsHitRegion {
                        rect: toggle_rect,
                        action,
                    });
                    (
                        title,
                        subtitle,
                        ControlVisual::Toggle {
                            checked,
                            rect: toggle_rect,
                            action,
                        },
                    )
                }
                RowSpec::Segmented {
                    title,
                    subtitle,
                    options,
                    selected,
                    make_action,
                } => {
                    let container = RectF::new(
                        row_rect.left + 14.0,
                        row_rect.bottom - 30.0,
                        row_rect.right - 14.0,
                        row_rect.bottom - 6.0,
                    );
                    let count = options.len().max(1);
                    let seg_w = container.width() / (count as f32);
                    let mut segments = Vec::with_capacity(count);
                    for idx in 0..count {
                        let left = container.left + (idx as f32) * seg_w;
                        let seg_rect = RectF::new(
                            left + 2.0,
                            container.top + 2.0,
                            left + seg_w - 2.0,
                            container.bottom - 2.0,
                        );
                        let action = make_action(idx as u32);
                        hit_regions.push(SettingsHitRegion {
                            rect: seg_rect,
                            action,
                        });
                        segments.push((seg_rect, action));
                    }
                    (
                        title,
                        subtitle,
                        ControlVisual::Segmented {
                            options,
                            selected: selected.min(count.saturating_sub(1)),
                            container,
                            segments,
                        },
                    )
                }
                RowSpec::InlineSegmented {
                    title,
                    subtitle,
                    options,
                    selected,
                    actions,
                } => {
                    let container = RectF::new(
                        row_rect.right - 146.0,
                        cy - 12.0,
                        row_rect.right - 14.0,
                        cy + 12.0,
                    );
                    let seg_w = container.width() * 0.5;
                    let mut segments = Vec::with_capacity(2);
                    for idx in 0..2usize {
                        let left = container.left + (idx as f32) * seg_w;
                        let seg_rect = RectF::new(
                            left + 2.0,
                            container.top + 2.0,
                            left + seg_w - 2.0,
                            container.bottom - 2.0,
                        );
                        let action = actions[idx];
                        hit_regions.push(SettingsHitRegion {
                            rect: seg_rect,
                            action,
                        });
                        segments.push((seg_rect, action));
                    }
                    (
                        title,
                        subtitle,
                        ControlVisual::InlineSegmented {
                            options,
                            selected: selected.min(1),
                            container,
                            segments,
                        },
                    )
                }
                RowSpec::Stepper {
                    title,
                    subtitle,
                    value_label,
                    setting,
                    step,
                    ..
                } => {
                    let inc_rect = RectF::new(
                        row_rect.right - 38.0,
                        cy - 11.0,
                        row_rect.right - 14.0,
                        cy + 11.0,
                    );
                    let value_rect = RectF::new(
                        row_rect.right - 150.0,
                        cy - 11.0,
                        row_rect.right - 40.0,
                        cy + 11.0,
                    );
                    let dec_rect = RectF::new(
                        row_rect.right - 176.0,
                        cy - 11.0,
                        row_rect.right - 152.0,
                        cy + 11.0,
                    );
                    let dec_action = SettingsAction::StepValue(setting, -step);
                    let inc_action = SettingsAction::StepValue(setting, step);
                    hit_regions.push(SettingsHitRegion {
                        rect: dec_rect,
                        action: dec_action,
                    });
                    hit_regions.push(SettingsHitRegion {
                        rect: inc_rect,
                        action: inc_action,
                    });
                    (
                        title,
                        subtitle,
                        ControlVisual::Stepper {
                            value_label,
                            dec_rect,
                            dec_action,
                            inc_rect,
                            inc_action,
                            value_rect,
                        },
                    )
                }
                RowSpec::Badge {
                    title,
                    subtitle,
                    label,
                    tone,
                    ..
                } => {
                    let rect = RectF::new(
                        row_rect.right - 84.0,
                        cy - 9.5,
                        row_rect.right - 14.0,
                        cy + 9.5,
                    );
                    (title, subtitle, ControlVisual::Badge { label, tone, rect })
                }
                RowSpec::Info {
                    title,
                    subtitle,
                    value,
                    ..
                } => {
                    let val_w = ((value.chars().count() as f32) * 6.8 + 14.0).clamp(76.0, 172.0);
                    let rect = RectF::new(
                        row_rect.right - 14.0 - val_w,
                        cy - 10.0,
                        row_rect.right - 14.0,
                        cy + 10.0,
                    );
                    (
                        title,
                        subtitle,
                        ControlVisual::InfoValue { text: value, rect },
                    )
                }
                RowSpec::RingGallery { selected } => {
                    let labels = [
                        lang.tr("Auto", "Auto"),
                        lang.tr("Water", "Agua"),
                        lang.tr("To-do", "Tareas"),
                        lang.tr("Off", "No"),
                    ];
                    let pad = 12.0;
                    let gap = 10.0;
                    let card_w = (row_rect.width() - pad * 2.0 - gap * 3.0) / 4.0;
                    let top = row_rect.top + 10.0;
                    let bottom = row_rect.bottom - 10.0;
                    let mut cards = [(0u32, "", RectF::new(0.0, 0.0, 0.0, 0.0)); 4];
                    for idx in 0..4usize {
                        let left = row_rect.left + pad + (idx as f32) * (card_w + gap);
                        let rect = RectF::new(left, top, left + card_w, bottom);
                        cards[idx] = (idx as u32, labels[idx], rect);
                        hit_regions.push(SettingsHitRegion {
                            rect,
                            action: SettingsAction::SetRingMode(idx as u32),
                        });
                    }
                    (
                        String::new(),
                        None,
                        ControlVisual::RingGallery { selected, cards },
                    )
                }
                RowSpec::MonitorCanvas {
                    monitors: mons,
                    display_index,
                } => {
                    let canvas_rect = RectF::new(
                        row_rect.left + 12.0,
                        row_rect.top + 12.0,
                        row_rect.right - 12.0,
                        row_rect.bottom - 38.0,
                    );
                    let inner_bounds = RectF::new(
                        canvas_rect.left + 18.0,
                        canvas_rect.top + 14.0,
                        canvas_rect.right - 18.0,
                        canvas_rect.bottom - 14.0,
                    );
                    let effective = resolve_target_monitor(&mons, display_index);
                    let projected = project_monitors_into_box(&mons, inner_bounds);
                    let mut cards = Vec::with_capacity(projected.len());
                    for (idx, rect) in projected {
                        if let Some(m) = mons.iter().find(|item| item.index == idx) {
                            let is_active = m.index == effective.index;
                            let inset_rect = RectF::new(
                                rect.left + 3.0,
                                rect.top + 3.0,
                                (rect.right - 3.0).max(rect.left + 20.0),
                                (rect.bottom - 3.0).max(rect.top + 20.0),
                            );
                            hit_regions.push(SettingsHitRegion {
                                rect: inset_rect,
                                action: SettingsAction::SetDisplayIndex(m.index as i32),
                            });
                            cards.push(MonitorCard {
                                index: m.index,
                                rect: inset_rect,
                                resolution: m.resolution_label(),
                                is_primary: m.is_primary,
                                is_active,
                            });
                        }
                    }

                    let reset_pill = if display_index >= 0 {
                        let pill = RectF::new(
                            row_rect.right - 146.0,
                            row_rect.bottom - 30.0,
                            row_rect.right - 12.0,
                            row_rect.bottom - 8.0,
                        );
                        hit_regions.push(SettingsHitRegion {
                            rect: pill,
                            action: SettingsAction::SetDisplayIndex(-1),
                        });
                        Some(pill)
                    } else {
                        None
                    };

                    let active_label = if display_index < 0 {
                        format!(
                            "{} · {}",
                            lang.tr("Main display (Auto)", "Pantalla principal (Auto)"),
                            effective.resolution_label()
                        )
                    } else {
                        format!(
                            "{} {} · {}",
                            lang.tr("Display", "Pantalla"),
                            effective.index + 1,
                            effective.resolution_label()
                        )
                    };

                    (
                        String::new(),
                        None,
                        ControlVisual::MonitorCanvas {
                            canvas_rect,
                            monitors: cards,
                            reset_pill,
                            active_label,
                        },
                    )
                }
                RowSpec::StyleGallery { selected } => {
                    let pad = 12.0;
                    let gap = 12.0;
                    let card_w = (row_rect.width() - pad * 2.0 - gap) * 0.5;
                    let top = row_rect.top + 10.0;
                    let bottom = row_rect.bottom - 10.0;
                    let r0 = RectF::new(row_rect.left + pad, top, row_rect.left + pad + card_w, bottom);
                    let r1 = RectF::new(r0.right + gap, top, r0.right + gap + card_w, bottom);
                    hit_regions.push(SettingsHitRegion {
                        rect: r0,
                        action: SettingsAction::SetNotchStyle(0),
                    });
                    hit_regions.push(SettingsHitRegion {
                        rect: r1,
                        action: SettingsAction::SetNotchStyle(1),
                    });
                    let cards = [
                        (
                            0,
                            lang.tr("Classic", "Clásico"),
                            lang.tr("Joined to the top edge", "Unido al borde superior"),
                            r0,
                        ),
                        (
                            1,
                            lang.tr("Floating", "Flotante"),
                            lang.tr("Floats just below the top edge", "Flota bajo el borde superior"),
                            r1,
                        ),
                    ];
                    (
                        String::new(),
                        None,
                        ControlVisual::StyleGallery { selected, cards },
                    )
                }
                RowSpec::TodayPreview => {
                    let rect = RectF::new(
                        row_rect.left + 12.0,
                        row_rect.top + 10.0,
                        row_rect.right - 12.0,
                        row_rect.bottom - 10.0,
                    );
                    (String::new(), None, ControlVisual::TodayPreview { rect })
                }
                RowSpec::WidgetPicker {
                    editing_right,
                    left_widget,
                    right_widget,
                } => {
                    let pad = 12.0;
                    let tab_top = row_rect.top + 10.0;
                    let tab_bottom = tab_top + 26.0;
                    let tab_w = (row_rect.width() - pad * 2.0 - 8.0) * 0.5;
                    let left_tab = RectF::new(
                        row_rect.left + pad,
                        tab_top,
                        row_rect.left + pad + tab_w,
                        tab_bottom,
                    );
                    let right_tab = RectF::new(
                        left_tab.right + 8.0,
                        tab_top,
                        left_tab.right + 8.0 + tab_w,
                        tab_bottom,
                    );
                    hit_regions.push(SettingsHitRegion {
                        rect: left_tab,
                        action: SettingsAction::SelectWidgetSlot(false),
                    });
                    hit_regions.push(SettingsHitRegion {
                        rect: right_tab,
                        action: SettingsAction::SelectWidgetSlot(true),
                    });

                    let grid_top = tab_bottom + 10.0;
                    let gap_x = 8.0;
                    let gap_y = 8.0;
                    let tile_w = (row_rect.width() - pad * 2.0 - gap_x * 2.0) / 3.0;
                    let tile_h = 48.0;
                    let mut tiles = Vec::with_capacity(WIDGET_NAMES.len());
                    for idx in 0..WIDGET_NAMES.len() {
                        let name = widget_name_for_lang(idx, lang);
                        let col = idx % 3;
                        let row_i = idx / 3;
                        let l = row_rect.left + pad + (col as f32) * (tile_w + gap_x);
                        let t = grid_top + (row_i as f32) * (tile_h + gap_y);
                        let tile_rect = RectF::new(l, t, l + tile_w, t + tile_h);
                        hit_regions.push(SettingsHitRegion {
                            rect: tile_rect,
                            action: SettingsAction::PickWidget(idx as u32),
                        });
                        tiles.push((idx as u32, name, tile_rect));
                    }

                    (
                        String::new(),
                        None,
                        ControlVisual::WidgetPicker {
                            editing_right,
                            left_tab,
                            right_tab,
                            left_widget,
                            right_widget,
                            tiles,
                        },
                    )
                }
                RowSpec::GeminiKeyActions {
                    configured,
                    status_text,
                    status_is_error,
                } => {
                    let clear_rect = if configured {
                        let r = RectF::new(
                            row_rect.right - 68.0,
                            row_rect.top + 11.0,
                            row_rect.right - 14.0,
                            row_rect.top + 35.0,
                        );
                        hit_regions.push(SettingsHitRegion {
                            rect: r,
                            action: SettingsAction::ClearGeminiKey,
                        });
                        Some(r)
                    } else {
                        None
                    };
                    let paste_right = clear_rect.map(|r| r.left - 8.0).unwrap_or(row_rect.right - 14.0);
                    let paste_rect = RectF::new(
                        paste_right - 88.0,
                        row_rect.top + 11.0,
                        paste_right,
                        row_rect.top + 35.0,
                    );
                    hit_regions.push(SettingsHitRegion {
                        rect: paste_rect,
                        action: SettingsAction::PasteGeminiKey,
                    });
                    (
                        lang.tr("Gemini API key", "Clave API de Gemini").to_string(),
                        Some(
                            lang.tr(
                                "Free key: aistudio.google.com > Get API key",
                                "Clave gratis: aistudio.google.com > Get API key",
                            )
                            .to_string(),
                        ),
                        ControlVisual::GeminiKeyActions {
                            configured,
                            status_text,
                            status_is_error,
                            paste_rect,
                            clear_rect,
                        },
                    )
                }
                RowSpec::AboutHero { version, subtitle } => {
                    let cx = row_rect.center().0;
                    let logo_rect = RectF::new(
                        cx - 36.0,
                        row_rect.top + 8.0,
                        cx + 36.0,
                        row_rect.top + 80.0,
                    );
                    (
                        String::new(),
                        None,
                        ControlVisual::AboutHero {
                            version,
                            subtitle,
                            logo_rect,
                            bounds: row_rect,
                        },
                    )
                }
            };

            rows.push(LaidOutRow {
                title,
                subtitle,
                rect: row_rect,
                control,
            });
            y += row_h;
        }

        let card_rect = RectF::new(content_left, card_top, content_right, y);
        groups.push(LaidOutGroup {
            header: group_spec.header.to_string(),
            header_rect,
            card_rect,
            borderless,
            rows,
        });
        y += if borderless { 14.0 } else { 10.0 };
    }

    let heading = if ui.section == SettingsSection::About {
        ""
    } else {
        ui.section.heading_for(lang)
    };

    SettingsLayout {
        lang,
        close_rect,
        drag_strip,
        sidebar_items,
        heading,
        heading_rect,
        groups,
        hit_regions,
    }
}

pub fn hit_test_settings(layout: &SettingsLayout, x: f32, y: f32) -> Option<SettingsAction> {
    layout
        .hit_regions
        .iter()
        .find(|region| region.rect.contains(x, y))
        .map(|region| region.action)
}

pub fn apply_settings_action(
    ui: &mut SettingsWindowState,
    settings: &mut Settings,
    water: &mut WaterTracker,
    action: SettingsAction,
) -> SettingsMutation {
    let mut mutation = SettingsMutation::default();
    match action {
        SettingsAction::CloseWindow => {
            mutation.close_requested = true;
        }
        SettingsAction::SelectSection(section) => {
            mutation.selected_section = Some(section);
        }
        SettingsAction::SetLanguage(idx) => {
            let clamped = idx.min(1);
            if settings.language != clamped {
                settings.language = clamped;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetNotchSize(idx) => {
            let clamped = idx.min(MAX_NOTCH_SIZE_INDEX);
            if settings.notch_size_index != clamped {
                settings.notch_size_index = clamped;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetNotchStyle(idx) => {
            let clamped = idx.min(1);
            if settings.notch_style != clamped {
                settings.notch_style = clamped;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetRingMode(mode) => {
            let clamped = mode.min(3);
            if settings.ring_mode != clamped {
                settings.ring_mode = clamped;
                settings.status_ring = clamped != 3;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetDisplayIndex(idx) => {
            let normalized = if idx < 0 { -1 } else { idx };
            if settings.display_index != normalized {
                settings.display_index = normalized;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetOpenClick(open_click) => {
            if settings.open_click != open_click {
                settings.open_click = open_click;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SetFastAnimation(fast) => {
            if settings.fast_animation != fast {
                settings.fast_animation = fast;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::SelectWidgetSlot(right) => {
            ui.widget_slot_right = right;
        }
        SettingsAction::PickWidget(widget_id) => {
            let clamped = widget_id.min((WIDGET_NAMES.len() - 1) as u32);
            let slot = if ui.widget_slot_right {
                &mut settings.widget_right
            } else {
                &mut settings.widget_left
            };
            if *slot != clamped {
                *slot = clamped;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::PasteGeminiKey => {
            mutation.paste_gemini_key = true;
        }
        SettingsAction::ClearGeminiKey => {
            mutation.clear_gemini_key = true;
        }
        SettingsAction::Toggle(BoolSetting::WaterReminder) => {
            water.toggle_reminder();
            mutation.water_changed = true;
        }
        SettingsAction::Toggle(BoolSetting::StatusRing) => {
            if settings.ring_mode == 3 {
                settings.ring_mode = 0;
                settings.status_ring = true;
            } else {
                settings.ring_mode = 3;
                settings.status_ring = false;
            }
            mutation.settings_changed = true;
        }
        SettingsAction::Toggle(flag) => {
            let slot = match flag {
                BoolSetting::StartWithWindows => &mut settings.start_with_windows,
                BoolSetting::MinimalNotch => &mut settings.minimal_notch,
                BoolSetting::MascotEnabled => &mut settings.mascot_enabled,
                BoolSetting::ShowClock => &mut settings.show_clock,
                BoolSetting::Sound => &mut settings.sound,
                BoolSetting::HideFullscreen => &mut settings.hide_fullscreen,
                BoolSetting::OpenClick => &mut settings.open_click,
                BoolSetting::PageIcons => &mut settings.page_icons,
                BoolSetting::FastAnimation => &mut settings.fast_animation,
                BoolSetting::Glass => &mut settings.glass,
                BoolSetting::MotionBlur => &mut settings.motion_blur,
                BoolSetting::Lyrics => &mut settings.lyrics,
                BoolSetting::Notifications => &mut settings.notifications,
                BoolSetting::NotificationPreview => &mut settings.notification_preview,
                BoolSetting::TodayPage => &mut settings.today_page,
                BoolSetting::WidgetsEnabled => &mut settings.widgets_enabled,
                BoolSetting::TodoStart => &mut settings.todo_start,
                BoolSetting::TodoEnd => &mut settings.todo_end,
                BoolSetting::TodoOrdered => &mut settings.todo_ordered,
                BoolSetting::WeekMonday => &mut settings.week_monday,
                BoolSetting::ShelfClear => &mut settings.shelf_clear,
                BoolSetting::ClipboardEnabled => &mut settings.clipboard_enabled,
                BoolSetting::ClipboardKeep => &mut settings.clipboard_keep,
                BoolSetting::HudVolume => &mut settings.hud_volume,
                BoolSetting::HudBrightness => &mut settings.hud_brightness,
                BoolSetting::HudCaps => &mut settings.hud_caps,
                BoolSetting::HudLanguage => &mut settings.hud_language,
                BoolSetting::PopupBattery => &mut settings.popup_battery,
                BoolSetting::PopupWifi => &mut settings.popup_wifi,
                BoolSetting::PopupBluetooth => &mut settings.popup_bluetooth,
                BoolSetting::WaterReminder | BoolSetting::StatusRing => unreachable!(),
            };
            *slot = !*slot;
            mutation.settings_changed = true;
        }
        SettingsAction::StepValue(StepSetting::WaterGoalMl, delta) => {
            let next = (water.goal_ml as i32 + delta).clamp(500, 4000) as u32;
            if next != water.goal_ml {
                water.goal_ml = next;
                mutation.water_changed = true;
            }
        }
        SettingsAction::StepValue(StepSetting::WorldClock1, delta) => {
            let len = WORLD_CLOCK_CITIES.len() as i32;
            let next = ((settings.world_clock_1 as i32) + delta).rem_euclid(len) as u32;
            if next != settings.world_clock_1 {
                settings.world_clock_1 = next;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::StepValue(StepSetting::WorldClock2, delta) => {
            let len = WORLD_CLOCK_CITIES.len() as i32;
            let next = ((settings.world_clock_2 as i32) + delta).rem_euclid(len) as u32;
            if next != settings.world_clock_2 {
                settings.world_clock_2 = next;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::StepValue(StepSetting::CountdownTarget, delta) => {
            let len = COUNTDOWN_TARGETS.len() as i32;
            let next = ((settings.countdown_target as i32) + delta).rem_euclid(len) as u32;
            if next != settings.countdown_target {
                settings.countdown_target = next;
                mutation.settings_changed = true;
            }
        }
        SettingsAction::StepValue(setting, delta) => {
            let (slot, min, max) = match setting {
                StepSetting::FocusMinutes => (&mut settings.focus_minutes, 5, 90),
                StepSetting::ShortBreakMinutes => (&mut settings.short_break_minutes, 1, 30),
                StepSetting::LongBreakMinutes => (&mut settings.long_break_minutes, 5, 60),
                StepSetting::SnoozeMinutes => (&mut settings.snooze_minutes, 5, 60),
                StepSetting::GlassTint => (&mut settings.glass_tint, 10, 90),
                StepSetting::ClipboardMax => (&mut settings.clipboard_max, 5, 30),
                StepSetting::WaterGoalMl
                | StepSetting::WorldClock1
                | StepSetting::WorldClock2
                | StepSetting::CountdownTarget => unreachable!(),
            };
            let next = (*slot as i32 + delta).clamp(min, max) as u32;
            if next != *slot {
                *slot = next;
                mutation.settings_changed = true;
            }
        }
    }
    mutation
}

fn build_section_specs(
    ui: &SettingsWindowState,
    s: &Settings,
    water: &WaterTracker,
    services: &ServiceRegistry,
    monitors: &[MonitorInfo],
) -> Vec<GroupSpec> {
    let lang = s.app_lang();
    match ui.section {
        SettingsSection::General => vec![
            GroupSpec {
                header: lang.tr("Startup", "Inicio"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Start with Windows", "Iniciar con Windows").to_string(),
                        subtitle: None,
                        setting: BoolSetting::StartWithWindows,
                        checked: s.start_with_windows,
                        compact: false,
                    },
                    RowSpec::InlineSegmented {
                        title: lang.tr("Language", "Idioma").to_string(),
                        subtitle: None,
                        options: &LANGUAGE_LABELS,
                        selected: s.language.min(1) as usize,
                        actions: [
                            SettingsAction::SetLanguage(0),
                            SettingsAction::SetLanguage(1),
                        ],
                    },
                ],
            },
            GroupSpec {
                header: "Notch",
                rows: vec![
                    RowSpec::Segmented {
                        title: lang.tr("Size", "Tamaño").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Applies immediately to the notch preview",
                                "Se aplica al instante a la vista previa",
                            )
                            .to_string(),
                        ),
                        options: &NOTCH_SIZE_LABELS,
                        selected: s.notch_size_index as usize,
                        make_action: SettingsAction::SetNotchSize,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Minimal notch", "Notch minimalista").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "A smaller pill when nothing is playing",
                                "Una píldora más pequeña sin reproducción",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::MinimalNotch,
                        checked: s.minimal_notch,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Luixiang mascot", "Mascota Luixiang").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "A little friend that lives in the notch",
                                "Un pequeño compañero que vive en el notch",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::MascotEnabled,
                        checked: s.mascot_enabled,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Date & time", "Fecha y hora").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "The clock and date beside the status ring",
                                "El reloj y la fecha junto al anillo de estado",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::ShowClock,
                        checked: s.show_clock,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("Sounds", "Sonidos"),
                rows: vec![RowSpec::Toggle {
                    title: lang.tr("Reminder sounds", "Sonidos de aviso").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Chimes for Pomodoro, To-do and Water",
                            "Avisos para Pomodoro, Tareas y Agua",
                        )
                        .to_string(),
                    ),
                    setting: BoolSetting::Sound,
                    checked: s.sound,
                    compact: false,
                }],
            },
            GroupSpec {
                header: lang.tr("Full screen", "Pantalla completa"),
                rows: vec![RowSpec::Toggle {
                    title: lang.tr("Hide in full screen", "Ocultar en pantalla completa").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Games, videos and slides that fill the screen",
                            "Juegos, videos y presentaciones a pantalla completa",
                        )
                        .to_string(),
                    ),
                    setting: BoolSetting::HideFullscreen,
                    checked: s.hide_fullscreen,
                    compact: false,
                }],
            },
        ],
        SettingsSection::Display => {
            let mons = if monitors.is_empty() {
                vec![MonitorInfo {
                    index: 0,
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1080,
                    is_primary: true,
                }]
            } else {
                monitors.to_vec()
            };
            vec![
                GroupSpec {
                    header: lang.tr("Ring next to the clock", "Anillo junto al reloj"),
                    rows: vec![RowSpec::RingGallery {
                        selected: s.ring_mode.min(3),
                    }],
                },
                GroupSpec {
                    header: lang.tr("Notch screen", "Pantalla del notch"),
                    rows: vec![RowSpec::MonitorCanvas {
                        monitors: mons,
                        display_index: s.display_index,
                    }],
                },
                GroupSpec {
                    header: lang.tr("Full screen", "Pantalla completa"),
                    rows: vec![RowSpec::Toggle {
                        title: lang.tr("Hide in full screen", "Ocultar en pantalla completa").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Pause overlay during exclusive games and video",
                                "Pausa el notch en juegos y video exclusivos",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::HideFullscreen,
                        checked: s.hide_fullscreen,
                        compact: false,
                    }],
                },
            ]
        }
        SettingsSection::Pages => {
            let pages = enabled_pages(s.widgets_enabled);
            let names = pages
                .iter()
                .map(|p| p.label_for(lang))
                .collect::<Vec<_>>()
                .join(" · ");
            vec![
                GroupSpec {
                    header: lang.tr("Navigation", "Navegación"),
                    rows: vec![
                        RowSpec::Toggle {
                            title: lang.tr("Dock page icons", "Iconos del dock").to_string(),
                            subtitle: Some(
                                lang.tr(
                                    "Expand bottom dots into quick-switch icons on hover",
                                    "Expande los puntos inferiores en iconos al pasar el cursor",
                                )
                                .to_string(),
                            ),
                            setting: BoolSetting::PageIcons,
                            checked: s.page_icons,
                            compact: false,
                        },
                        RowSpec::Toggle {
                            title: lang.tr("Status ring", "Anillo de estado").to_string(),
                            subtitle: Some(
                                lang.tr(
                                    "Show circular status ring next to the clock",
                                    "Muestra el anillo circular junto al reloj",
                                )
                                .to_string(),
                            ),
                            setting: BoolSetting::StatusRing,
                            checked: s.ring_mode != 3,
                            compact: false,
                        },
                    ],
                },
                GroupSpec {
                    header: lang.tr("Included pages", "Páginas incluidas"),
                    rows: vec![RowSpec::Info {
                        title: lang.tr("Active workspace", "Espacio activo").to_string(),
                        subtitle: Some(names),
                        value: format!("{} {}", pages.len(), lang.tr("pages", "páginas")),
                        compact: false,
                    }],
                },
            ]
        }
        SettingsSection::Appearance => vec![
            GroupSpec {
                header: lang.tr("Notch style", "Estilo del notch"),
                rows: vec![
                    RowSpec::StyleGallery {
                        selected: s.notch_style.min(1),
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Glass", "Cristal").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Translucent dark glass backdrop with subtle rim",
                                "Fondo oscuro translúcido con borde sutil",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::Glass,
                        checked: s.glass,
                        compact: false,
                    },
                    RowSpec::Stepper {
                        title: lang.tr("Glass tint", "Tinte de cristal").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Opacity level for the glass surface",
                                "Nivel de opacidad del efecto cristal",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{}%", s.glass_tint),
                        setting: StepSetting::GlassTint,
                        step: 10,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: "Notch",
                rows: vec![
                    RowSpec::InlineSegmented {
                        title: lang.tr("Open the notch", "Abrir el notch").to_string(),
                        subtitle: None,
                        options: match lang {
                            AppLang::En => &OPEN_MODES_EN,
                            AppLang::Es => &OPEN_MODES_ES,
                        },
                        selected: usize::from(s.open_click),
                        actions: [
                            SettingsAction::SetOpenClick(false),
                            SettingsAction::SetOpenClick(true),
                        ],
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Page icons", "Iconos de página").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show the floating dock strip on bottom hover",
                                "Muestra la barra flotante al pasar por abajo",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::PageIcons,
                        checked: s.page_icons,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("Motion", "Movimiento"),
                rows: vec![
                    RowSpec::InlineSegmented {
                        title: lang.tr("Animation speed", "Velocidad de animación").to_string(),
                        subtitle: None,
                        options: match lang {
                            AppLang::En => &MOTION_SPEEDS_EN,
                            AppLang::Es => &MOTION_SPEEDS_ES,
                        },
                        selected: usize::from(s.fast_animation),
                        actions: [
                            SettingsAction::SetFastAnimation(false),
                            SettingsAction::SetFastAnimation(true),
                        ],
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Motion blur", "Desenfoque de movimiento").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Soften rapid page transitions",
                                "Suaviza las transiciones rápidas de página",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::MotionBlur,
                        checked: s.motion_blur,
                        compact: false,
                    },
                ],
            },
        ],
        SettingsSection::MusicAndLyrics => {
            let smtc_status = services
                .status(ServiceId::MediaSmtc)
                .cloned()
                .unwrap_or(ServiceStatus::Offline);
            let smtc_tone = status_to_tone(&smtc_status);
            vec![GroupSpec {
                header: lang.tr("Playback", "Reproducción"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Synced lyrics", "Letras sincronizadas").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Display time-coded lyrics panel on Music page",
                                "Muestra el panel de letras en la página Música",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::Lyrics,
                        checked: s.lyrics,
                        compact: false,
                    },
                    RowSpec::Badge {
                        title: lang.tr("Media session (SMTC)", "Sesión multimedia (SMTC)").to_string(),
                        subtitle: Some("Windows System Media Transport Controls".to_string()),
                        label: smtc_status.label_for(lang).to_string(),
                        tone: smtc_tone,
                        compact: false,
                    },
                ],
            }]
        }
        SettingsSection::Notifications => vec![
            GroupSpec {
                header: lang.tr("In the notch", "En el notch"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Show notifications", "Mostrar notificaciones").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Display compact alerts inside the notch",
                                "Muestra alertas compactas dentro del notch",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::Notifications,
                        checked: s.notifications,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Show message preview", "Vista previa del mensaje").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Include message body text in the notification banner",
                                "Incluye el texto del mensaje en la notificación",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::NotificationPreview,
                        checked: s.notification_preview,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("Today page", "Página Hoy"),
                rows: vec![
                    RowSpec::TodayPreview,
                    RowSpec::Toggle {
                        title: lang.tr("Show Today page", "Mostrar página Hoy").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Recent alerts and agenda snapshot inside the notch",
                                "Alertas recientes y resumen de agenda en el notch",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::TodayPage,
                        checked: s.today_page,
                        compact: false,
                    },
                ],
            },
        ],
        SettingsSection::Widgets => {
            let city1 = WORLD_CLOCK_CITIES[(s.world_clock_1 as usize) % WORLD_CLOCK_CITIES.len()].0;
            let city2 = WORLD_CLOCK_CITIES[(s.world_clock_2 as usize) % WORLD_CLOCK_CITIES.len()].0;
            let countdown = COUNTDOWN_TARGETS[(s.countdown_target as usize) % COUNTDOWN_TARGETS.len()].0;
            vec![
                GroupSpec {
                    header: lang.tr("Widgets page", "Página Widgets"),
                    rows: vec![RowSpec::Toggle {
                        title: lang.tr("Show Widgets page", "Mostrar página Widgets").to_string(),
                        subtitle: None,
                        setting: BoolSetting::WidgetsEnabled,
                        checked: s.widgets_enabled,
                        compact: false,
                    }],
                },
                GroupSpec {
                    header: lang.tr("Choose widgets", "Elegir widgets"),
                    rows: vec![RowSpec::WidgetPicker {
                        editing_right: ui.widget_slot_right,
                        left_widget: s.widget_left.min((WIDGET_NAMES.len() - 1) as u32),
                        right_widget: s.widget_right.min((WIDGET_NAMES.len() - 1) as u32),
                    }],
                },
                GroupSpec {
                    header: lang.tr("Options", "Opciones"),
                    rows: vec![
                        RowSpec::Stepper {
                            title: lang.tr("World clock, first city", "Reloj mundial, primera ciudad").to_string(),
                            subtitle: None,
                            value_label: city1.to_string(),
                            setting: StepSetting::WorldClock1,
                            step: 1,
                            compact: false,
                        },
                        RowSpec::Stepper {
                            title: lang.tr("World clock, second city", "Reloj mundial, segunda ciudad").to_string(),
                            subtitle: None,
                            value_label: city2.to_string(),
                            setting: StepSetting::WorldClock2,
                            step: 1,
                            compact: false,
                        },
                        RowSpec::Stepper {
                            title: lang.tr("Countdown to", "Cuenta atrás hasta").to_string(),
                            subtitle: None,
                            value_label: countdown.to_string(),
                            setting: StepSetting::CountdownTarget,
                            step: 1,
                            compact: false,
                        },
                    ],
                },
            ]
        }
        SettingsSection::AskLuixiang => {
            let gemini_ready = matches!(
                services.status(ServiceId::AiGemini),
                Some(ServiceStatus::Ready | ServiceStatus::Configured)
            );
            let (status_text, status_is_error) = match &ui.gemini_feedback {
                Some((msg, is_err)) => (msg.clone(), *is_err),
                None if gemini_ready => (
                    lang.tr("Configured · DPAPI", "Configurada · DPAPI").to_string(),
                    false,
                ),
                None => (lang.tr("Not set", "Sin configurar").to_string(), false),
            };
            let service_rows = services
                .entries()
                .iter()
                .map(|entry| RowSpec::Badge {
                    title: entry.descriptor.name.to_string(),
                    subtitle: None,
                    label: entry.status.label_for(lang).to_string(),
                    tone: status_to_tone(&entry.status),
                    compact: true,
                })
                .collect();

            vec![
                GroupSpec {
                    header: "Gemini",
                    rows: vec![RowSpec::GeminiKeyActions {
                        configured: gemini_ready,
                        status_text,
                        status_is_error,
                    }],
                },
                GroupSpec {
                    header: lang.tr("Ask", "Preguntar"),
                    rows: vec![
                        RowSpec::Info {
                            title: lang.tr("Shortcut", "Atajo").to_string(),
                            subtitle: None,
                            value: "Ctrl + Alt + Space".to_string(),
                            compact: false,
                        },
                        RowSpec::Info {
                            title: lang.tr("Privacy", "Privacidad").to_string(),
                            subtitle: Some(
                                lang.tr(
                                    "Free tier: Google may use it to improve",
                                    "Nivel gratuito: Google puede usarlo para mejorar",
                                )
                                .to_string(),
                            ),
                            value: lang
                                .tr("Sent straight to Google", "Enviado directo a Google")
                                .to_string(),
                            compact: false,
                        },
                    ],
                },
                GroupSpec {
                    header: lang.tr("Services", "Servicios"),
                    rows: service_rows,
                },
            ]
        }
        SettingsSection::Todo => vec![
            GroupSpec {
                header: lang.tr("Task reminders", "Recordatorios de tareas"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Start reminders", "Aviso de inicio").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Notify when a scheduled task begins",
                                "Notifica cuando comienza una tarea programada",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::TodoStart,
                        checked: s.todo_start,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Due reminders", "Aviso de vencimiento").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Notify when a scheduled task is due",
                                "Notifica cuando vence una tarea programada",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::TodoEnd,
                        checked: s.todo_end,
                        compact: false,
                    },
                    RowSpec::Stepper {
                        title: lang.tr("Snooze duration", "Duración de posposición").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Delay applied when snoozing a reminder",
                                "Espera aplicada al posponer un recordatorio",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{} min", s.snooze_minutes),
                        setting: StepSetting::SnoozeMinutes,
                        step: 5,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("List behavior", "Comportamiento de lista"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Ordered checklist", "Lista ordenada").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Keep pending tasks pinned above completed ones",
                                "Mantiene las tareas pendientes arriba",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::TodoOrdered,
                        checked: s.todo_ordered,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Week starts on Monday", "La semana empieza en lunes").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Calendar alignment for task scheduling",
                                "Alineación del calendario para tareas",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::WeekMonday,
                        checked: s.week_monday,
                        compact: false,
                    },
                ],
            },
        ],
        SettingsSection::Pomodoro => vec![
            GroupSpec {
                header: lang.tr("Session lengths", "Duración de sesiones"),
                rows: vec![
                    RowSpec::Stepper {
                        title: lang.tr("Focus duration", "Duración de enfoque").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Length of each deep-work session",
                                "Duración de cada bloque de concentración",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{} min", s.focus_minutes),
                        setting: StepSetting::FocusMinutes,
                        step: 5,
                        compact: false,
                    },
                    RowSpec::Stepper {
                        title: lang.tr("Short break", "Descanso corto").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Rest between focus sessions",
                                "Pausa entre sesiones de enfoque",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{} min", s.short_break_minutes),
                        setting: StepSetting::ShortBreakMinutes,
                        step: 1,
                        compact: false,
                    },
                    RowSpec::Stepper {
                        title: lang.tr("Long break", "Descanso largo").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Extended break after 4 sessions",
                                "Pausa extendida tras 4 sesiones",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{} min", s.long_break_minutes),
                        setting: StepSetting::LongBreakMinutes,
                        step: 5,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("Alerts", "Alertas"),
                rows: vec![RowSpec::Toggle {
                    title: lang.tr("Completion chime", "Sonido al finalizar").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Play sound when a focus block finishes",
                            "Suena cuando termina un bloque de enfoque",
                        )
                        .to_string(),
                    ),
                    setting: BoolSetting::Sound,
                    checked: s.sound,
                    compact: false,
                }],
            },
        ],
        SettingsSection::Water => vec![GroupSpec {
            header: lang.tr("Daily hydration", "Hidratación diaria"),
            rows: vec![
                RowSpec::Stepper {
                    title: lang.tr("Daily goal", "Meta diaria").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Target intake tracked on the Water page",
                            "Objetivo diario en la página Agua",
                        )
                        .to_string(),
                    ),
                    value_label: format!("{:.2} L", water.liters_goal()),
                    setting: StepSetting::WaterGoalMl,
                    step: 250,
                    compact: false,
                },
                RowSpec::Toggle {
                    title: lang.tr("Hydration reminders", "Recordatorios de agua").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Periodic drink prompts on the Water card",
                            "Avisos periódicos en la tarjeta Agua",
                        )
                        .to_string(),
                    ),
                    setting: BoolSetting::WaterReminder,
                    checked: water.reminder_enabled,
                    compact: false,
                },
                RowSpec::Info {
                    title: lang.tr("Consumed today", "Consumido hoy").to_string(),
                    subtitle: Some(
                        lang.tr("Persisted locally in water.txt", "Guardado en water.txt")
                            .to_string(),
                    ),
                    value: format!("{} ml ({}%)", water.consumed_ml, water.percent_int()),
                    compact: false,
                },
            ],
        }],
        SettingsSection::Shelf => vec![
            GroupSpec {
                header: lang.tr("File drop tray", "Bandeja de archivos"),
                rows: vec![RowSpec::Toggle {
                    title: lang.tr("Clear shelf on startup", "Vaciar bandeja al iniciar").to_string(),
                    subtitle: Some(
                        lang.tr(
                            "Start each session with an empty drop tray",
                            "Comienza cada sesión con la bandeja vacía",
                        )
                        .to_string(),
                    ),
                    setting: BoolSetting::ShelfClear,
                    checked: s.shelf_clear,
                    compact: false,
                }],
            },
            GroupSpec {
                header: lang.tr("Clipboard history", "Historial del portapapeles"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Track clipboard text", "Guardar texto copiado").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Capture copied snippets locally in memory",
                                "Captura fragmentos copiados localmente en memoria",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::ClipboardEnabled,
                        checked: s.clipboard_enabled,
                        compact: false,
                    },
                    RowSpec::Stepper {
                        title: lang.tr("History limit", "Límite del historial").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Maximum snippets retained",
                                "Máximo de fragmentos guardados",
                            )
                            .to_string(),
                        ),
                        value_label: format!("{} {}", s.clipboard_max, lang.tr("items", "elementos")),
                        setting: StepSetting::ClipboardMax,
                        step: 5,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Keep across restarts", "Conservar entre reinicios").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Persist clipboard list in local app data",
                                "Guarda el historial en los datos locales",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::ClipboardKeep,
                        checked: s.clipboard_keep,
                        compact: false,
                    },
                ],
            },
        ],
        SettingsSection::HudAndPopups => vec![
            GroupSpec {
                header: lang.tr("Indicators", "Indicadores"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Volume", "Volumen").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show audio volume indicator inside the notch",
                                "Muestra el indicador de volumen en el notch",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::HudVolume,
                        checked: s.hud_volume,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Brightness", "Brillo").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show display brightness changes",
                                "Muestra los cambios de brillo de pantalla",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::HudBrightness,
                        checked: s.hud_brightness,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Caps Lock", "Bloq Mayús").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Flash Caps Lock state briefly",
                                "Muestra brevemente el estado de Bloq Mayús",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::HudCaps,
                        checked: s.hud_caps,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Input language", "Idioma de entrada").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show keyboard layout switches",
                                "Muestra cambios de distribución de teclado",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::HudLanguage,
                        checked: s.hud_language,
                        compact: false,
                    },
                ],
            },
            GroupSpec {
                header: lang.tr("Popups", "Avisos"),
                rows: vec![
                    RowSpec::Toggle {
                        title: lang.tr("Battery", "Batería").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show charging status when AC power changes",
                                "Muestra el estado de carga al conectar o desconectar",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::PopupBattery,
                        checked: s.popup_battery,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: "Wi-Fi".to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show popup on Wi-Fi network changes",
                                "Muestra aviso al cambiar de red Wi-Fi",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::PopupWifi,
                        checked: s.popup_wifi,
                        compact: false,
                    },
                    RowSpec::Toggle {
                        title: lang.tr("Bluetooth headset", "Auriculares Bluetooth").to_string(),
                        subtitle: Some(
                            lang.tr(
                                "Show battery popup when headphones connect",
                                "Muestra la batería al conectar auriculares",
                            )
                            .to_string(),
                        ),
                        setting: BoolSetting::PopupBluetooth,
                        checked: s.popup_bluetooth,
                        compact: false,
                    },
                ],
            },
        ],
        SettingsSection::About => vec![
            GroupSpec {
                header: "",
                rows: vec![RowSpec::AboutHero {
                    version: format!("{} {}", lang.tr("Version", "Versión"), env!("CARGO_PKG_VERSION")),
                    subtitle: lang
                        .tr("A living notch for Windows", "Un notch vivo para Windows")
                        .to_string(),
                }],
            },
            GroupSpec {
                header: lang.tr("Info", "Información"),
                rows: vec![
                    RowSpec::Info {
                        title: lang.tr("Theme", "Tema").to_string(),
                        subtitle: None,
                        value: "Xiang Stag".to_string(),
                        compact: false,
                    },
                    RowSpec::Info {
                        title: lang.tr("Lyrics", "Letras").to_string(),
                        subtitle: None,
                        value: if s.lyrics {
                            "LRCLIB".to_string()
                        } else {
                            lang.tr("LRCLIB (Offline)", "LRCLIB (Sin conexión)").to_string()
                        },
                        compact: false,
                    },
                    RowSpec::Info {
                        title: lang.tr("Network", "Red").to_string(),
                        subtitle: None,
                        value: lang
                            .tr("Offline + Gemini API", "Sin conexión + API Gemini")
                            .to_string(),
                        compact: false,
                    },
                    RowSpec::Info {
                        title: lang.tr("Secret protection", "Protección de claves").to_string(),
                        subtitle: None,
                        value: lang
                            .tr("DPAPI (Per-User)", "DPAPI (Por usuario)")
                            .to_string(),
                        compact: false,
                    },
                    RowSpec::Info {
                        title: lang.tr("Made by", "Creado por").to_string(),
                        subtitle: None,
                        value: "Luiccian".to_string(),
                        compact: false,
                    },
                ],
            },
        ],
    }
}

fn status_to_tone(status: &ServiceStatus) -> BadgeTone {
    match status {
        ServiceStatus::Offline => BadgeTone::Neutral,
        ServiceStatus::Configured => BadgeTone::Info,
        ServiceStatus::Ready => BadgeTone::Success,
        ServiceStatus::InvalidConfig(_) => BadgeTone::Error,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_monitors() -> Vec<MonitorInfo> {
        vec![
            MonitorInfo {
                index: 0,
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
                is_primary: true,
            },
            MonitorInfo {
                index: 1,
                left: 1920,
                top: 0,
                right: 3840,
                bottom: 1080,
                is_primary: false,
            },
        ]
    }

    #[test]
    fn settings_layout_hit_tests_sidebar_close_toggles_and_size_segments() {
        let mut settings = Settings::default();
        let mut water = WaterTracker::default();
        let services = ServiceRegistry::from_data_dir(None);
        let mut ui = SettingsWindowState::default();
        let monitors = sample_monitors();

        let layout = compute_settings_layout(&ui, &settings, &water, &services, &monitors);

        let (cx, cy) = layout.close_rect.center();
        assert_eq!(hit_test_settings(&layout, cx, cy), Some(SettingsAction::CloseWindow));

        for (section, rect) in &layout.sidebar_items {
            let (sx, sy) = rect.center();
            assert_eq!(
                hit_test_settings(&layout, sx, sy),
                Some(SettingsAction::SelectSection(*section))
            );
        }

        let startup_region = layout
            .hit_regions
            .iter()
            .find(|r| r.action == SettingsAction::Toggle(BoolSetting::StartWithWindows))
            .expect("startup toggle should exist");
        let (tx, ty) = startup_region.rect.center();
        let hit = hit_test_settings(&layout, tx, ty).unwrap();
        let m = apply_settings_action(&mut ui, &mut settings, &mut water, hit);
        assert!(m.settings_changed);
        assert!(settings.start_with_windows);

        let size_region = layout
            .hit_regions
            .iter()
            .find(|r| r.action == SettingsAction::SetNotchSize(2))
            .expect("115% size segment should exist");
        let (sx, sy) = size_region.rect.center();
        let hit = hit_test_settings(&layout, sx, sy).unwrap();
        let m = apply_settings_action(&mut ui, &mut settings, &mut water, hit);
        assert!(m.settings_changed);
        assert_eq!(settings.notch_size_index, 2);
    }

    #[test]
    fn all_settings_sections_fit_within_window_bounds() {
        let water = WaterTracker::default();
        let services = ServiceRegistry::from_data_dir(None);
        let monitors = sample_monitors();

        for language in [0u32, 1u32] {
            let mut settings = Settings::default();
            settings.language = language;
            for section in SettingsSection::ALL {
                let ui = SettingsWindowState {
                    section,
                    ..Default::default()
                };
                let layout = compute_settings_layout(&ui, &settings, &water, &services, &monitors);
                assert!(!layout.groups.is_empty(), "{section:?} should render at least one group");
                for group in &layout.groups {
                    assert!(
                        group.card_rect.bottom <= (SETTINGS_HEIGHT as f32) - 4.0,
                        "{section:?} (lang={language}) group '{}' overflowed bottom: {} (max {})",
                        group.header,
                        group.card_rect.bottom,
                        SETTINGS_HEIGHT - 4
                    );
                }
                for region in &layout.hit_regions {
                    assert!(
                        region.rect.right <= SETTINGS_WIDTH as f32
                            && region.rect.bottom <= SETTINGS_HEIGHT as f32,
                        "{section:?} (lang={language}) hit region {:?} out of window bounds",
                        region.action
                    );
                }
            }
        }
    }

    #[test]
    fn display_widgets_and_hud_actions_mutate_state() {
        let mut settings = Settings::default();
        let mut water = WaterTracker::default();
        let services = ServiceRegistry::from_data_dir(None);
        let monitors = sample_monitors();
        let mut ui = SettingsWindowState {
            section: SettingsSection::Display,
            ..Default::default()
        };

        let display_layout = compute_settings_layout(&ui, &settings, &water, &services, &monitors);
        let mon2 = display_layout
            .hit_regions
            .iter()
            .find(|r| r.action == SettingsAction::SetDisplayIndex(1))
            .expect("monitor 2 card should be clickable");
        let (mx, my) = mon2.rect.center();
        let hit = hit_test_settings(&display_layout, mx, my).unwrap();
        let m = apply_settings_action(&mut ui, &mut settings, &mut water, hit);
        assert!(m.settings_changed);
        assert_eq!(settings.display_index, 1);

        let m = apply_settings_action(&mut ui, &mut settings, &mut water, SettingsAction::SetRingMode(1));
        assert!(m.settings_changed);
        assert_eq!(settings.ring_mode, 1);

        let _ = apply_settings_action(&mut ui, &mut settings, &mut water, SettingsAction::SelectWidgetSlot(true));
        assert!(ui.widget_slot_right);
        let m = apply_settings_action(&mut ui, &mut settings, &mut water, SettingsAction::PickWidget(3));
        assert!(m.settings_changed);
        assert_eq!(settings.widget_right, 3);

        let m = apply_settings_action(
            &mut ui,
            &mut settings,
            &mut water,
            SettingsAction::Toggle(BoolSetting::PopupBluetooth),
        );
        assert!(m.settings_changed);
        assert!(!settings.popup_bluetooth);
        assert!(settings.popup_wifi);
    }

    #[test]
    fn water_and_pomodoro_steppers_mutate_state() {
        let mut settings = Settings::default();
        let mut water = WaterTracker::default();
        let mut ui = SettingsWindowState::default();

        let m = apply_settings_action(
            &mut ui,
            &mut settings,
            &mut water,
            SettingsAction::StepValue(StepSetting::WaterGoalMl, 250),
        );
        assert!(m.water_changed);
        assert_eq!(water.goal_ml, 1750);

        let m = apply_settings_action(
            &mut ui,
            &mut settings,
            &mut water,
            SettingsAction::StepValue(StepSetting::FocusMinutes, 5),
        );
        assert!(m.settings_changed);
        assert_eq!(settings.focus_minutes, 30);
    }

    #[test]
    fn pages_section_reflects_live_count_and_status_ring() {
        let mut settings = Settings::default();
        let mut water = WaterTracker::default();
        let services = ServiceRegistry::from_data_dir(None);
        let monitors = sample_monitors();
        let mut ui = SettingsWindowState {
            section: SettingsSection::Pages,
            ..Default::default()
        };

        let pages_layout = compute_settings_layout(&ui, &settings, &water, &services, &monitors);
        let info_row = &pages_layout.groups[1].rows[0];
        if let ControlVisual::InfoValue { text, .. } = &info_row.control {
            assert_eq!(text, "6 pages");
        } else {
            panic!("expected InfoValue in Pages section");
        }
        assert!(!info_row.subtitle.as_deref().unwrap_or("").contains("Prayer"));

        let m = apply_settings_action(
            &mut ui,
            &mut settings,
            &mut water,
            SettingsAction::Toggle(BoolSetting::StatusRing),
        );
        assert!(m.settings_changed);
        assert_eq!(settings.ring_mode, 3);
        let m = apply_settings_action(
            &mut ui,
            &mut settings,
            &mut water,
            SettingsAction::Toggle(BoolSetting::StatusRing),
        );
        assert!(m.settings_changed);
        assert_eq!(settings.ring_mode, 0);
    }
}
