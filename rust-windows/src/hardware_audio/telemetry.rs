use super::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsTelemetrySnapshot {
    pub cpu_percent: u32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CpuTimesSample {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// Pure CPU percentage computation from two consecutive `GetSystemTimes` samples.
pub fn compute_cpu_usage_percent(prev: CpuTimesSample, curr: CpuTimesSample) -> u32 {
    let idle_delta = curr.idle.saturating_sub(prev.idle);
    let kernel_delta = curr.kernel.saturating_sub(prev.kernel);
    let user_delta = curr.user.saturating_sub(prev.user);
    let total = kernel_delta.saturating_add(user_delta);
    if total == 0 {
        return 0;
    }
    let busy = total.saturating_sub(idle_delta);
    ((busy as f64 / total as f64) * 100.0)
        .round()
        .clamp(0.0, 100.0) as u32
}

/// Samples current Windows CPU times and physical memory status (`GlobalMemoryStatusEx`).
pub fn sample_windows_telemetry(
    prev_cpu: &mut Option<CpuTimesSample>,
) -> Result<WindowsTelemetrySnapshot, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        use windows::Win32::System::Threading::GetSystemTimes;

        let filetime_to_u64 = |ft: FILETIME| -> u64 {
            ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
        };

        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        // SAFETY: Valid mutable FILETIME pointers.
        unsafe {
            GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user))
                .map_err(|e| format!("GetSystemTimes failed: {e}"))?;
        }
        let curr = CpuTimesSample {
            idle: filetime_to_u64(idle),
            kernel: filetime_to_u64(kernel),
            user: filetime_to_u64(user),
        };
        let cpu_percent = match *prev_cpu {
            Some(prev) => compute_cpu_usage_percent(prev, curr),
            None => 0,
        };
        *prev_cpu = Some(curr);

        let mut mem = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: `dwLength` initialized to struct size.
        unsafe {
            GlobalMemoryStatusEx(&mut mem)
                .map_err(|e| format!("GlobalMemoryStatusEx failed: {e}"))?;
        }

        let total_gb = mem.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0);
        let avail_gb = mem.ullAvailPhys as f64 / (1024.0 * 1024.0 * 1024.0);
        let used_gb = ((total_gb - avail_gb).max(0.0) * 10.0).round() / 10.0;
        let total_rounded = (total_gb * 10.0).round() / 10.0;

        Ok(WindowsTelemetrySnapshot {
            cpu_percent,
            ram_used_gb: used_gb,
            ram_total_gb: total_rounded,
            ram_percent: mem.dwMemoryLoad,
        })
    }

    #[cfg(not(windows))]
    {
        let _ = prev_cpu;
        Ok(WindowsTelemetrySnapshot {
            cpu_percent: 0,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            ram_percent: 0,
        })
    }
}
