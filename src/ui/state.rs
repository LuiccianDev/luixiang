use crate::config::AppLang;
use crate::ui::layout::UiAction;

pub const COLLAPSED_WIDTH: f32 = 200.0;
pub const COLLAPSED_HEIGHT: f32 = 36.0;
pub const COLLAPSED_LYRICS_WIDTH: f32 = 310.0;
pub const MINIMAL_COLLAPSED_WIDTH: f32 = 144.0;
pub const MINIMAL_COLLAPSED_HEIGHT: f32 = 30.0;
pub const POPUP_WIDTH: f32 = 340.0;
pub const POPUP_HEIGHT: f32 = 66.0;
pub const EXPANDED_WIDTH: f32 = 492.0;
pub const EXPANDED_HEIGHT: f32 = 186.0;
pub const EXPANDED_DOCK_HEIGHT: f32 = 208.0;
pub const LYRICS_EXPANDED_WIDTH: f32 = 620.0;
pub const LYRICS_EXPANDED_HEIGHT: f32 = 190.0;
pub const ASK_WIDTH: f32 = 520.0;
pub const ASK_HEIGHT: f32 = 212.0;

pub const IDLE_THRESHOLD_TICKS: u32 = 15;
pub const POPUP_DURATION_TICKS: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotchPage {
    Music,
    Pomodoro,
    Water,
    Shelf,
    TodoList,
    Widgets,
}

impl NotchPage {
    pub const ALL: [Self; 6] = [
        Self::Music,
        Self::Pomodoro,
        Self::Water,
        Self::Shelf,
        Self::TodoList,
        Self::Widgets,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Music => 0,
            Self::Pomodoro => 1,
            Self::Water => 2,
            Self::Shelf => 3,
            Self::TodoList => 4,
            Self::Widgets => 5,
        }
    }

    pub fn label(self) -> &'static str {
        self.label_for(AppLang::En)
    }

    pub fn label_for(self, lang: AppLang) -> &'static str {
        match self {
            Self::Music => lang.tr("Music", "Música"),
            Self::Pomodoro => "Pomodoro",
            Self::Water => lang.tr("Water", "Agua"),
            Self::Shelf => lang.tr("Shelf", "Bandeja"),
            Self::TodoList => lang.tr("Todo", "Tareas"),
            Self::Widgets => "Widgets",
        }
    }

    pub fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub fn prev(self) -> Self {
        let len = Self::ALL.len();
        Self::ALL[(self.index() + len - 1) % len]
    }
}

pub fn enabled_pages(widgets_enabled: bool) -> Vec<NotchPage> {
    let mut pages = Vec::with_capacity(NotchPage::ALL.len());
    pages.push(NotchPage::Music);
    pages.push(NotchPage::Pomodoro);
    pages.push(NotchPage::Water);
    pages.push(NotchPage::Shelf);
    pages.push(NotchPage::TodoList);
    if widgets_enabled {
        pages.push(NotchPage::Widgets);
    }
    pages
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotchPopup {
    Charging { percent: u8, connected: bool },
    Headphones { name: String, percent: u8 },
    Notification { app: String, title: String, body: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotchMode {
    Collapsed,
    IdleMascot,
    Popup(NotchPopup),
    Expanded { page: NotchPage },
    AskLuixiang,
}

impl NotchMode {
    pub fn target_size(&self) -> (f32, f32) {
        self.target_size_full(false, false, false)
    }

    pub fn target_size_with_lyrics(&self, lyrics_open: bool) -> (f32, f32) {
        self.target_size_full(lyrics_open, false, false)
    }

    pub fn target_size_ex(&self, lyrics_open: bool, minimal_collapsed: bool) -> (f32, f32) {
        self.target_size_full(lyrics_open, minimal_collapsed, false)
    }

    pub fn target_size_full(
        &self,
        lyrics_open: bool,
        minimal_collapsed: bool,
        dock_open: bool,
    ) -> (f32, f32) {
        match self {
            Self::Collapsed => {
                if lyrics_open {
                    (COLLAPSED_LYRICS_WIDTH, COLLAPSED_HEIGHT)
                } else if minimal_collapsed {
                    (MINIMAL_COLLAPSED_WIDTH, MINIMAL_COLLAPSED_HEIGHT)
                } else {
                    (COLLAPSED_WIDTH, COLLAPSED_HEIGHT)
                }
            }
            Self::IdleMascot => (COLLAPSED_WIDTH, COLLAPSED_HEIGHT),
            Self::Popup(_) => (POPUP_WIDTH, POPUP_HEIGHT),
            Self::Expanded { page } => {
                if *page == NotchPage::Music && lyrics_open {
                    (LYRICS_EXPANDED_WIDTH, LYRICS_EXPANDED_HEIGHT)
                } else if dock_open {
                    (EXPANDED_WIDTH, EXPANDED_DOCK_HEIGHT)
                } else {
                    (EXPANDED_WIDTH, EXPANDED_HEIGHT)
                }
            }
            Self::AskLuixiang => (ASK_WIDTH, ASK_HEIGHT),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct NotchAnimation {
    pub current_w: f32,
    pub current_h: f32,
    pub target_w: f32,
    pub target_h: f32,
    pub vel_w: f32,
    pub vel_h: f32,
    pub current_scale: f32,
    pub target_scale: f32,
    pub vel_scale: f32,
    pub dock_progress: f32,
    pub target_dock: f32,
    pub page_progress: f32,
    pub page_slide_dir: f32,
    pub content_alpha: f32,
    pub popup_alpha: f32,
    pub pulse_phase: f32,
    pub mascot_phase: f32,
    pub hovered: Option<UiAction>,
}

impl NotchAnimation {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            current_w: width,
            current_h: height,
            target_w: width,
            target_h: height,
            vel_w: 0.0,
            vel_h: 0.0,
            current_scale: 1.0,
            target_scale: 1.0,
            vel_scale: 0.0,
            dock_progress: 0.0,
            target_dock: 0.0,
            page_progress: 1.0,
            page_slide_dir: 0.0,
            content_alpha: 1.0,
            popup_alpha: 1.0,
            pulse_phase: 0.0,
            mascot_phase: 0.0,
            hovered: None,
        }
    }

    pub fn set_target(&mut self, width: f32, height: f32) {
        self.target_w = width;
        self.target_h = height;
    }

    pub fn set_scale_target(&mut self, scale: f32) {
        self.target_scale = scale.clamp(0.75, 1.75);
    }

    pub fn snap_scale(&mut self, scale: f32) {
        let clamped = scale.clamp(0.75, 1.75);
        self.current_scale = clamped;
        self.target_scale = clamped;
        self.vel_scale = 0.0;
    }

    pub fn set_dock_target(&mut self, open: bool) {
        self.target_dock = if open { 1.0 } else { 0.0 };
    }

    pub fn trigger_page_slide(&mut self, dir: f32) {
        self.page_progress = 0.0;
        self.page_slide_dir = dir.clamp(-1.0, 1.0);
    }

    pub fn trigger_popup_fade(&mut self) {
        self.popup_alpha = 0.0;
    }

    pub fn page_slide_offset_x(&self) -> f32 {
        let ease = 1.0 - (1.0 - self.page_progress.clamp(0.0, 1.0)).powi(3);
        (1.0 - ease) * 20.0 * self.page_slide_dir
    }

    pub fn is_animating(&self) -> bool {
        (self.target_w - self.current_w).abs() > 0.35
            || (self.target_h - self.current_h).abs() > 0.35
            || self.vel_w.abs() > 1.5
            || self.vel_h.abs() > 1.5
            || (self.target_scale - self.current_scale).abs() > 0.004
            || self.vel_scale.abs() > 0.02
            || (self.target_dock - self.dock_progress).abs() > 0.015
            || self.page_progress < 0.995
            || self.popup_alpha < 0.99
    }

    pub fn step(&mut self, dt: f32) -> bool {
        self.step_with_motion(dt, false, false, false)
    }

    pub fn step_with_speed(&mut self, dt: f32, fast: bool, live_motion: bool) -> bool {
        self.step_with_motion(dt, fast, live_motion, false)
    }

    pub fn step_with_motion(
        &mut self,
        dt: f32,
        fast: bool,
        live_motion: bool,
        mascot_active: bool,
    ) -> bool {
        let dt = dt.clamp(0.001, 0.05);
        // Critically damped spring gives smooth, overshoot-free expansion, width, and scale morphing.
        let omega = if fast { 22.0 } else { 13.5 };
        let exp_term = (-omega * dt).exp();

        let (nw, vw) = spring_step(self.current_w, self.target_w, self.vel_w, omega, dt, exp_term);
        let (nh, vh) = spring_step(self.current_h, self.target_h, self.vel_h, omega, dt, exp_term);
        let (ns, vs) = spring_step(
            self.current_scale,
            self.target_scale,
            self.vel_scale,
            omega,
            dt,
            exp_term,
        );
        self.current_w = nw.max(MINIMAL_COLLAPSED_WIDTH * 0.8);
        self.current_h = nh.max(MINIMAL_COLLAPSED_HEIGHT * 0.8);
        self.vel_w = vw;
        self.vel_h = vh;
        self.current_scale = ns.clamp(0.75, 1.75);
        self.vel_scale = vs;

        let dock_speed = if fast { 16.0 } else { 9.5 };
        let dock_alpha = (1.0 - (-dock_speed * dt).exp()).clamp(0.1, 1.0);
        self.dock_progress += (self.target_dock - self.dock_progress) * dock_alpha;
        if (self.target_dock - self.dock_progress).abs() <= 0.015 {
            self.dock_progress = self.target_dock;
        }

        if self.page_progress < 1.0 {
            let page_rate = if fast { 5.5 } else { 3.0 };
            self.page_progress = (self.page_progress + dt * page_rate).min(1.0);
        }

        if self.popup_alpha < 1.0 {
            let popup_rate = if fast { 5.5 } else { 3.2 };
            self.popup_alpha = (self.popup_alpha + dt * popup_rate).min(1.0);
        }

        let size_ratio = ((self.current_h - COLLAPSED_HEIGHT)
            / (EXPANDED_HEIGHT - COLLAPSED_HEIGHT).max(1.0))
        .clamp(0.0, 1.0);
        let t = ((size_ratio - 0.18) / 0.82).clamp(0.0, 1.0);
        self.content_alpha = 1.0 - (1.0 - t).powi(3);

        if live_motion {
            self.pulse_phase = (self.pulse_phase + dt * 5.0) % std::f32::consts::TAU;
        }
        if mascot_active {
            self.mascot_phase = (self.mascot_phase + dt) % 600.0;
        }

        if !self.is_animating() {
            self.current_w = self.target_w;
            self.current_h = self.target_h;
            self.vel_w = 0.0;
            self.vel_h = 0.0;
            self.current_scale = self.target_scale;
            self.vel_scale = 0.0;
            self.dock_progress = self.target_dock;
            self.page_progress = 1.0;
            self.popup_alpha = 1.0;
            return live_motion || mascot_active;
        }
        true
    }
}

fn spring_step(
    current: f32,
    target: f32,
    velocity: f32,
    omega: f32,
    dt: f32,
    exp_term: f32,
) -> (f32, f32) {
    let delta = current - target;
    let temp = (velocity + omega * delta) * dt;
    let new_vel = (velocity - omega * temp) * exp_term;
    let new_pos = target + (delta + temp) * exp_term;
    (new_pos, new_vel)
}

#[derive(Debug, Clone)]
pub struct NotchState {
    pub mode: NotchMode,
    pub anim: NotchAnimation,
    pub last_page: NotchPage,
    pub dock_open: bool,
    pub idle_ticks: u32,
    pub popup_ticks_left: u32,
}

impl Default for NotchState {
    fn default() -> Self {
        Self {
            mode: NotchMode::Collapsed,
            anim: NotchAnimation::new(COLLAPSED_WIDTH, COLLAPSED_HEIGHT),
            last_page: NotchPage::Music,
            dock_open: false,
            idle_ticks: 0,
            popup_ticks_left: 0,
        }
    }
}

impl NotchState {
    pub fn expand(&mut self) {
        self.expand_with_lyrics(false);
    }

    pub fn expand_with_lyrics(&mut self, lyrics_open: bool) {
        self.idle_ticks = 0;
        self.popup_ticks_left = 0;
        let page = match &self.mode {
            NotchMode::Expanded { page } => *page,
            _ => self.last_page,
        };
        self.set_mode_with_lyrics(NotchMode::Expanded { page }, lyrics_open);
    }

    pub fn collapse(&mut self) {
        self.idle_ticks = 0;
        self.popup_ticks_left = 0;
        self.set_dock_open(false);
        self.anim.hovered = None;
        self.set_mode_with_lyrics(NotchMode::Collapsed, false);
    }

    pub fn open_ask_luixiang(&mut self) {
        self.idle_ticks = 0;
        self.popup_ticks_left = 0;
        self.set_dock_open(false);
        self.anim.hovered = None;
        self.set_mode_with_lyrics(NotchMode::AskLuixiang, false);
    }

    pub fn set_dock_open(&mut self, open: bool) {
        self.dock_open = open;
        self.anim.set_dock_target(open);
    }

    pub fn sync_lyrics_width(&mut self, lyrics_open: bool) {
        if let NotchMode::Expanded { page } = self.mode {
            let (w, h) =
                NotchMode::Expanded { page }.target_size_full(lyrics_open, false, self.dock_open);
            self.anim.set_target(w, h);
        }
    }

    pub fn sync_layout_targets(
        &mut self,
        lyrics_open: bool,
        minimal_collapsed: bool,
        target_scale: f32,
    ) {
        let (w, h) = self
            .mode
            .target_size_full(lyrics_open, minimal_collapsed, self.dock_open);
        self.anim.set_target(w, h);
        self.anim.set_scale_target(target_scale);
    }

    pub fn next_page(&mut self) {
        self.next_page_with_lyrics(false);
    }

    pub fn next_page_with_lyrics(&mut self, lyrics_open: bool) {
        self.next_page_filtered(&NotchPage::ALL, lyrics_open);
    }

    pub fn next_page_filtered(&mut self, pages: &[NotchPage], lyrics_open: bool) {
        let fallback = pages.first().copied().unwrap_or(NotchPage::Music);
        let current = match self.mode {
            NotchMode::Expanded { page } => page,
            _ => self.last_page,
        };
        let next = if pages.is_empty() {
            fallback
        } else {
            let idx = pages.iter().position(|&p| p == current).unwrap_or(0);
            pages[(idx + 1) % pages.len()]
        };
        self.anim.trigger_page_slide(1.0);
        self.select_page_internal(next, lyrics_open, false);
    }

    pub fn prev_page(&mut self) {
        self.prev_page_with_lyrics(false);
    }

    pub fn prev_page_with_lyrics(&mut self, lyrics_open: bool) {
        self.prev_page_filtered(&NotchPage::ALL, lyrics_open);
    }

    pub fn prev_page_filtered(&mut self, pages: &[NotchPage], lyrics_open: bool) {
        let fallback = pages.first().copied().unwrap_or(NotchPage::Music);
        let current = match self.mode {
            NotchMode::Expanded { page } => page,
            _ => self.last_page,
        };
        let prev = if pages.is_empty() {
            fallback
        } else {
            let len = pages.len();
            let idx = pages.iter().position(|&p| p == current).unwrap_or(0);
            pages[(idx + len - 1) % len]
        };
        self.anim.trigger_page_slide(-1.0);
        self.select_page_internal(prev, lyrics_open, false);
    }

    pub fn ensure_valid_page(&mut self, pages: &[NotchPage], lyrics_open: bool) {
        let fallback = pages.first().copied().unwrap_or(NotchPage::Music);
        if !pages.contains(&self.last_page) {
            self.last_page = fallback;
        }
        if let NotchMode::Expanded { page } = self.mode {
            if !pages.contains(&page) {
                self.select_page_with_lyrics(fallback, lyrics_open);
            }
        }
    }

    pub fn select_page(&mut self, page: NotchPage) {
        self.select_page_with_lyrics(page, false);
    }

    pub fn select_page_with_lyrics(&mut self, page: NotchPage, lyrics_open: bool) {
        self.select_page_internal(page, lyrics_open, true);
    }

    fn select_page_internal(&mut self, page: NotchPage, lyrics_open: bool, auto_slide: bool) {
        let prev_idx = self.last_page.index();
        let next_idx = page.index();
        if auto_slide && prev_idx != next_idx && self.is_expanded() {
            let dir = if next_idx > prev_idx { 1.0 } else { -1.0 };
            self.anim.trigger_page_slide(dir);
        }
        self.last_page = page;
        self.idle_ticks = 0;
        self.popup_ticks_left = 0;
        self.set_mode_with_lyrics(NotchMode::Expanded { page }, lyrics_open);
    }

    pub fn show_charging_popup(&mut self, percent: u8, connected: bool) {
        self.show_popup(NotchPopup::Charging { percent, connected });
    }

    #[allow(dead_code)]
    pub fn show_headphones_popup(&mut self, name: impl Into<String>, percent: u8) {
        self.show_popup(NotchPopup::Headphones {
            name: name.into(),
            percent,
        });
    }

    #[allow(dead_code)]
    pub fn show_notification_popup(
        &mut self,
        app: impl Into<String>,
        title: impl Into<String>,
        body: impl Into<String>,
    ) {
        self.show_popup(NotchPopup::Notification {
            app: app.into(),
            title: title.into(),
            body: body.into(),
        });
    }

    fn show_popup(&mut self, popup: NotchPopup) {
        self.idle_ticks = 0;
        self.popup_ticks_left = POPUP_DURATION_TICKS;
        self.set_dock_open(false);
        self.anim.hovered = None;
        self.anim.trigger_popup_fade();
        self.set_mode_with_lyrics(NotchMode::Popup(popup), false);
    }

    pub fn tick_idle(&mut self) -> bool {
        self.tick_idle_with_mascot(true)
    }

    pub fn tick_idle_with_mascot(&mut self, mascot_enabled: bool) -> bool {
        match self.mode {
            NotchMode::Popup(_) => {
                if self.popup_ticks_left > 1 {
                    self.popup_ticks_left -= 1;
                    false
                } else {
                    self.popup_ticks_left = 0;
                    self.set_mode_with_lyrics(NotchMode::Collapsed, false);
                    true
                }
            }
            NotchMode::Collapsed => {
                if !mascot_enabled {
                    self.idle_ticks = 0;
                    return false;
                }
                self.idle_ticks += 1;
                if self.idle_ticks >= IDLE_THRESHOLD_TICKS {
                    self.set_mode_with_lyrics(NotchMode::IdleMascot, false);
                    true
                } else {
                    false
                }
            }
            NotchMode::IdleMascot => {
                if !mascot_enabled {
                    self.idle_ticks = 0;
                    self.set_mode_with_lyrics(NotchMode::Collapsed, false);
                    true
                } else {
                    false
                }
            }
            NotchMode::Expanded { .. } | NotchMode::AskLuixiang => false,
        }
    }

    pub fn is_expanded(&self) -> bool {
        matches!(self.mode, NotchMode::Expanded { .. })
    }

    pub fn is_ask_luixiang(&self) -> bool {
        matches!(self.mode, NotchMode::AskLuixiang)
    }

    pub fn is_open(&self) -> bool {
        matches!(self.mode, NotchMode::Expanded { .. } | NotchMode::AskLuixiang)
    }

    fn set_mode_with_lyrics(&mut self, mode: NotchMode, lyrics_open: bool) {
        let (w, h) = mode.target_size_full(lyrics_open, false, self.dock_open);
        self.mode = mode;
        self.anim.set_target(w, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notch_pages_wrap_in_both_directions() {
        assert_eq!(NotchPage::Music.prev(), NotchPage::Widgets);
        assert_eq!(NotchPage::Widgets.next(), NotchPage::Music);
        assert_eq!(NotchPage::Shelf.index(), 3);
        assert_eq!(NotchPage::ALL.len(), 6);
    }

    #[test]
    fn notch_state_transitions_lyrics_width_and_spring_settle() {
        let mut state = NotchState::default();
        assert_eq!(state.mode, NotchMode::Collapsed);

        state.expand_with_lyrics(true);
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Music });
        assert_eq!(state.anim.target_w, LYRICS_EXPANDED_WIDTH);
        assert_eq!(state.anim.target_h, LYRICS_EXPANDED_HEIGHT);

        state.sync_lyrics_width(false);
        assert_eq!(state.anim.target_w, EXPANDED_WIDTH);

        state.next_page();
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Pomodoro });
        assert!(state.anim.page_progress < 1.0);
        state.prev_page();
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Music });
        state.select_page(NotchPage::TodoList);
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::TodoList });

        let mut steps = 0;
        while state.anim.step(0.016) && steps < 200 {
            steps += 1;
        }
        assert!(!state.anim.is_animating());
        assert_eq!(state.anim.current_w, EXPANDED_WIDTH);
        assert_eq!(state.anim.current_h, EXPANDED_HEIGHT);
        assert_eq!(state.anim.page_progress, 1.0);

        state.show_charging_popup(70, true);
        assert_eq!(
            state.mode,
            NotchMode::Popup(NotchPopup::Charging {
                percent: 70,
                connected: true
            })
        );
        for _ in 0..POPUP_DURATION_TICKS {
            state.tick_idle();
        }
        assert_eq!(state.mode, NotchMode::Collapsed);

        state.show_headphones_popup("AirBuds Pro", 70);
        assert!(matches!(state.mode, NotchMode::Popup(NotchPopup::Headphones { .. })));

        state.show_notification_popup("Messages", "Luixiang", "Hello, Luixiang!");
        assert!(matches!(state.mode, NotchMode::Popup(NotchPopup::Notification { .. })));

        for _ in 0..POPUP_DURATION_TICKS {
            state.tick_idle();
        }
        for _ in 0..IDLE_THRESHOLD_TICKS {
            state.tick_idle();
        }
        assert_eq!(state.mode, NotchMode::IdleMascot);
    }

    #[test]
    fn minimal_notch_scale_morph_and_enabled_pages_work() {
        let mut state = NotchState::default();
        state.sync_layout_targets(false, true, 1.30);
        assert_eq!(state.anim.target_w, MINIMAL_COLLAPSED_WIDTH);
        assert_eq!(state.anim.target_h, MINIMAL_COLLAPSED_HEIGHT);
        assert!((state.anim.target_scale - 1.30).abs() < 0.001);
        assert!(state.anim.is_animating());

        let mut steps = 0;
        while state.anim.step(0.016) && steps < 200 {
            steps += 1;
        }
        assert!(!state.anim.is_animating());
        assert_eq!(state.anim.current_w, MINIMAL_COLLAPSED_WIDTH);
        assert_eq!(state.anim.current_h, MINIMAL_COLLAPSED_HEIGHT);
        assert!((state.anim.current_scale - 1.30).abs() < 0.001);

        let all = enabled_pages(true);
        assert_eq!(all.len(), 6);
        let minimal_pages = enabled_pages(false);
        assert_eq!(minimal_pages.len(), 5);
        assert!(!minimal_pages.contains(&NotchPage::Widgets));

        state.select_page(NotchPage::Widgets);
        state.ensure_valid_page(&minimal_pages, false);
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Music });

        state.select_page(NotchPage::Water);
        state.next_page_filtered(&minimal_pages, false);
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Shelf });
        state.prev_page_filtered(&minimal_pages, false);
        assert_eq!(state.mode, NotchMode::Expanded { page: NotchPage::Water });

        assert_eq!(
            NotchMode::Collapsed.target_size_ex(true, true),
            (COLLAPSED_LYRICS_WIDTH, COLLAPSED_HEIGHT)
        );
        assert_eq!(
            NotchMode::Expanded { page: NotchPage::Water }.target_size_full(false, false, false),
            (EXPANDED_WIDTH, EXPANDED_HEIGHT)
        );
        assert_eq!(
            NotchMode::Expanded { page: NotchPage::Water }.target_size_full(false, false, true),
            (EXPANDED_WIDTH, EXPANDED_DOCK_HEIGHT)
        );
    }
}
