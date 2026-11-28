use std::fs;
use std::io;
use std::path::Path;

pub const HOURLY_SLOTS: usize = 8;
pub const HOURLY_START_HOUR: u16 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterViewMode {
    Gauge,
    HourlyChart,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaterTracker {
    pub goal_ml: u32,
    pub consumed_ml: u32,
    pub reminder_enabled: bool,
    pub view_mode: WaterViewMode,
    pub hourly_ml: [u32; HOURLY_SLOTS],
}

impl Default for WaterTracker {
    fn default() -> Self {
        Self {
            goal_ml: 1500,
            consumed_ml: 0,
            reminder_enabled: true,
            view_mode: WaterViewMode::Gauge,
            hourly_ml: [0; HOURLY_SLOTS],
        }
    }
}

impl WaterTracker {
    pub fn add_drink(&mut self, ml: u32) {
        self.add_drink_at_hour(ml, HOURLY_START_HOUR);
    }

    pub fn add_drink_at_hour(&mut self, ml: u32, hour: u16) {
        self.consumed_ml = self.consumed_ml.saturating_add(ml);
        let slot = hour.saturating_sub(HOURLY_START_HOUR) as usize;
        let idx = slot.min(HOURLY_SLOTS - 1);
        self.hourly_ml[idx] = self.hourly_ml[idx].saturating_add(ml);
    }

    pub fn reset(&mut self) {
        self.consumed_ml = 0;
        self.hourly_ml = [0; HOURLY_SLOTS];
    }

    pub fn toggle_reminder(&mut self) {
        self.reminder_enabled = !self.reminder_enabled;
    }

    pub fn toggle_view_mode(&mut self) {
        self.view_mode = match self.view_mode {
            WaterViewMode::Gauge => WaterViewMode::HourlyChart,
            WaterViewMode::HourlyChart => WaterViewMode::Gauge,
        };
    }

    pub fn next_reminder_label(&self) -> &'static str {
        if self.consumed_ml >= self.goal_ml && self.goal_ml > 0 {
            "Goal reached"
        } else if self.reminder_enabled {
            "Next 08:07"
        } else {
            "Off"
        }
    }

    pub fn liters_consumed(&self) -> f32 {
        self.consumed_ml as f32 / 1000.0
    }

    pub fn liters_goal(&self) -> f32 {
        self.goal_ml as f32 / 1000.0
    }

    pub fn cycle_goal(&mut self) {
        self.goal_ml = match self.goal_ml {
            1500 => 2000,
            2000 => 2500,
            2500 => 3000,
            _ => 1500,
        };
    }

    pub fn progress_ratio(&self) -> f32 {
        if self.goal_ml == 0 {
            return 0.0;
        }
        (self.consumed_ml as f32 / self.goal_ml as f32).clamp(0.0, 1.0)
    }

    pub fn percent_int(&self) -> u32 {
        (self.progress_ratio() * 100.0).round() as u32
    }

    pub fn parse_str(input: &str) -> Self {
        let mut tracker = Self::default();
        for line in input.lines() {
            if let Some((k, v)) = line.trim().split_once('=') {
                let key = k.trim();
                let val = v.trim();
                if key == "hourly_ml" {
                    for (idx, part) in val.split(',').take(HOURLY_SLOTS).enumerate() {
                        if let Ok(num) = part.trim().parse::<u32>() {
                            tracker.hourly_ml[idx] = num;
                        }
                    }
                    continue;
                }
                if let Ok(num) = val.parse::<u32>() {
                    match key {
                        "goal_ml" => tracker.goal_ml = num.max(250),
                        "consumed_ml" => tracker.consumed_ml = num,
                        "reminder_enabled" => tracker.reminder_enabled = num != 0,
                        "view_mode" => {
                            tracker.view_mode = if num == 1 {
                                WaterViewMode::HourlyChart
                            } else {
                                WaterViewMode::Gauge
                            };
                        }
                        _ => {}
                    }
                }
            }
        }
        tracker
    }

    pub fn to_file_string(&self) -> String {
        let hourly = self
            .hourly_ml
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let mode = match self.view_mode {
            WaterViewMode::Gauge => 0,
            WaterViewMode::HourlyChart => 1,
        };
        format!(
            "goal_ml={}\nconsumed_ml={}\nreminder_enabled={}\nview_mode={}\nhourly_ml={}\n",
            self.goal_ml,
            self.consumed_ml,
            u8::from(self.reminder_enabled),
            mode,
            hourly
        )
    }

    pub fn load_from(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(content) => Ok(Self::parse_str(&content)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_file_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_progress_goal_cycle_hourly_and_round_trip() {
        let mut tracker = WaterTracker::default();
        assert_eq!(tracker.goal_ml, 1500);
        assert!((tracker.liters_goal() - 1.5).abs() < 0.001);

        tracker.add_drink_at_hour(250, 9);
        tracker.add_drink_at_hour(500, 12);
        assert!((tracker.liters_consumed() - 0.75).abs() < 0.001);
        assert_eq!(tracker.percent_int(), 50);
        assert_eq!(tracker.hourly_ml[0], 250);
        assert_eq!(tracker.hourly_ml[3], 500);

        tracker.toggle_view_mode();
        assert_eq!(tracker.view_mode, WaterViewMode::HourlyChart);

        tracker.cycle_goal();
        assert_eq!(tracker.goal_ml, 2000);
        tracker.cycle_goal();
        assert_eq!(tracker.goal_ml, 2500);
        tracker.cycle_goal();
        assert_eq!(tracker.goal_ml, 3000);
        tracker.cycle_goal();
        assert_eq!(tracker.goal_ml, 1500);

        tracker.toggle_reminder();
        assert_eq!(tracker.next_reminder_label(), "Off");

        let parsed = WaterTracker::parse_str(&tracker.to_file_string());
        assert_eq!(parsed, tracker);

        tracker.add_drink_at_hour(750, 15);
        assert_eq!(tracker.next_reminder_label(), "Goal reached");
    }
}
