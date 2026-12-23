use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayBrightnessDto {
    pub percent: u8,
    pub supported: bool,
    pub backend: String, // "wmi" | "ddc_ci" | "unsupported"
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrightnessMonitorDto {
    pub id: String,          // e.g. "wmi:<instance_name>" | "ddc:<device_name>" | "unsupported:<device_name>"
    pub name: String,        // e.g. "Pantalla integrada (LEN9059)" | "S19D300"
    pub device_name: String, // e.g. "\\\\.\\DISPLAY1"
    pub is_primary: bool,
    pub supported: bool,
    pub backend: String,     // "wmi" | "ddc_ci" | "unsupported"
    pub percent: Option<u8>,
}

/// Normalizes a DDC/CI `[min, cur, max]` brightness reading into `[0, 100]`.
pub fn normalize_ddc_brightness(min: u32, cur: u32, max: u32) -> u8 {
    if max <= min {
        return 0;
    }
    let clamped = cur.clamp(min, max);
    let pct = ((clamped - min) as f64 / (max - min) as f64) * 100.0;
    pct.round().clamp(0.0, 100.0) as u8
}

/// Maps a `[0, 100]` percentage into a DDC/CI `[min, max]` raw value.
pub fn denormalize_ddc_brightness(min: u32, max: u32, percent: u8) -> u32 {
    if max <= min {
        return min;
    }
    let pct = (percent.min(100) as f64) / 100.0;
    (min as f64 + pct * (max - min) as f64)
        .round()
        .clamp(min as f64, max as f64) as u32
}

/// Filters `(hmonitor_raw, ddc_supported)` probe pairs down to capable `HMONITOR` handles.
pub fn filter_capable_ddc_monitors(probes: &[(isize, bool)]) -> Vec<isize> {
    probes
        .iter()
        .filter_map(|&(hmon, supported)| if supported { Some(hmon) } else { None })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrightnessBackendKind {
    Wmi,
    DdcCi,
    Unsupported,
}

impl BrightnessBackendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wmi => "wmi",
            Self::DdcCi => "ddc_ci",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedBrightnessBackend {
    pub topology_signature: Vec<isize>,
    pub backend: BrightnessBackendKind,
    pub last_percent: Option<u8>,
}

/// Resolves display brightness using a per-topology cached backend so desktop hosts without WMI
/// avoid repeated WMI connection attempts and unsupported topologies skip both WMI and DDC/CI.
pub fn resolve_cached_brightness_backend<FWmi, FDdc>(
    cache: &mut Option<CachedBrightnessBackend>,
    topology_sig: &[isize],
    force_refresh: bool,
    mut probe_wmi: FWmi,
    mut probe_ddc: FDdc,
) -> DisplayBrightnessDto
where
    FWmi: FnMut() -> Option<u8>,
    FDdc: FnMut() -> Option<u8>,
{
    if !force_refresh {
        if let Some(ref mut entry) = cache {
            if !should_refresh_ddc_cache(&entry.topology_signature, topology_sig) {
                match entry.backend {
                    BrightnessBackendKind::Wmi => {
                        if let Some(percent) = probe_wmi() {
                            entry.last_percent = Some(percent);
                            return DisplayBrightnessDto {
                                percent,
                                supported: true,
                                backend: BrightnessBackendKind::Wmi.as_str().to_string(),
                            };
                        }
                        // Fall through to re-probe if WMI unexpectedly stopped responding.
                    }
                    BrightnessBackendKind::DdcCi => {
                        if let Some(percent) = probe_ddc() {
                            entry.last_percent = Some(percent);
                            return DisplayBrightnessDto {
                                percent,
                                supported: true,
                                backend: BrightnessBackendKind::DdcCi.as_str().to_string(),
                            };
                        }
                        if let Some(percent) = entry.last_percent {
                            return DisplayBrightnessDto {
                                percent,
                                supported: true,
                                backend: BrightnessBackendKind::DdcCi.as_str().to_string(),
                            };
                        }
                        // Fall through to re-probe if DDC/CI failed with no cached percent.
                    }
                    BrightnessBackendKind::Unsupported => {
                        return DisplayBrightnessDto {
                            percent: 0,
                            supported: false,
                            backend: BrightnessBackendKind::Unsupported.as_str().to_string(),
                        };
                    }
                }
            }
        }
    }

    if let Some(percent) = probe_wmi() {
        *cache = Some(CachedBrightnessBackend {
            topology_signature: topology_sig.to_vec(),
            backend: BrightnessBackendKind::Wmi,
            last_percent: Some(percent),
        });
        return DisplayBrightnessDto {
            percent,
            supported: true,
            backend: BrightnessBackendKind::Wmi.as_str().to_string(),
        };
    }

    if let Some(percent) = probe_ddc() {
        *cache = Some(CachedBrightnessBackend {
            topology_signature: topology_sig.to_vec(),
            backend: BrightnessBackendKind::DdcCi,
            last_percent: Some(percent),
        });
        return DisplayBrightnessDto {
            percent,
            supported: true,
            backend: BrightnessBackendKind::DdcCi.as_str().to_string(),
        };
    }

    *cache = Some(CachedBrightnessBackend {
        topology_signature: topology_sig.to_vec(),
        backend: BrightnessBackendKind::Unsupported,
        last_percent: None,
    });
    DisplayBrightnessDto {
        percent: 0,
        supported: false,
        backend: BrightnessBackendKind::Unsupported.as_str().to_string(),
    }
}

/// Returns `true` when the sorted display topology signature differs from the cached signature.
pub fn should_refresh_ddc_cache(cached_sig: &[isize], current_sig: &[isize]) -> bool {
    cached_sig != current_sig
}

/// Resolves target brightness backends `(run_wmi, ddc_device_names)` from discovered monitors
/// and an optional explicit list of selected monitor IDs, ignoring unsupported monitors.
pub fn resolve_brightness_targets(
    monitors: &[BrightnessMonitorDto],
    target_ids: Option<&[String]>,
) -> (bool, Vec<String>) {
    let mut run_wmi = false;
    let mut ddc_device_names = Vec::new();

    for monitor in monitors {
        if !monitor.supported {
            continue;
        }
        if let Some(ids) = target_ids {
            if !ids.iter().any(|id| id == &monitor.id) {
                continue;
            }
        }
        match monitor.backend.as_str() {
            "wmi" => run_wmi = true,
            "ddc_ci" => ddc_device_names.push(monitor.device_name.clone()),
            _ => {}
        }
    }

    (run_wmi, ddc_device_names)
}

#[cfg(any(windows, test))]
pub(super) fn extract_monitor_hardware_stem(raw: &str) -> Option<String> {
    let normalized = raw.trim().replace('#', "\\");
    let parts: Vec<&str> = normalized.split('\\').filter(|s| !s.is_empty()).collect();
    for window in parts.windows(2) {
        if window[0].eq_ignore_ascii_case("MONITOR") || window[0].eq_ignore_ascii_case("DISPLAY") {
            let stem = window[1].trim();
            if !stem.is_empty() {
                return Some(stem.to_ascii_uppercase());
            }
        }
    }
    None
}

/// Initializes process-wide COM security with `RPC_C_IMP_LEVEL_IMPERSONATE` before
/// Tauri/WebView2 initializes COM, preventing `WBEM_E_ACCESS_DENIED` on WMI calls.
pub fn init_com_security_for_wmi() {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{
            CoInitializeSecurity, EOAC_NONE, RPC_C_AUTHN_LEVEL_DEFAULT,
            RPC_C_IMP_LEVEL_IMPERSONATE,
        };

        // Ignore RPC_E_TOO_LATE when COM security was already initialized in this process.
        unsafe {
            let _ = CoInitializeSecurity(
                None,
                -1,
                None,
                None,
                RPC_C_AUTHN_LEVEL_DEFAULT,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
                None,
            );
        }
    }
}

#[cfg(windows)]
fn set_wmi_proxy_blanket<P>(proxy: P)
where
    P: windows::core::Param<windows::core::IUnknown>,
{
    use windows::Win32::System::Com::{
        CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };

    const RPC_C_AUTHN_WINNT: u32 = 10;
    const RPC_C_AUTHZ_NONE: u32 = 0;

    unsafe {
        let _ = CoSetProxyBlanket(
            proxy,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        );
    }
}

#[cfg(windows)]
fn connect_wmi_root_wmi() -> Result<windows::Win32::System::Wmi::IWbemServices, String> {
    use windows::core::BSTR;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::System::Wmi::{IWbemLocator, WbemLocator};

    init_com_security_for_wmi();
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("IWbemLocator failed: {e}"))?;
        let services = locator
            .ConnectServer(
                &BSTR::from(r"\\.\ROOT\WMI"),
                None,
                None,
                None,
                0,
                None,
                None,
            )
            .map_err(|e| format!("ConnectServer ROOT\\WMI failed: {e}"))?;
        set_wmi_proxy_blanket(&services);
        Ok(services)
    }
}

#[cfg(windows)]
fn decode_wmi_uint16_array_string(val: &windows::core::VARIANT) -> Option<String> {
    use windows::Win32::System::Com::SAFEARRAY;
    use windows::Win32::System::Ole::{
        SafeArrayAccessData, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayGetVartype,
        SafeArrayUnaccessData,
    };
    use windows::Win32::System::Variant::{VT_ARRAY, VT_I2, VT_I4, VT_UI2, VT_UI4};

    let raw = val.as_raw();
    let vt = unsafe { raw.Anonymous.Anonymous.vt };
    if (vt & VT_ARRAY.0) == 0 {
        return None;
    }
    let parray = unsafe { raw.Anonymous.Anonymous.Anonymous.parray } as *const SAFEARRAY;
    if parray.is_null() {
        return None;
    }

    unsafe {
        let elem_vt = SafeArrayGetVartype(parray).ok()?;
        let lbound = SafeArrayGetLBound(parray, 1).ok()?;
        let ubound = SafeArrayGetUBound(parray, 1).ok()?;
        if ubound < lbound {
            return None;
        }
        let len = (ubound - lbound + 1) as usize;
        let mut data_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        SafeArrayAccessData(parray, &mut data_ptr).ok()?;

        let mut units: Vec<u16> = Vec::with_capacity(len);
        if !data_ptr.is_null() {
            if elem_vt == VT_I4 || elem_vt == VT_UI4 {
                let slice = std::slice::from_raw_parts(data_ptr as *const i32, len);
                for &v in slice {
                    if v == 0 {
                        break;
                    }
                    if let Ok(ch) = u16::try_from(v as u32) {
                        units.push(ch);
                    }
                }
            } else if elem_vt == VT_I2 || elem_vt == VT_UI2 {
                let slice = std::slice::from_raw_parts(data_ptr as *const u16, len);
                for &v in slice {
                    if v == 0 {
                        break;
                    }
                    units.push(v);
                }
            }
        }
        let _ = SafeArrayUnaccessData(parray);

        let decoded = String::from_utf16_lossy(&units).trim().to_string();
        if decoded.is_empty() {
            None
        } else {
            Some(decoded)
        }
    }
}

#[cfg(windows)]
#[derive(Debug, Clone)]
struct WmiMonitorIdRecord {
    stem: Option<String>,
    friendly_name: Option<String>,
}

#[cfg(windows)]
#[derive(Debug, Clone)]
struct WmiMonitorBrightnessRecord {
    instance_name: String,
    stem: Option<String>,
    current_brightness: u8,
}

#[cfg(windows)]
fn query_wmi_monitor_metadata() -> (Vec<WmiMonitorIdRecord>, Vec<WmiMonitorBrightnessRecord>) {
    use windows::core::{w, BSTR, VARIANT};
    use windows::Win32::System::Wmi::{
        IWbemClassObject, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE,
    };

    let Ok(services) = connect_wmi_root_wmi() else {
        return (Vec::new(), Vec::new());
    };

    let mut ids = Vec::new();
    let mut brightness_rows = Vec::new();

    unsafe {
        if let Ok(enumerator) = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT InstanceName, UserFriendlyName FROM WmiMonitorID"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        ) {
            set_wmi_proxy_blanket(&enumerator);
            loop {
                let mut objs: [Option<IWbemClassObject>; 1] = [None];
                let mut returned: u32 = 0;
                if enumerator
                    .Next(WBEM_INFINITE, &mut objs, &mut returned)
                    .is_err()
                    || returned == 0
                {
                    break;
                }
                let Some(ref obj) = objs[0] else {
                    continue;
                };
                let mut inst_var = VARIANT::default();
                let inst_name = obj
                    .Get(w!("InstanceName"), 0, &mut inst_var, None, None)
                    .ok()
                    .and_then(|_| BSTR::try_from(&inst_var).ok())
                    .map(|b| b.to_string())
                    .unwrap_or_default();
                let mut name_var = VARIANT::default();
                let friendly_name = obj
                    .Get(w!("UserFriendlyName"), 0, &mut name_var, None, None)
                    .ok()
                    .and_then(|_| decode_wmi_uint16_array_string(&name_var));
                ids.push(WmiMonitorIdRecord {
                    stem: extract_monitor_hardware_stem(&inst_name),
                    friendly_name,
                });
            }
        }

        if let Ok(enumerator) = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT InstanceName, CurrentBrightness FROM WmiMonitorBrightness"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        ) {
            set_wmi_proxy_blanket(&enumerator);
            loop {
                let mut objs: [Option<IWbemClassObject>; 1] = [None];
                let mut returned: u32 = 0;
                if enumerator
                    .Next(WBEM_INFINITE, &mut objs, &mut returned)
                    .is_err()
                    || returned == 0
                {
                    break;
                }
                let Some(ref obj) = objs[0] else {
                    continue;
                };
                let mut inst_var = VARIANT::default();
                let Some(instance_name) = obj
                    .Get(w!("InstanceName"), 0, &mut inst_var, None, None)
                    .ok()
                    .and_then(|_| BSTR::try_from(&inst_var).ok())
                    .map(|b| b.to_string())
                    .filter(|s| !s.is_empty())
                else {
                    continue;
                };
                let mut bri_var = VARIANT::default();
                let Ok(()) = obj.Get(w!("CurrentBrightness"), 0, &mut bri_var, None, None) else {
                    continue;
                };
                let Ok(pct) = u32::try_from(&bri_var) else {
                    continue;
                };
                brightness_rows.push(WmiMonitorBrightnessRecord {
                    stem: extract_monitor_hardware_stem(&instance_name),
                    instance_name,
                    current_brightness: pct.min(100) as u8,
                });
            }
        }
    }

    (ids, brightness_rows)
}

#[cfg(windows)]
fn wmi_get_brightness() -> Option<u8> {
    use windows::core::{w, BSTR, VARIANT};
    use windows::Win32::System::Wmi::{
        IWbemClassObject, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE,
    };

    let services = connect_wmi_root_wmi().ok()?;
    unsafe {
        let enumerator = services
            .ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT CurrentBrightness FROM WmiMonitorBrightness"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .ok()?;
        set_wmi_proxy_blanket(&enumerator);

        let mut objs: [Option<IWbemClassObject>; 1] = [None];
        let mut returned: u32 = 0;
        let hr = enumerator.Next(WBEM_INFINITE, &mut objs, &mut returned);
        if hr.is_err() || returned == 0 {
            return None;
        }
        let obj = objs[0].as_ref()?;
        let mut val = VARIANT::default();
        obj.Get(w!("CurrentBrightness"), 0, &mut val, None, None)
            .ok()?;
        let pct = u32::try_from(&val).ok()?;
        Some(pct.min(100) as u8)
    }
}

#[cfg(windows)]
fn wmi_set_brightness(percent: u8) -> Result<bool, String> {
    use windows::core::{w, BSTR, VARIANT};
    use windows::Win32::System::Wmi::{
        IWbemClassObject, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE,
    };

    let log_err = |msg: &str| {
        #[cfg(debug_assertions)]
        eprintln!("[wmi_set_brightness] {msg}");
        #[cfg(not(debug_assertions))]
        let _ = msg;
    };

    let services = connect_wmi_root_wmi().map_err(|e| {
        log_err(&e);
        e
    })?;
    let clamped = percent.min(100);

    unsafe {
        let mut class_obj: Option<IWbemClassObject> = None;
        services
            .GetObject(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                Default::default(),
                None,
                Some(&mut class_obj),
                None,
            )
            .map_err(|e| {
                let msg = format!("GetObject(WmiMonitorBrightnessMethods) failed: {e}");
                log_err(&msg);
                msg
            })?;
        let Some(class_obj) = class_obj else {
            let msg = "GetObject(WmiMonitorBrightnessMethods) returned null".to_string();
            log_err(&msg);
            return Err(msg);
        };

        let mut in_sig: Option<IWbemClassObject> = None;
        class_obj
            .GetMethod(w!("WmiSetBrightness"), 0, &mut in_sig, std::ptr::null_mut())
            .map_err(|e| {
                let msg = format!("GetMethod(WmiSetBrightness) failed: {e}");
                log_err(&msg);
                msg
            })?;
        let Some(in_sig) = in_sig else {
            let msg = "GetMethod(WmiSetBrightness) returned null signature".to_string();
            log_err(&msg);
            return Err(msg);
        };

        let enumerator = services
            .CreateInstanceEnum(
                &BSTR::from("WmiMonitorBrightnessMethods"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )
            .map_err(|e| {
                let msg = format!("CreateInstanceEnum(WmiMonitorBrightnessMethods) failed: {e}");
                log_err(&msg);
                msg
            })?;
        set_wmi_proxy_blanket(&enumerator);

        let mut any_ok = false;
        let mut instance_count = 0usize;
        let mut last_err: Option<String> = None;

        loop {
            let mut objs: [Option<IWbemClassObject>; 1] = [None];
            let mut returned: u32 = 0;
            let hr = enumerator.Next(WBEM_INFINITE, &mut objs, &mut returned);
            if hr.is_err() {
                let msg = format!(
                    "CreateInstanceEnum Next(WmiMonitorBrightnessMethods) failed: HRESULT(0x{:08X}) {}",
                    hr.0 as u32,
                    hr.message()
                );
                log_err(&msg);
                last_err = Some(msg);
                break;
            }
            if returned == 0 {
                break;
            }
            let Some(ref inst) = objs[0] else {
                continue;
            };
            instance_count += 1;

            let mut relpath_var = VARIANT::default();
            let relpath_bstr = inst
                .Get(w!("__RELPATH"), 0, &mut relpath_var, None, None)
                .ok()
                .and_then(|_| BSTR::try_from(&relpath_var).ok())
                .filter(|b| !b.is_empty());

            let inst_path = match relpath_bstr {
                Some(p) => p,
                None => {
                    let mut path_var = VARIANT::default();
                    match inst.Get(w!("__PATH"), 0, &mut path_var, None, None) {
                        Ok(()) => match BSTR::try_from(&path_var) {
                            Ok(p) if !p.is_empty() => p,
                            Ok(_) => {
                                let msg = "WmiMonitorBrightnessMethods instance has empty __RELPATH and __PATH".to_string();
                                log_err(&msg);
                                last_err = Some(msg);
                                continue;
                            }
                            Err(e) => {
                                let msg = format!(
                                    "WmiMonitorBrightnessMethods __PATH BSTR conversion failed: {e}"
                                );
                                log_err(&msg);
                                last_err = Some(msg);
                                continue;
                            }
                        },
                        Err(e) => {
                            let msg =
                                format!("WmiMonitorBrightnessMethods Get(__PATH) failed: {e}");
                            log_err(&msg);
                            last_err = Some(msg);
                            continue;
                        }
                    }
                }
            };

            let in_params = match in_sig.SpawnInstance(0) {
                Ok(p) => p,
                Err(e) => {
                    let msg = format!("SpawnInstance(WmiSetBrightness) failed: {e}");
                    log_err(&msg);
                    last_err = Some(msg);
                    continue;
                }
            };

            // WMI COM Automation expects VT_I4 (i32) for uint32 Timeout; VT_UI4 (u32) yields WBEM_E_TYPE_MISMATCH.
            let timeout_var = VARIANT::from(0i32);
            let brightness_var = VARIANT::from(clamped);
            if let Err(e) = in_params.Put(w!("Timeout"), 0, &timeout_var, 0) {
                let msg = format!("Put(Timeout, VT_I4=0) failed: {e}");
                log_err(&msg);
                last_err = Some(msg);
                continue;
            }
            if let Err(e) = in_params.Put(w!("Brightness"), 0, &brightness_var, 0) {
                let msg = format!("Put(Brightness, VT_UI1={clamped}) failed: {e}");
                log_err(&msg);
                last_err = Some(msg);
                continue;
            }
            match services.ExecMethod(
                &inst_path,
                &BSTR::from("WmiSetBrightness"),
                Default::default(),
                None,
                &in_params,
                None,
                None,
            ) {
                Ok(()) => {
                    any_ok = true;
                }
                Err(e) => {
                    let msg = format!(
                        "ExecMethod(WmiSetBrightness) on '{inst_path}' failed: {e}"
                    );
                    log_err(&msg);
                    last_err = Some(msg);
                }
            }
        }

        if any_ok {
            Ok(true)
        } else if instance_count == 0 {
            if let Some(err) = last_err {
                Err(err)
            } else {
                Ok(false)
            }
        } else {
            Err(last_err.unwrap_or_else(|| {
                "WmiSetBrightness failed on all WmiMonitorBrightnessMethods instances".to_string()
            }))
        }
    }
}

#[cfg(windows)]
struct PhysicalMonitorsGuard(Vec<windows::Win32::Devices::Display::PHYSICAL_MONITOR>);

#[cfg(windows)]
impl Drop for PhysicalMonitorsGuard {
    fn drop(&mut self) {
        if !self.0.is_empty() {
            unsafe {
                let _ = windows::Win32::Devices::Display::DestroyPhysicalMonitors(&self.0);
            }
        }
    }
}

#[cfg(windows)]
#[derive(Debug, Clone)]
struct ActiveGdiMonitor {
    hmon_raw: isize,
    device_name: String,
    is_primary: bool,
    device_string: String,
    hardware_stem: Option<String>,
}

#[cfg(windows)]
#[derive(Debug, Clone)]
struct DdcTopologyCache {
    topology_signature: Vec<isize>,
    capable_hmons: Vec<isize>,
    device_ddc_info: std::collections::HashMap<String, Option<u8>>,
}

#[cfg(windows)]
static DDC_TOPOLOGY_CACHE: std::sync::OnceLock<std::sync::Mutex<Option<DdcTopologyCache>>> =
    std::sync::OnceLock::new();

#[cfg(windows)]
fn ddc_cache_lock() -> &'static std::sync::Mutex<Option<DdcTopologyCache>> {
    DDC_TOPOLOGY_CACHE.get_or_init(|| std::sync::Mutex::new(None))
}

#[cfg(windows)]
static BRIGHTNESS_BACKEND_CACHE: std::sync::OnceLock<
    std::sync::Mutex<Option<CachedBrightnessBackend>>,
> = std::sync::OnceLock::new();

#[cfg(windows)]
fn brightness_backend_cache_lock() -> &'static std::sync::Mutex<Option<CachedBrightnessBackend>> {
    BRIGHTNESS_BACKEND_CACHE.get_or_init(|| std::sync::Mutex::new(None))
}

#[cfg(windows)]
fn topology_signature_for_monitors(monitors: &[ActiveGdiMonitor]) -> Vec<isize> {
    let mut sig: Vec<isize> = monitors.iter().map(|m| m.hmon_raw).collect();
    sig.sort_unstable();
    sig
}

#[cfg(windows)]
fn update_cached_brightness_backend(
    topology_sig: Vec<isize>,
    backend: BrightnessBackendKind,
    percent: Option<u8>,
) {
    if let Ok(mut guard) = brightness_backend_cache_lock().lock() {
        *guard = Some(CachedBrightnessBackend {
            topology_signature: topology_sig,
            backend,
            last_percent: percent,
        });
    }
}

#[cfg(windows)]
fn enumerate_active_gdi_monitors() -> Vec<ActiveGdiMonitor> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplayMonitors, GetMonitorInfoW, DISPLAY_DEVICEW, HDC,
        HMONITOR, MONITORINFO, MONITORINFOEXW,
    };
    use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;

    const DISPLAY_DEVICE_ATTACHED_TO_DESKTOP: u32 = 0x0000_0001;

    unsafe extern "system" fn collect_monitor_cb(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        if !hmon.is_invalid() && lparam.0 != 0 {
            let list = &mut *(lparam.0 as *mut Vec<HMONITOR>);
            list.push(hmon);
        }
        BOOL(1)
    }

    let mut hmons: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect_monitor_cb),
            LPARAM(&mut hmons as *mut Vec<HMONITOR> as isize),
        );
    }

    let mut result = Vec::with_capacity(hmons.len());
    for hmon in hmons {
        let mut mi = MONITORINFOEXW::default();
        mi.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        let got_info = unsafe {
            GetMonitorInfoW(hmon, &mut mi as *mut MONITORINFOEXW as *mut MONITORINFO).as_bool()
        };
        if !got_info {
            continue;
        }
        let dev_len = mi
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(mi.szDevice.len());
        let device_name = String::from_utf16_lossy(&mi.szDevice[..dev_len]);
        let is_primary = (mi.monitorInfo.dwFlags & MONITORINFOF_PRIMARY) != 0;

        let dev_wide: Vec<u16> = device_name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut chosen_dd: Option<DISPLAY_DEVICEW> = None;
        for idx in 0..8u32 {
            let mut dd = DISPLAY_DEVICEW::default();
            dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let ok = unsafe {
                EnumDisplayDevicesW(PCWSTR(dev_wide.as_ptr()), idx, &mut dd, 0).as_bool()
            };
            if !ok {
                break;
            }
            let is_active = (dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) != 0;
            if chosen_dd.is_none() || is_active {
                chosen_dd = Some(dd);
                if is_active {
                    break;
                }
            }
        }

        let (device_string, hardware_stem) = if let Some(dd) = chosen_dd {
            let id_len = dd
                .DeviceID
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(dd.DeviceID.len());
            let dev_id = String::from_utf16_lossy(&dd.DeviceID[..id_len]);
            let str_len = dd
                .DeviceString
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(dd.DeviceString.len());
            let dev_str = String::from_utf16_lossy(&dd.DeviceString[..str_len])
                .trim()
                .to_string();
            (dev_str, extract_monitor_hardware_stem(&dev_id))
        } else {
            (String::new(), None)
        };

        result.push(ActiveGdiMonitor {
            hmon_raw: hmon.0 as isize,
            device_name,
            is_primary,
            device_string,
            hardware_stem,
        });
    }

    result
}

#[cfg(windows)]
fn physical_monitors_for_hmonitor(hmon_raw: isize) -> Option<PhysicalMonitorsGuard> {
    use windows::Win32::Devices::Display::{
        GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR, PHYSICAL_MONITOR,
    };
    use windows::Win32::Graphics::Gdi::HMONITOR;

    let hmon = HMONITOR(hmon_raw as *mut std::ffi::c_void);
    unsafe {
        let mut count: u32 = 0;
        if GetNumberOfPhysicalMonitorsFromHMONITOR(hmon, &mut count).is_err() || count == 0 {
            return None;
        }
        let mut monitors = vec![PHYSICAL_MONITOR::default(); count as usize];
        if GetPhysicalMonitorsFromHMONITOR(hmon, &mut monitors).is_ok() {
            Some(PhysicalMonitorsGuard(monitors))
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn probe_hmonitor_ddc_brightness(hmon_raw: isize) -> Option<u8> {
    use windows::Win32::Devices::Display::GetMonitorBrightness;

    let guard = physical_monitors_for_hmonitor(hmon_raw)?;
    for pm in &guard.0 {
        let mut min: u32 = 0;
        let mut cur: u32 = 0;
        let mut max: u32 = 0;
        let ok = unsafe { GetMonitorBrightness(pm.hPhysicalMonitor, &mut min, &mut cur, &mut max) };
        if ok != 0 && max > min {
            return Some(normalize_ddc_brightness(min, cur, max));
        }
    }
    None
}

#[cfg(windows)]
fn get_or_refresh_ddc_cache(monitors: &[ActiveGdiMonitor], force_refresh: bool) -> DdcTopologyCache {
    let mut current_sig: Vec<isize> = monitors.iter().map(|m| m.hmon_raw).collect();
    current_sig.sort_unstable();

    let Ok(mut guard) = ddc_cache_lock().lock() else {
        return DdcTopologyCache {
            topology_signature: current_sig,
            capable_hmons: Vec::new(),
            device_ddc_info: std::collections::HashMap::new(),
        };
    };

    if !force_refresh {
        if let Some(ref cached) = *guard {
            if !should_refresh_ddc_cache(&cached.topology_signature, &current_sig) {
                return cached.clone();
            }
        }
    }

    let mut probes = Vec::with_capacity(monitors.len());
    let mut device_ddc_info = std::collections::HashMap::with_capacity(monitors.len());
    for m in monitors {
        let reading = probe_hmonitor_ddc_brightness(m.hmon_raw);
        probes.push((m.hmon_raw, reading.is_some()));
        device_ddc_info.insert(m.device_name.clone(), reading);
    }

    let capable_hmons = filter_capable_ddc_monitors(&probes);
    let next = DdcTopologyCache {
        topology_signature: current_sig,
        capable_hmons,
        device_ddc_info,
    };
    *guard = Some(next.clone());
    next
}

#[cfg(windows)]
fn ddc_get_brightness() -> Option<u8> {
    let monitors = enumerate_active_gdi_monitors();
    let cache = get_or_refresh_ddc_cache(&monitors, false);
    if cache.capable_hmons.is_empty() {
        return None;
    }

    for &hmon_raw in &cache.capable_hmons {
        if let Some(pct) = probe_hmonitor_ddc_brightness(hmon_raw) {
            return Some(pct);
        }
    }
    None
}

#[cfg(windows)]
fn ddc_set_brightness_for_devices(percent: u8, target_devices: Option<&[String]>) -> bool {
    use windows::Win32::Devices::Display::{GetMonitorBrightness, SetMonitorBrightness};

    let monitors = enumerate_active_gdi_monitors();
    let cache = get_or_refresh_ddc_cache(&monitors, false);
    if cache.capable_hmons.is_empty() {
        return false;
    }

    let clamped = percent.min(100);
    let mut any_ok = false;
    let mut updated_devices = Vec::new();

    for m in &monitors {
        if !cache.capable_hmons.contains(&m.hmon_raw) {
            continue;
        }
        if let Some(devices) = target_devices {
            if !devices.iter().any(|d| d == &m.device_name) {
                continue;
            }
        }
        let Some(guard) = physical_monitors_for_hmonitor(m.hmon_raw) else {
            continue;
        };
        let mut device_ok = false;
        for pm in &guard.0 {
            let mut min: u32 = 0;
            let mut cur: u32 = 0;
            let mut max: u32 = 0;
            let got = unsafe {
                GetMonitorBrightness(pm.hPhysicalMonitor, &mut min, &mut cur, &mut max)
            };
            if got == 0 || max <= min {
                continue;
            }
            let target = denormalize_ddc_brightness(min, max, clamped);
            if unsafe { SetMonitorBrightness(pm.hPhysicalMonitor, target) } != 0 {
                any_ok = true;
                device_ok = true;
            }
        }
        if device_ok {
            updated_devices.push(m.device_name.clone());
        }
    }

    if !updated_devices.is_empty() {
        if let Ok(mut guard) = ddc_cache_lock().lock() {
            if let Some(ref mut cached) = *guard {
                for dev in updated_devices {
                    cached.device_ddc_info.insert(dev, Some(clamped));
                }
            }
        }
    }

    any_ok
}

/// Lists active Windows display monitors and classifies each by brightness control capability
/// (`"wmi"` for internal panels, `"ddc_ci"` for DDC/CI external displays, `"unsupported"` otherwise).
pub fn list_brightness_monitors(force_refresh: bool) -> Result<Vec<BrightnessMonitorDto>, String> {
    #[cfg(windows)]
    {
        let _com = ComApartmentGuard::init_mta();
        if force_refresh {
            if let Ok(mut guard) = brightness_backend_cache_lock().lock() {
                *guard = None;
            }
        }
        let gdi_monitors = enumerate_active_gdi_monitors();
        let ddc_cache = get_or_refresh_ddc_cache(&gdi_monitors, force_refresh);
        let (wmi_ids, wmi_brightness) = query_wmi_monitor_metadata();

        let mut used_wmi_indices = vec![false; wmi_brightness.len()];
        let mut out = Vec::with_capacity(gdi_monitors.len());

        for gdi in &gdi_monitors {
            let friendly_from_wmi = gdi.hardware_stem.as_ref().and_then(|stem| {
                wmi_ids.iter().find_map(|rec| {
                    if rec.stem.as_deref() == Some(stem.as_str()) {
                        rec.friendly_name.clone()
                    } else {
                        None
                    }
                })
            });

            let matched_wmi = gdi.hardware_stem.as_ref().and_then(|stem| {
                wmi_brightness.iter().enumerate().find_map(|(idx, rec)| {
                    if !used_wmi_indices[idx] && rec.stem.as_deref() == Some(stem.as_str()) {
                        Some((idx, rec))
                    } else {
                        None
                    }
                })
            });

            if let Some((idx, wmi_rec)) = matched_wmi {
                used_wmi_indices[idx] = true;
                let stem_label = gdi
                    .hardware_stem
                    .as_deref()
                    .or(wmi_rec.stem.as_deref())
                    .unwrap_or("Internal");
                let name = match friendly_from_wmi {
                    Some(ref friendly) if !friendly.trim().is_empty() => {
                        format!("{} ({stem_label})", friendly.trim())
                    }
                    _ => format!("Pantalla integrada ({stem_label})"),
                };
                out.push(BrightnessMonitorDto {
                    id: format!("wmi:{}", wmi_rec.instance_name),
                    name,
                    device_name: gdi.device_name.clone(),
                    is_primary: gdi.is_primary,
                    supported: true,
                    backend: "wmi".to_string(),
                    percent: Some(wmi_rec.current_brightness),
                });
            } else {
                let name = friendly_from_wmi
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| gdi.hardware_stem.clone())
                    .or_else(|| {
                        if gdi.device_string.trim().is_empty() {
                            None
                        } else {
                            Some(gdi.device_string.trim().to_string())
                        }
                    })
                    .unwrap_or_else(|| gdi.device_name.clone());

                let ddc_pct = ddc_cache
                    .device_ddc_info
                    .get(&gdi.device_name)
                    .copied()
                    .flatten();
                if let Some(pct) = ddc_pct {
                    out.push(BrightnessMonitorDto {
                        id: format!("ddc:{}", gdi.device_name),
                        name,
                        device_name: gdi.device_name.clone(),
                        is_primary: gdi.is_primary,
                        supported: true,
                        backend: "ddc_ci".to_string(),
                        percent: Some(pct),
                    });
                } else {
                    out.push(BrightnessMonitorDto {
                        id: format!("unsupported:{}", gdi.device_name),
                        name,
                        device_name: gdi.device_name.clone(),
                        is_primary: gdi.is_primary,
                        supported: false,
                        backend: "unsupported".to_string(),
                        percent: None,
                    });
                }
            }
        }

        out.sort_by(|a, b| {
            b.is_primary
                .cmp(&a.is_primary)
                .then_with(|| a.device_name.cmp(&b.device_name))
        });

        Ok(out)
    }

    #[cfg(not(windows))]
    {
        let _ = force_refresh;
        Ok(Vec::new())
    }
}

/// Reads current display brightness using the cached per-topology backend
/// (`wmi`, `ddc_ci`, or `unsupported`), re-probing automatically when monitor topology changes.
pub fn get_display_brightness() -> Result<DisplayBrightnessDto, String> {
    #[cfg(windows)]
    {
        let _com = ComApartmentGuard::init_mta();
        let monitors = enumerate_active_gdi_monitors();
        let topology_sig = topology_signature_for_monitors(&monitors);

        let mut cached_snapshot = brightness_backend_cache_lock()
            .lock()
            .ok()
            .and_then(|g| g.clone());

        let dto = resolve_cached_brightness_backend(
            &mut cached_snapshot,
            &topology_sig,
            false,
            wmi_get_brightness,
            ddc_get_brightness,
        );

        if let Ok(mut guard) = brightness_backend_cache_lock().lock() {
            *guard = cached_snapshot;
        }

        Ok(dto)
    }

    #[cfg(not(windows))]
    {
        Ok(DisplayBrightnessDto {
            percent: 0,
            supported: false,
            backend: "unsupported".to_string(),
        })
    }
}

/// Sets display brightness (`0..=100`) for all compatible monitors (`target_ids == None`) or
/// only the selected supported monitor IDs.
pub fn set_display_brightness_targets(
    percent: u8,
    target_ids: Option<&[String]>,
) -> Result<DisplayBrightnessDto, String> {
    let clamped = percent.min(100);

    #[cfg(windows)]
    {
        let _com = ComApartmentGuard::init_mta();
        let monitors = list_brightness_monitors(false)?;
        let (run_wmi, ddc_device_names) = resolve_brightness_targets(&monitors, target_ids);

        if !run_wmi && ddc_device_names.is_empty() {
            return Ok(DisplayBrightnessDto {
                percent: clamped,
                supported: false,
                backend: "unsupported".to_string(),
            });
        }

        let wmi_res = if run_wmi {
            wmi_set_brightness(clamped)
        } else {
            Ok(false)
        };
        let ddc_ok = if !ddc_device_names.is_empty() {
            ddc_set_brightness_for_devices(clamped, Some(&ddc_device_names))
        } else {
            false
        };

        let topology_sig = topology_signature_for_monitors(&enumerate_active_gdi_monitors());
        match wmi_res {
            Ok(true) => {
                update_cached_brightness_backend(
                    topology_sig,
                    BrightnessBackendKind::Wmi,
                    Some(clamped),
                );
                Ok(DisplayBrightnessDto {
                    percent: clamped,
                    supported: true,
                    backend: "wmi".to_string(),
                })
            }
            Ok(false) => {
                if ddc_ok {
                    update_cached_brightness_backend(
                        topology_sig,
                        BrightnessBackendKind::DdcCi,
                        Some(clamped),
                    );
                    Ok(DisplayBrightnessDto {
                        percent: clamped,
                        supported: true,
                        backend: "ddc_ci".to_string(),
                    })
                } else {
                    Ok(DisplayBrightnessDto {
                        percent: clamped,
                        supported: false,
                        backend: "unsupported".to_string(),
                    })
                }
            }
            Err(e) => {
                if ddc_ok {
                    update_cached_brightness_backend(
                        topology_sig,
                        BrightnessBackendKind::DdcCi,
                        Some(clamped),
                    );
                    Ok(DisplayBrightnessDto {
                        percent: clamped,
                        supported: true,
                        backend: "ddc_ci".to_string(),
                    })
                } else {
                    Err(e)
                }
            }
        }
    }

    #[cfg(not(windows))]
    {
        let _ = (clamped, target_ids);
        Ok(DisplayBrightnessDto {
            percent: 0,
            supported: false,
            backend: "unsupported".to_string(),
        })
    }
}

/// Sets display brightness (`0..=100`) using WMI (`WmiMonitorBrightnessMethods`) and DDC/CI.
pub fn set_display_brightness(percent: u8) -> Result<DisplayBrightnessDto, String> {
    set_display_brightness_targets(percent, None)
}
