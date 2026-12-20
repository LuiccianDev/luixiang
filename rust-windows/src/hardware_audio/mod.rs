//! Hardware selection (Internal vs. External Mics & Cameras), Camera Voice Command matcher,
//! opt-in Windows Hello biometric verification, WASAPI audio sessions, and BPM music rhythm sync.

use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

mod brightness_wmi;
mod gsmtc;
mod process_utils;
mod registry;
mod stay_awake;
mod telemetry;
mod wallpaper_autostart;
mod wasapi;

#[cfg(test)]
mod tests;

pub use brightness_wmi::*;
pub use gsmtc::*;
pub use process_utils::*;
pub use registry::*;
pub use stay_awake::*;
pub use telemetry::*;
pub use wallpaper_autostart::*;
pub use wasapi::*;

#[cfg(windows)]
use process_utils::{resolve_process_exe_name, ComApartmentGuard};
#[cfg(test)]
use brightness_wmi::extract_monitor_hardware_stem;
