//! System battery and AC power inspection (`GetSystemPowerStatus`).

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// Snapshot of system power state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryStatus {
    pub percent: Option<u8>,
    pub ac_connected: bool,
}

impl BatteryStatus {
    /// Reads current battery percentage and AC line status from Windows.
    pub fn query() -> Self {
        let mut status = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
            return Self {
                percent: None,
                ac_connected: false,
            };
        }
        let percent = if status.BatteryLifePercent <= 100 {
            Some(status.BatteryLifePercent)
        } else {
            None
        };
        let ac_connected = status.ACLineStatus == 1;
        Self {
            percent,
            ac_connected,
        }
    }

    /// Formats a compact status label for the notch UI.
    pub fn display_label(self) -> String {
        match (self.percent, self.ac_connected) {
            (Some(pct), true) => format!("AC {pct}%"),
            (Some(pct), false) => format!("BAT {pct}%"),
            (None, true) => "AC".to_string(),
            (None, false) => "Power".to_string(),
        }
    }
}
