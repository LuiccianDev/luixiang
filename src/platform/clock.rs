use crate::config::AppLang;
use windows::Win32::System::SystemInformation::GetLocalTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalClock {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
}

impl LocalClock {
    pub fn now() -> Self {
        let st = unsafe { GetLocalTime() };
        Self {
            year: st.wYear,
            month: st.wMonth,
            day_of_week: st.wDayOfWeek,
            day: st.wDay,
            hour: st.wHour,
            minute: st.wMinute,
        }
    }

    pub const fn from_parts(
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
    ) -> Self {
        Self {
            year,
            month,
            day_of_week,
            day,
            hour,
            minute,
        }
    }

    pub fn format_time(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }

    pub fn format_date(self) -> String {
        self.format_date_for_lang(AppLang::En)
    }

    pub fn format_date_for_lang(self, lang: AppLang) -> String {
        const DAYS_EN: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
        const MONTHS_EN: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        const DAYS_ES: [&str; 7] = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"];
        const MONTHS_ES: [&str; 12] = [
            "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic",
        ];
        let (days, months) = match lang {
            AppLang::En => (&DAYS_EN, &MONTHS_EN),
            AppLang::Es => (&DAYS_ES, &MONTHS_ES),
        };
        let day_name = days[(self.day_of_week as usize) % 7];
        let month_idx = self.month.saturating_sub(1).min(11) as usize;
        format!("{day_name} {} {} {}", self.day, months[month_idx], self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_english_compact_date_and_time() {
        let clock = LocalClock::from_parts(2026, 11, 5, 27, 21, 28);
        assert_eq!(clock.format_time(), "21:28");
        assert_eq!(clock.format_date(), "Fri 27 Nov 2026");
        assert_eq!(clock.format_date_for_lang(AppLang::Es), "vie 27 Nov 2026");
    }
}
