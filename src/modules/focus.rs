use crate::config::AppLang;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPhase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl FocusPhase {
    pub fn label(self) -> &'static str {
        self.label_for(AppLang::En)
    }

    pub fn label_for(self, lang: AppLang) -> &'static str {
        match self {
            Self::Focus => lang.tr("Focus", "Enfoque"),
            Self::ShortBreak => lang.tr("Short Break", "Descanso corto"),
            Self::LongBreak => lang.tr("Long Break", "Descanso largo"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct FocusTimer {
    pub phase: FocusPhase,
    pub running: bool,
    pub remaining_seconds: u32,
    pub focus_seconds: u32,
    pub short_break_seconds: u32,
    pub long_break_seconds: u32,
    pub completed_sessions: u32,
    pub current_session: u8,
    pub sessions_per_round: u8,
}

impl FocusTimer {
    pub fn from_settings(focus_min: u32, short_min: u32, long_min: u32) -> Self {
        let focus_seconds = focus_min.max(1) * 60;
        Self {
            phase: FocusPhase::Focus,
            running: false,
            remaining_seconds: focus_seconds,
            focus_seconds,
            short_break_seconds: short_min.max(1) * 60,
            long_break_seconds: long_min.max(1) * 60,
            completed_sessions: 0,
            current_session: 1,
            sessions_per_round: 4,
        }
    }

    pub fn start(&mut self) {
        if self.remaining_seconds == 0 {
            self.advance_phase();
        }
        self.running = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    pub fn toggle(&mut self) {
        if self.running {
            self.pause();
        } else {
            self.start();
        }
    }

    pub fn reset(&mut self) {
        self.running = false;
        self.phase = FocusPhase::Focus;
        self.current_session = 1;
        self.remaining_seconds = self.focus_seconds;
    }

    pub fn advance_phase(&mut self) {
        let total = self.sessions_per_round.max(1);
        match self.phase {
            FocusPhase::Focus => {
                if self.current_session >= total {
                    self.phase = FocusPhase::LongBreak;
                } else {
                    self.phase = FocusPhase::ShortBreak;
                }
            }
            FocusPhase::ShortBreak => {
                self.current_session = (self.current_session + 1).min(total);
                self.phase = FocusPhase::Focus;
            }
            FocusPhase::LongBreak => {
                self.current_session = 1;
                self.phase = FocusPhase::Focus;
            }
        }
        self.remaining_seconds = self.phase_duration(self.phase);
        self.running = false;
    }

    pub fn tick_second(&mut self) -> bool {
        if !self.running {
            return false;
        }
        if self.remaining_seconds > 1 {
            self.remaining_seconds -= 1;
            return false;
        }
        self.remaining_seconds = 0;
        self.running = false;
        if self.phase == FocusPhase::Focus {
            self.completed_sessions += 1;
        }
        true
    }

    pub fn set_phase(&mut self, phase: FocusPhase) {
        self.phase = phase;
        self.running = false;
        self.remaining_seconds = self.phase_duration(phase);
    }

    pub fn formatted_remaining(&self) -> String {
        let mins = self.remaining_seconds / 60;
        let secs = self.remaining_seconds % 60;
        format!("{mins:02}:{secs:02}")
    }

    pub fn phase_minutes(&self) -> u32 {
        self.phase_duration(self.phase) / 60
    }

    pub fn total_round_minutes(&self) -> u32 {
        let sessions = self.sessions_per_round.max(1) as u32;
        let focus_min = self.focus_seconds / 60;
        let short_min = self.short_break_seconds / 60;
        let long_min = self.long_break_seconds / 60;
        focus_min * sessions + short_min * sessions.saturating_sub(1) + long_min
    }

    pub fn formatted_round_summary(&self) -> String {
        let total = self.total_round_minutes();
        let hours = total / 60;
        let mins = total % 60;
        if hours > 0 && mins > 0 {
            format!("{hours} h {mins} min · {} sessions", self.sessions_per_round)
        } else if hours > 0 {
            format!("{hours} h · {} sessions", self.sessions_per_round)
        } else {
            format!("{mins} min · {} sessions", self.sessions_per_round)
        }
    }

    pub fn status_label(&self) -> &'static str {
        self.status_label_for(AppLang::En)
    }

    pub fn status_label_for(&self, lang: AppLang) -> &'static str {
        if self.remaining_seconds == 0 {
            lang.tr("Done", "Listo")
        } else if self.running {
            lang.tr("Running", "Activo")
        } else if self.remaining_seconds < self.phase_duration(self.phase) {
            lang.tr("Paused", "Pausado")
        } else {
            lang.tr("Ready", "Preparado")
        }
    }

    pub fn progress_ratio(&self) -> f32 {
        let total = self.phase_duration(self.phase).max(1) as f32;
        let elapsed = total - (self.remaining_seconds as f32).min(total);
        (elapsed / total).clamp(0.0, 1.0)
    }

    fn phase_duration(&self, phase: FocusPhase) -> u32 {
        match phase {
            FocusPhase::Focus => self.focus_seconds,
            FocusPhase::ShortBreak => self.short_break_seconds,
            FocusPhase::LongBreak => self.long_break_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_counts_down_and_completes() {
        let mut timer = FocusTimer::from_settings(1, 5, 15);
        assert_eq!(timer.status_label(), "Ready");
        timer.remaining_seconds = 2;
        timer.start();
        assert_eq!(timer.status_label(), "Running");
        assert!(!timer.tick_second());
        assert_eq!(timer.remaining_seconds, 1);
        timer.pause();
        assert_eq!(timer.status_label(), "Paused");
        timer.start();
        assert!(timer.tick_second());
        assert_eq!(timer.remaining_seconds, 0);
        assert_eq!(timer.status_label(), "Done");
        assert!(!timer.running);
        assert_eq!(timer.completed_sessions, 1);
    }

    #[test]
    fn four_session_round_math_and_progression() {
        let mut timer = FocusTimer::from_settings(25, 5, 15);
        assert_eq!(timer.total_round_minutes(), 130);
        assert_eq!(timer.formatted_round_summary(), "2 h 10 min · 4 sessions");
        assert_eq!(timer.current_session, 1);
        assert!((timer.progress_ratio() - 0.0).abs() < f32::EPSILON);

        for expected_session in 1..=3 {
            assert_eq!(timer.phase, FocusPhase::Focus);
            assert_eq!(timer.current_session, expected_session);
            timer.advance_phase();
            assert_eq!(timer.phase, FocusPhase::ShortBreak);
            timer.advance_phase();
        }
        assert_eq!(timer.phase, FocusPhase::Focus);
        assert_eq!(timer.current_session, 4);
        timer.advance_phase();
        assert_eq!(timer.phase, FocusPhase::LongBreak);
        timer.advance_phase();
        assert_eq!(timer.phase, FocusPhase::Focus);
        assert_eq!(timer.current_session, 1);
    }
}
