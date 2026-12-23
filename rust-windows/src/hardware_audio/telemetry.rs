use super::*;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsageDto {
    pub drive: String,
    pub percent: u32,
    pub used_gb: f64,
    pub total_gb: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfoDto {
    pub pid: u32,
    pub name: String,
    pub category: String,
    pub cpu_percent: f64,
    pub memory_mb: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsTelemetrySnapshot {
    pub cpu_percent: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_temp_c: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_percent: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_temp_c: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_power_w: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu_model: Option<String>,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_used_gb: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vram_total_gb: Option<f64>,
    #[serde(default)]
    pub net_down_kbps: f64,
    #[serde(default)]
    pub net_up_kbps: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ping_ms: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet_loss_percent: Option<u32>,
    #[serde(default)]
    pub uptime: String,
    #[serde(default)]
    pub disks: Vec<DiskUsageDto>,
    #[serde(default)]
    pub processes: Vec<ProcessInfoDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_percent: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_charging: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brightness_percent: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_profile: Option<String>,
}

impl Default for WindowsTelemetrySnapshot {
    fn default() -> Self {
        Self {
            cpu_percent: 0,
            cpu_temp_c: None,
            cpu_model: None,
            gpu_percent: None,
            gpu_temp_c: None,
            gpu_power_w: None,
            gpu_model: None,
            ram_used_gb: 0.0,
            ram_total_gb: 0.0,
            ram_percent: 0,
            vram_used_gb: None,
            vram_total_gb: None,
            net_down_kbps: 0.0,
            net_up_kbps: 0.0,
            ping_ms: None,
            packet_loss_percent: None,
            uptime: "0m".to_string(),
            disks: Vec::new(),
            processes: Vec::new(),
            battery_percent: None,
            battery_charging: None,
            brightness_percent: None,
            power_profile: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CpuTimesSample {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

#[derive(Debug, Default)]
struct CachedHostControlState {
    brightness_percent: Option<u8>,
    power_profile: Option<String>,
}

fn host_control_cache() -> &'static Mutex<CachedHostControlState> {
    static CACHE: OnceLock<Mutex<CachedHostControlState>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(CachedHostControlState::default()))
}

/// Updates the cached display brightness percentage reported in `system` telemetry snapshots.
pub fn update_cached_brightness_percent(percent: Option<u8>) {
    if let Ok(mut guard) = host_control_cache().lock() {
        guard.brightness_percent = percent.map(|p| p.min(100));
    }
}

/// Reads the last known display brightness percentage without invoking slow WMI/DDC probes.
pub fn cached_brightness_percent() -> Option<u8> {
    host_control_cache()
        .lock()
        .ok()
        .and_then(|g| g.brightness_percent)
}

/// Updates the cached normalized power profile (`"gaming" | "silent" | "performance"`).
pub fn update_cached_power_profile(profile: Option<&str>) {
    if let Ok(mut guard) = host_control_cache().lock() {
        guard.power_profile = profile.map(|s| s.to_string());
    }
}

/// Reads the last known normalized power profile.
pub fn cached_power_profile() -> Option<String> {
    host_control_cache()
        .lock()
        .ok()
        .and_then(|g| g.power_profile.clone())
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

/// Formats system uptime milliseconds into a compact human-readable label (`"3d 4h 12m"`, `"4h 12m"`, `"12m"`).
pub fn format_uptime_duration(uptime_ms: u64) -> String {
    let total_mins = uptime_ms / 60_000;
    let days = total_mins / (24 * 60);
    let hours = (total_mins % (24 * 60)) / 60;
    let mins = total_mins % 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else if hours > 0 {
        format!("{hours}h {mins}m")
    } else {
        format!("{mins}m")
    }
}

/// Computes network download/upload throughput in KB/s (matching Android `formatNetworkThroughput`)
/// from two cumulative byte counters and elapsed seconds.
pub fn compute_network_throughput_kbps(
    prev_in_bytes: u64,
    prev_out_bytes: u64,
    curr_in_bytes: u64,
    curr_out_bytes: u64,
    elapsed_secs: f64,
) -> (f64, f64) {
    if elapsed_secs <= 0.05 {
        return (0.0, 0.0);
    }
    let down_bytes = curr_in_bytes.saturating_sub(prev_in_bytes) as f64;
    let up_bytes = curr_out_bytes.saturating_sub(prev_out_bytes) as f64;
    let down_kbps = ((down_bytes / 1024.0) / elapsed_secs * 10.0).round() / 10.0;
    let up_kbps = ((up_bytes / 1024.0) / elapsed_secs * 10.0).round() / 10.0;
    (down_kbps.max(0.0), up_kbps.max(0.0))
}

/// Converts WMI `MSAcpi_ThermalZoneTemperature.CurrentTemperature` (tenths of Kelvin) to Celsius,
/// rejecting bogus/uninitialized readings outside `10..=125` °C.
pub fn kelvin_tenths_to_celsius(raw_tenths_k: u32) -> Option<u32> {
    if raw_tenths_k < 2832 {
        return None;
    }
    let celsius = ((raw_tenths_k as f64 / 10.0) - 273.15).round();
    if (10.0..=125.0).contains(&celsius) {
        Some(celsius as u32)
    } else {
        None
    }
}

/// Parses Win32 `SYSTEM_POWER_STATUS` fields into `(battery_percent, battery_charging)`.
/// Returns `(None, None)` when no system battery is present (`BatteryFlag & 128 != 0`) or unknown (`255`).
pub fn parse_system_power_status(
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
) -> (Option<u32>, Option<bool>) {
    if (battery_flag & 128) != 0 || battery_life_percent == 255 {
        return (None, None);
    }
    let pct = (battery_life_percent as u32).min(100);
    let charging = ac_line_status == 1 || (battery_flag & 8) != 0;
    (Some(pct), Some(charging))
}

/// Maps a Windows power scheme GUID (from `powercfg /getactivescheme`) to the Bridge v1.2 wire value.
pub fn map_power_guid_to_profile(guid_or_output: &str) -> Option<&'static str> {
    let lower = guid_or_output.to_ascii_lowercase();
    if lower.contains("a1841308-3541-4fab-bc81-f71556f20b4a") {
        Some("silent")
    } else if lower.contains("8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c")
        || lower.contains("e9a42b02-d5df-448d-aa00-03f14749eb61")
    {
        Some("performance")
    } else if lower.contains("381b4222-f694-41f0-9685-ff5bb260df2e") {
        // Balanced is the default on Modern Standby laptops; map to "silent" or "performance"?
        // Prefer preserving any explicit user-selected profile if set, otherwise "silent".
        Some("silent")
    } else {
        None
    }
}

/// Classifies a Windows process executable name into a concise Android dashboard category.
pub fn classify_process_category(exe_name: &str) -> &'static str {
    let lower = exe_name.trim().to_ascii_lowercase();
    if lower.contains("chrome")
        || lower.contains("msedge")
        || lower.contains("firefox")
        || lower.contains("brave")
        || lower.contains("opera")
    {
        "Browser"
    } else if lower.contains("code")
        || lower.contains("devenv")
        || lower.contains("idea")
        || lower.contains("studio")
        || lower.contains("cargo")
        || lower.contains("rustc")
        || lower.contains("rust-analyzer")
        || lower.contains("node")
        || lower.contains("python")
        || lower.contains("java")
        || lower.contains("windowsterminal")
        || lower.contains("wt")
    {
        "Dev"
    } else if lower.contains("spotify")
        || lower.contains("obs")
        || lower.contains("vlc")
        || lower.contains("discord")
        || lower.contains("teams")
        || lower.contains("zoom")
    {
        "Media"
    } else if lower.contains("steam")
        || lower.contains("epic")
        || lower.contains("riot")
        || lower.contains("game")
    {
        "Gaming"
    } else if lower.contains("svchost")
        || lower.contains("dwm")
        || lower.contains("explorer")
        || lower.contains("system")
        || lower.contains("search")
        || lower.contains("runtimebroker")
    {
        "System"
    } else {
        "App"
    }
}

/// Sorts processes by CPU usage descending then working-set memory descending, keeping top `limit`.
pub fn rank_top_processes(mut items: Vec<ProcessInfoDto>, limit: usize) -> Vec<ProcessInfoDto> {
    items.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.memory_mb.cmp(&a.memory_mb))
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    items.truncate(limit);
    items
}

#[cfg(windows)]
mod win_collectors {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    const DISK_TTL: Duration = Duration::from_secs(15);
    const PROCESS_TTL: Duration = Duration::from_secs(3);
    const SLOW_WMI_TTL: Duration = Duration::from_secs(5);
    const POWER_SCHEME_TTL: Duration = Duration::from_secs(10);
    const PING_TTL: Duration = Duration::from_secs(10);
    const TOP_PROCESS_LIMIT: usize = 12;

    #[derive(Clone, Default)]
    struct StaticGpuInfo {
        model: Option<String>,
        vram_total_gb: Option<f64>,
        adapter_luid: Option<(u32, i32)>,
    }

    #[derive(Default)]
    struct NetSampleState {
        last_in: u64,
        last_out: u64,
        last_at: Option<Instant>,
    }

    #[derive(Default)]
    struct DiskCacheState {
        disks: Vec<DiskUsageDto>,
        updated_at: Option<Instant>,
    }

    #[derive(Default)]
    struct ProcessCacheState {
        processes: Vec<ProcessInfoDto>,
        prev_proc_times: HashMap<u32, u64>,
        last_wall: Option<Instant>,
        updated_at: Option<Instant>,
    }

    #[derive(Default, Clone)]
    struct SlowSensorCache {
        cpu_temp_c: Option<u32>,
        gpu_percent: Option<u32>,
        updated_at: Option<Instant>,
    }

    #[derive(Default, Clone)]
    struct PingCache {
        ping_ms: Option<u32>,
        packet_loss_percent: Option<u32>,
        updated_at: Option<Instant>,
    }

    #[derive(Default)]
    struct PowerSchemePollState {
        updated_at: Option<Instant>,
    }

    static CPU_MODEL_CACHE: OnceLock<Option<String>> = OnceLock::new();
    static GPU_STATIC_CACHE: OnceLock<StaticGpuInfo> = OnceLock::new();
    static NET_STATE: OnceLock<Mutex<NetSampleState>> = OnceLock::new();
    static DISK_CACHE: OnceLock<Mutex<DiskCacheState>> = OnceLock::new();
    static PROCESS_CACHE: OnceLock<Mutex<ProcessCacheState>> = OnceLock::new();
    static SLOW_SENSOR_CACHE: OnceLock<Mutex<SlowSensorCache>> = OnceLock::new();
    static SLOW_SENSOR_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
    static PING_CACHE: OnceLock<Mutex<PingCache>> = OnceLock::new();
    static PING_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
    static POWER_POLL_STATE: OnceLock<Mutex<PowerSchemePollState>> = OnceLock::new();

    pub(super) fn read_cpu_model_cached() -> Option<String> {
        CPU_MODEL_CACHE
            .get_or_init(|| {
                use windows::core::PCWSTR;
                use windows::Win32::System::Registry::{
                    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE,
                    KEY_READ, REG_VALUE_TYPE,
                };

                let subkey: Vec<u16> = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0\0"
                    .encode_utf16()
                    .collect();
                let value_name: Vec<u16> = "ProcessorNameString\0".encode_utf16().collect();
                let mut hkey = HKEY::default();
                unsafe {
                    if RegOpenKeyExW(
                        HKEY_LOCAL_MACHINE,
                        PCWSTR(subkey.as_ptr()),
                        0,
                        KEY_READ,
                        &mut hkey,
                    )
                    .is_err()
                    {
                        return None;
                    }
                    let mut buf = vec![0u16; 256];
                    let mut byte_len = (buf.len() * 2) as u32;
                    let mut reg_type = REG_VALUE_TYPE::default();
                    let ok = RegQueryValueExW(
                        hkey,
                        PCWSTR(value_name.as_ptr()),
                        None,
                        Some(&mut reg_type),
                        Some(buf.as_mut_ptr() as *mut u8),
                        Some(&mut byte_len),
                    )
                    .is_ok();
                    let _ = RegCloseKey(hkey);
                    if !ok || byte_len < 2 {
                        return None;
                    }
                    let words = (byte_len as usize / 2).min(buf.len());
                    let raw = String::from_utf16_lossy(&buf[..words]);
                    let cleaned = raw
                        .trim_end_matches('\0')
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    if cleaned.is_empty() {
                        None
                    } else {
                        Some(cleaned)
                    }
                }
            })
            .clone()
    }

    fn read_gpu_static_cached() -> StaticGpuInfo {
        GPU_STATIC_CACHE
            .get_or_init(|| {
                use windows::Win32::Graphics::Dxgi::{
                    CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE,
                };

                let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory1>() }) else {
                    return StaticGpuInfo::default();
                };

                let mut best: Option<(usize, StaticGpuInfo)> = None;
                let mut idx = 0u32;
                while let Ok(adapter) = unsafe { factory.EnumAdapters1(idx) } {
                    idx += 1;
                    let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                        continue;
                    };
                    if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
                        continue;
                    }
                    let null_pos = desc
                        .Description
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.Description.len());
                    let name = String::from_utf16_lossy(&desc.Description[..null_pos])
                        .trim()
                        .to_string();
                    let vram_bytes = desc.DedicatedVideoMemory;
                    let vram_gb = if vram_bytes > 0 {
                        Some(((vram_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0)
                    } else {
                        None
                    };
                    let info = StaticGpuInfo {
                        model: if name.is_empty() { None } else { Some(name) },
                        vram_total_gb: vram_gb,
                        adapter_luid: Some((desc.AdapterLuid.LowPart, desc.AdapterLuid.HighPart)),
                    };
                    let should_replace = match &best {
                        None => true,
                        Some((prev_mem, _)) => vram_bytes > *prev_mem,
                    };
                    if should_replace {
                        best = Some((vram_bytes, info));
                    }
                }
                best.map(|(_, info)| info).unwrap_or_default()
            })
            .clone()
    }

    pub(super) fn sample_gpu_vram() -> (Option<String>, Option<f64>, Option<f64>) {
        use windows::core::Interface;
        use windows::Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
            DXGI_QUERY_VIDEO_MEMORY_INFO,
        };

        let static_info = read_gpu_static_cached();
        let mut vram_used_gb = None;

        if let Some((low, high)) = static_info.adapter_luid {
            if let Ok(factory) = unsafe { CreateDXGIFactory1::<IDXGIFactory1>() } {
                let mut idx = 0u32;
                while let Ok(adapter) = unsafe { factory.EnumAdapters1(idx) } {
                    idx += 1;
                    let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                        continue;
                    };
                    if desc.AdapterLuid.LowPart == low && desc.AdapterLuid.HighPart == high {
                        if let Ok(adapter3) = adapter.cast::<IDXGIAdapter3>() {
                            let mut mem_info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                            if unsafe {
                                adapter3.QueryVideoMemoryInfo(
                                    0,
                                    DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
                                    &mut mem_info,
                                )
                            }
                            .is_ok()
                            {
                                let used = (mem_info.CurrentUsage as f64
                                    / (1024.0 * 1024.0 * 1024.0)
                                    * 10.0)
                                    .round()
                                    / 10.0;
                                vram_used_gb = Some(used.max(0.0));
                            }
                        }
                        break;
                    }
                }
            }
        }

        (static_info.model, vram_used_gb, static_info.vram_total_gb)
    }

    pub(super) fn sample_network_kbps() -> (f64, f64) {
        use windows::Win32::NetworkManagement::IpHelper::{
            GetIfTable, IF_OPER_STATUS_OPERATIONAL, MIB_IFROW, MIB_IFTABLE, MIB_IF_TYPE_LOOPBACK,
        };

        const IF_TYPE_TUNNEL: u32 = 131;

        let mut size: u32 = 0;
        let _ = unsafe { GetIfTable(None, &mut size, false) };
        if size < std::mem::size_of::<MIB_IFTABLE>() as u32 {
            return (0.0, 0.0);
        }
        let mut buf = vec![0u8; size as usize];
        let table_ptr = buf.as_mut_ptr() as *mut MIB_IFTABLE;
        if unsafe { GetIfTable(Some(table_ptr), &mut size, false) } != 0 {
            return (0.0, 0.0);
        }

        let mut total_in: u64 = 0;
        let mut total_out: u64 = 0;
        unsafe {
            let count = (*table_ptr).dwNumEntries as usize;
            let max_rows = (buf.len().saturating_sub(std::mem::size_of::<u32>()))
                / std::mem::size_of::<MIB_IFROW>();
            let safe_count = count.min(max_rows);
            let rows = std::slice::from_raw_parts((*table_ptr).table.as_ptr(), safe_count);
            for row in rows {
                if row.dwOperStatus != IF_OPER_STATUS_OPERATIONAL {
                    continue;
                }
                if row.dwType == MIB_IF_TYPE_LOOPBACK || row.dwType == IF_TYPE_TUNNEL {
                    continue;
                }
                total_in = total_in.saturating_add(row.dwInOctets as u64);
                total_out = total_out.saturating_add(row.dwOutOctets as u64);
            }
        }

        let now = Instant::now();
        let mutex = NET_STATE.get_or_init(|| Mutex::new(NetSampleState::default()));
        let Ok(mut state) = mutex.lock() else {
            return (0.0, 0.0);
        };
        let result = match state.last_at {
            Some(prev_at) => {
                let elapsed = now.duration_since(prev_at).as_secs_f64();
                compute_network_throughput_kbps(
                    state.last_in,
                    state.last_out,
                    total_in,
                    total_out,
                    elapsed,
                )
            }
            None => (0.0, 0.0),
        };
        state.last_in = total_in;
        state.last_out = total_out;
        state.last_at = Some(now);
        result
    }

    pub(super) fn sample_battery() -> (Option<u32>, Option<bool>) {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

        let mut status = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
            return (None, None);
        }
        parse_system_power_status(
            status.ACLineStatus,
            status.BatteryFlag,
            status.BatteryLifePercent,
        )
    }

    pub(super) fn sample_uptime() -> String {
        use windows::Win32::System::SystemInformation::GetTickCount64;
        let ms = unsafe { GetTickCount64() };
        format_uptime_duration(ms)
    }

    pub(super) fn sample_disks_cached() -> Vec<DiskUsageDto> {
        let mutex = DISK_CACHE.get_or_init(|| Mutex::new(DiskCacheState::default()));
        let now = Instant::now();
        if let Ok(guard) = mutex.lock() {
            if let Some(updated) = guard.updated_at {
                if now.duration_since(updated) < DISK_TTL {
                    return guard.disks.clone();
                }
            }
        }

        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{
            GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives,
        };
        const DRIVE_FIXED: u32 = 3;

        let mask = unsafe { GetLogicalDrives() };
        let mut disks = Vec::new();
        for bit in 0..26u32 {
            if (mask & (1 << bit)) == 0 {
                continue;
            }
            let letter = (b'A' + bit as u8) as char;
            let root = format!("{letter}:\\");
            let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
            let drive_type = unsafe { GetDriveTypeW(PCWSTR(wide.as_ptr())) };
            if drive_type != DRIVE_FIXED {
                continue;
            }
            let mut free_avail = 0u64;
            let mut total_bytes = 0u64;
            let mut total_free = 0u64;
            if unsafe {
                GetDiskFreeSpaceExW(
                    PCWSTR(wide.as_ptr()),
                    Some(&mut free_avail),
                    Some(&mut total_bytes),
                    Some(&mut total_free),
                )
            }
            .is_ok()
                && total_bytes > 0
            {
                let used_bytes = total_bytes.saturating_sub(total_free);
                let total_gb =
                    ((total_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0;
                let used_gb =
                    ((used_bytes as f64 / (1024.0 * 1024.0 * 1024.0)) * 10.0).round() / 10.0;
                let pct = ((used_bytes as f64 / total_bytes as f64) * 100.0)
                    .round()
                    .clamp(0.0, 100.0) as u32;
                disks.push(DiskUsageDto {
                    drive: format!("{letter}:"),
                    percent: pct,
                    used_gb,
                    total_gb,
                });
            }
        }

        if let Ok(mut guard) = mutex.lock() {
            guard.disks = disks.clone();
            guard.updated_at = Some(now);
        }
        disks
    }

    pub(super) fn sample_processes_cached() -> Vec<ProcessInfoDto> {
        let mutex = PROCESS_CACHE.get_or_init(|| Mutex::new(ProcessCacheState::default()));
        let now = Instant::now();
        let (prev_times, elapsed_100ns) = {
            let Ok(guard) = mutex.lock() else {
                return Vec::new();
            };
            if let Some(updated) = guard.updated_at {
                if now.duration_since(updated) < PROCESS_TTL {
                    return guard.processes.clone();
                }
            }
            let elapsed = guard
                .last_wall
                .map(|t| now.duration_since(t).as_secs_f64() * 10_000_000.0)
                .unwrap_or(0.0);
            (guard.prev_proc_times.clone(), elapsed)
        };

        use windows::Win32::Foundation::{CloseHandle, FILETIME};
        use windows::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows::Win32::System::ProcessStatus::{
            GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows::Win32::System::Threading::{
            GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        let num_cpus = std::thread::available_parallelism()
            .map(|n| n.get() as f64)
            .unwrap_or(1.0)
            .max(1.0);
        let filetime_to_u64 =
            |ft: FILETIME| ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);

        let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
            return Vec::new();
        };

        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut next_times: HashMap<u32, u64> = HashMap::new();
        let mut list = Vec::new();

        if unsafe { Process32FirstW(snap, &mut entry) }.is_ok() {
            loop {
                let pid = entry.th32ProcessID;
                if pid > 4 {
                    let null_pos = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let exe = String::from_utf16_lossy(&entry.szExeFile[..null_pos]);
                    let display_name = exe.strip_suffix(".exe").unwrap_or(&exe).to_string();

                    if !display_name.is_empty() {
                        if let Ok(handle) =
                            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
                        {
                            let mut mem = PROCESS_MEMORY_COUNTERS {
                                cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                                ..Default::default()
                            };
                            let mem_mb = if unsafe {
                                GetProcessMemoryInfo(
                                    handle,
                                    &mut mem,
                                    std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                                )
                            }
                            .is_ok()
                            {
                                (mem.WorkingSetSize as u64 / (1024 * 1024)) as u32
                            } else {
                                0
                            };

                            let mut creation = FILETIME::default();
                            let mut exit = FILETIME::default();
                            let mut kernel = FILETIME::default();
                            let mut user = FILETIME::default();
                            let mut cpu_pct = 0.0f64;
                            if unsafe {
                                GetProcessTimes(
                                    handle,
                                    &mut creation,
                                    &mut exit,
                                    &mut kernel,
                                    &mut user,
                                )
                            }
                            .is_ok()
                            {
                                let total_proc = filetime_to_u64(kernel)
                                    .saturating_add(filetime_to_u64(user));
                                next_times.insert(pid, total_proc);
                                if elapsed_100ns > 1_000_000.0 {
                                    if let Some(&prev_total) = prev_times.get(&pid) {
                                        let delta = total_proc.saturating_sub(prev_total) as f64;
                                        cpu_pct = ((delta / (elapsed_100ns * num_cpus)) * 100.0
                                            * 10.0)
                                            .round()
                                            / 10.0;
                                        cpu_pct = cpu_pct.clamp(0.0, 100.0);
                                    }
                                }
                            }
                            unsafe {
                                let _ = CloseHandle(handle);
                            }

                            if mem_mb > 0 || cpu_pct > 0.0 {
                                list.push(ProcessInfoDto {
                                    pid,
                                    category: classify_process_category(&display_name).to_string(),
                                    name: display_name,
                                    cpu_percent: cpu_pct,
                                    memory_mb: mem_mb,
                                });
                            }
                        }
                    }
                }
                if unsafe { Process32NextW(snap, &mut entry) }.is_err() {
                    break;
                }
            }
        }
        unsafe {
            let _ = CloseHandle(snap);
        }

        let ranked = rank_top_processes(list, TOP_PROCESS_LIMIT);
        if let Ok(mut guard) = mutex.lock() {
            guard.processes = ranked.clone();
            guard.prev_proc_times = next_times;
            guard.last_wall = Some(now);
            guard.updated_at = Some(now);
        }
        ranked
    }

    fn query_wmi_cpu_temp_and_gpu_util() -> (Option<u32>, Option<u32>) {
        use windows::core::BSTR;
        use windows::Win32::System::Com::{
            CoCreateInstance, CoSetProxyBlanket, CLSCTX_INPROC_SERVER, EOAC_NONE,
            RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
        };
        const RPC_C_AUTHN_WINNT: u32 = 10;
        const RPC_C_AUTHZ_NONE: u32 = 0;
        use windows::Win32::System::Wmi::{
            IWbemLocator, WbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
            WBEM_INFINITE,
        };

        let _com = ComApartmentGuard::init_mta();
        let mut cpu_temp_c: Option<u32> = None;
        let mut gpu_percent: Option<u32> = None;

        unsafe {
            let Ok(locator): Result<IWbemLocator, _> =
                CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)
            else {
                return (None, None);
            };

            // 1) CPU thermal zone via ROOT\WMI -> MSAcpi_ThermalZoneTemperature
            if let Ok(svc) = locator.ConnectServer(
                &BSTR::from("ROOT\\WMI"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            ) {
                let _ = CoSetProxyBlanket(
                    &svc,
                    RPC_C_AUTHN_WINNT,
                    RPC_C_AUTHZ_NONE,
                    None,
                    RPC_C_AUTHN_LEVEL_CALL,
                    RPC_C_IMP_LEVEL_IMPERSONATE,
                    None,
                    EOAC_NONE,
                );
                if let Ok(enumerator) = svc.ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature"),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                ) {
                    let mut objs = [None];
                    let mut returned = 0u32;
                    while enumerator.Next(WBEM_INFINITE, &mut objs, &mut returned).is_ok()
                        && returned > 0
                    {
                        if let Some(obj) = objs[0].take() {
                            let mut val = Default::default();
                            if obj
                                .Get(&BSTR::from("CurrentTemperature"), 0, &mut val, None, None)
                                .is_ok()
                            {
                                if let Ok(raw) = u32::try_from(&val) {
                                    if let Some(c) = kelvin_tenths_to_celsius(raw) {
                                        cpu_temp_c = Some(cpu_temp_c.map_or(c, |prev| prev.max(c)));
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // 2) GPU engine utilization via ROOT\CIMV2 -> Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine
            if let Ok(svc) = locator.ConnectServer(
                &BSTR::from("ROOT\\CIMV2"),
                &BSTR::new(),
                &BSTR::new(),
                &BSTR::new(),
                0,
                &BSTR::new(),
                None,
            ) {
                let _ = CoSetProxyBlanket(
                    &svc,
                    RPC_C_AUTHN_WINNT,
                    RPC_C_AUTHZ_NONE,
                    None,
                    RPC_C_AUTHN_LEVEL_CALL,
                    RPC_C_IMP_LEVEL_IMPERSONATE,
                    None,
                    EOAC_NONE,
                );
                if let Ok(enumerator) = svc.ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from(
                        "SELECT UtilizationPercentage FROM Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine",
                    ),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                ) {
                    let mut objs = [None];
                    let mut returned = 0u32;
                    let mut sum_util: u64 = 0;
                    let mut saw_any = false;
                    while enumerator.Next(WBEM_INFINITE, &mut objs, &mut returned).is_ok()
                        && returned > 0
                    {
                        if let Some(obj) = objs[0].take() {
                            let mut val = Default::default();
                            if obj
                                .Get(
                                    &BSTR::from("UtilizationPercentage"),
                                    0,
                                    &mut val,
                                    None,
                                    None,
                                )
                                .is_ok()
                            {
                                if let Ok(v) = u64::try_from(&val) {
                                    sum_util = sum_util.saturating_add(v);
                                    saw_any = true;
                                } else if let Ok(v) = u32::try_from(&val) {
                                    sum_util = sum_util.saturating_add(v as u64);
                                    saw_any = true;
                                }
                            }
                        }
                    }
                    if saw_any {
                        gpu_percent = Some(sum_util.min(100) as u32);
                    }
                }
            }
        }

        (cpu_temp_c, gpu_percent)
    }

    pub(super) fn sample_slow_wmi_nonblocking() -> (Option<u32>, Option<u32>) {
        let mutex = SLOW_SENSOR_CACHE.get_or_init(|| Mutex::new(SlowSensorCache::default()));
        let now = Instant::now();
        let (cached, stale) = match mutex.lock() {
            Ok(g) => {
                let is_stale = g
                    .updated_at
                    .map(|t| now.duration_since(t) >= SLOW_WMI_TTL)
                    .unwrap_or(true);
                ((g.cpu_temp_c, g.gpu_percent), is_stale)
            }
            Err(_) => ((None, None), false),
        };

        if stale
            && SLOW_SENSOR_IN_FLIGHT
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        {
            let _ = std::thread::Builder::new()
                .name("luixiang-wmi-telemetry".to_string())
                .spawn(move || {
                    let (cpu_t, gpu_p) = query_wmi_cpu_temp_and_gpu_util();
                    if let Ok(mut g) = mutex.lock() {
                        g.cpu_temp_c = cpu_t;
                        g.gpu_percent = gpu_p;
                        g.updated_at = Some(Instant::now());
                    }
                    SLOW_SENSOR_IN_FLIGHT.store(false, Ordering::Release);
                });
        }

        cached
    }

    fn probe_local_gateway_ping() -> (Option<u32>, Option<u32>) {
        use std::net::Ipv4Addr;
        use windows::Win32::NetworkManagement::IpHelper::{
            GetIpForwardTable, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
            MIB_IPFORWARDROW, MIB_IPFORWARDTABLE,
        };

        // Find default IPv4 gateway (0.0.0.0/0); ONLY ping private/link-local LAN gateways (zero external network calls).
        let mut size: u32 = 0;
        let _ = unsafe { GetIpForwardTable(None, &mut size, false) };
        if size < std::mem::size_of::<MIB_IPFORWARDTABLE>() as u32 {
            return (None, None);
        }
        let mut buf = vec![0u8; size as usize];
        let table_ptr = buf.as_mut_ptr() as *mut MIB_IPFORWARDTABLE;
        if unsafe { GetIpForwardTable(Some(table_ptr), &mut size, false) } != 0 {
            return (None, None);
        }

        let mut gateway_ip: Option<Ipv4Addr> = None;
        unsafe {
            let count = (*table_ptr).dwNumEntries as usize;
            let max_rows = (buf.len().saturating_sub(std::mem::size_of::<u32>()))
                / std::mem::size_of::<MIB_IPFORWARDROW>();
            let safe_count = count.min(max_rows);
            let rows = std::slice::from_raw_parts((*table_ptr).table.as_ptr(), safe_count);
            for row in rows {
                if row.dwForwardDest == 0 {
                    let ip = Ipv4Addr::from(u32::from_be(row.dwForwardNextHop));
                    if ip.is_private() || ip.is_link_local() {
                        gateway_ip = Some(ip);
                        break;
                    }
                }
            }
        }

        let Some(gw) = gateway_ip else {
            return (None, None);
        };

        let Ok(icmp) = (unsafe { IcmpCreateFile() }) else {
            return (None, None);
        };
        let dest_addr = u32::from_ne_bytes(gw.octets());
        let send_data = [0x61u8; 16];
        let mut reply_buf = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + send_data.len() + 16];
        let replies = unsafe {
            IcmpSendEcho(
                icmp,
                dest_addr,
                send_data.as_ptr() as *const _,
                send_data.len() as u16,
                None,
                reply_buf.as_mut_ptr() as *mut _,
                reply_buf.len() as u32,
                250,
            )
        };
        let _ = unsafe { IcmpCloseHandle(icmp) };

        if replies > 0 {
            let reply = unsafe { &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY) };
            if reply.Status == 0 {
                return (Some(reply.RoundTripTime), Some(0));
            }
        }
        (None, Some(100))
    }

    pub(super) fn sample_local_ping_nonblocking() -> (Option<u32>, Option<u32>) {
        let mutex = PING_CACHE.get_or_init(|| Mutex::new(PingCache::default()));
        let now = Instant::now();
        let (cached, stale) = match mutex.lock() {
            Ok(g) => {
                let is_stale = g
                    .updated_at
                    .map(|t| now.duration_since(t) >= PING_TTL)
                    .unwrap_or(true);
                ((g.ping_ms, g.packet_loss_percent), is_stale)
            }
            Err(_) => ((None, None), false),
        };

        if stale
            && PING_IN_FLIGHT
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
        {
            let _ = std::thread::Builder::new()
                .name("luixiang-local-ping".to_string())
                .spawn(move || {
                    let (ping_ms, loss) = probe_local_gateway_ping();
                    if let Ok(mut g) = mutex.lock() {
                        g.ping_ms = ping_ms;
                        g.packet_loss_percent = loss;
                        g.updated_at = Some(Instant::now());
                    }
                    PING_IN_FLIGHT.store(false, Ordering::Release);
                });
        }

        cached
    }

    pub(super) fn sample_power_profile_cached() -> Option<String> {
        if let Some(existing) = cached_power_profile() {
            let mutex = POWER_POLL_STATE.get_or_init(|| Mutex::new(PowerSchemePollState::default()));
            let fresh = mutex
                .lock()
                .ok()
                .and_then(|g| g.updated_at)
                .is_some_and(|t| t.elapsed() < POWER_SCHEME_TTL);
            if fresh {
                return Some(existing);
            }
        }

        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let mutex = POWER_POLL_STATE.get_or_init(|| Mutex::new(PowerSchemePollState::default()));
        if let Ok(mut g) = mutex.lock() {
            if g.updated_at.is_some_and(|t| t.elapsed() < POWER_SCHEME_TTL) {
                return cached_power_profile();
            }
            g.updated_at = Some(Instant::now());
        }

        if let Ok(out) = std::process::Command::new("powercfg")
            .arg("/getactivescheme")
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let stdout = String::from_utf8_lossy(&out.stdout);
            if let Some(mapped) = map_power_guid_to_profile(&stdout) {
                // Keep explicit "gaming" selection if Balanced fallback is active
                if cached_power_profile().as_deref() != Some("gaming") {
                    update_cached_power_profile(Some(mapped));
                }
            }
        }

        cached_power_profile()
    }
}

/// Samples current Windows CPU, GPU, memory, VRAM, network, disk, process, battery, uptime,
/// display brightness, and power profile telemetry within the 800 ms snapshot budget.
pub fn sample_windows_telemetry(
    prev_cpu: &mut Option<CpuTimesSample>,
) -> Result<WindowsTelemetrySnapshot, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        use windows::Win32::System::Threading::GetSystemTimes;

        let filetime_to_u64 =
            |ft: FILETIME| -> u64 { ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64) };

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

        let cpu_model = win_collectors::read_cpu_model_cached();
        let (gpu_model, vram_used_gb, vram_total_gb) = win_collectors::sample_gpu_vram();
        let (net_down_kbps, net_up_kbps) = win_collectors::sample_network_kbps();
        let (battery_percent, battery_charging) = win_collectors::sample_battery();
        let uptime = win_collectors::sample_uptime();
        let disks = win_collectors::sample_disks_cached();
        let processes = win_collectors::sample_processes_cached();
        let (cpu_temp_c, gpu_percent) = win_collectors::sample_slow_wmi_nonblocking();
        let (ping_ms, packet_loss_percent) = win_collectors::sample_local_ping_nonblocking();
        let brightness_percent = cached_brightness_percent();
        let power_profile = win_collectors::sample_power_profile_cached();

        Ok(WindowsTelemetrySnapshot {
            cpu_percent,
            cpu_temp_c,
            cpu_model,
            gpu_percent,
            gpu_temp_c: None,
            gpu_power_w: None,
            gpu_model,
            ram_used_gb: used_gb,
            ram_total_gb: total_rounded,
            ram_percent: mem.dwMemoryLoad,
            vram_used_gb,
            vram_total_gb,
            net_down_kbps,
            net_up_kbps,
            ping_ms,
            packet_loss_percent,
            uptime,
            disks,
            processes,
            battery_percent,
            battery_charging,
            brightness_percent,
            power_profile,
        })
    }

    #[cfg(not(windows))]
    {
        let _ = prev_cpu;
        Ok(WindowsTelemetrySnapshot {
            brightness_percent: cached_brightness_percent(),
            power_profile: cached_power_profile(),
            ..Default::default()
        })
    }
}
