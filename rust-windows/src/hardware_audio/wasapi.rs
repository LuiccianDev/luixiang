use super::*;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const PID_EXE_CACHE_TTL: Duration = Duration::from_secs(30);

/// Short-lived PID-to-executable-name cache to avoid opening Win32 process handles every poll.
#[derive(Debug, Clone)]
pub struct PidExeCache {
    entries: HashMap<u32, (String, Instant)>,
    ttl: Duration,
}

impl Default for PidExeCache {
    fn default() -> Self {
        Self::new(PID_EXE_CACHE_TTL)
    }
}

impl PidExeCache {
    pub fn new(ttl: Duration) -> Self {
        Self {
            entries: HashMap::new(),
            ttl,
        }
    }

    pub fn get_or_resolve<F>(&mut self, pid: u32, now: Instant, resolver: F) -> String
    where
        F: FnOnce(u32) -> Option<String>,
    {
        if let Some((cached, inserted_at)) = self.entries.get(&pid) {
            if now.saturating_duration_since(*inserted_at) < self.ttl {
                return cached.clone();
            }
        }

        if self.entries.len() > 128 {
            self.prune_expired(now);
        }

        let resolved = resolver(pid).unwrap_or_else(|| format!("PID {pid}"));
        self.entries.insert(pid, (resolved.clone(), now));
        resolved
    }

    pub fn prune_expired(&mut self, now: Instant) {
        let ttl = self.ttl;
        self.entries
            .retain(|_, (_, inserted_at)| now.saturating_duration_since(*inserted_at) < ttl);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Persistent WASAPI session poller that lives on a single MTA worker thread and reuses
/// its COM `IMMDeviceEnumerator` and PID-to-executable cache across polls.
pub struct WasapiSessionPoller {
    #[cfg(windows)]
    enumerator: Option<windows::Win32::Media::Audio::IMMDeviceEnumerator>,
    pid_cache: PidExeCache,
}

impl Default for WasapiSessionPoller {
    fn default() -> Self {
        Self::new()
    }
}

impl WasapiSessionPoller {
    pub fn new() -> Self {
        Self {
            #[cfg(windows)]
            enumerator: None,
            pid_cache: PidExeCache::default(),
        }
    }

    /// Lists WASAPI sessions and returns `(sessions, has_active_app_session)` while reusing
    /// the COM `IMMDeviceEnumerator` and PID executable cache.
    pub fn list_sessions_with_activity(&mut self) -> Result<(Vec<WasapiSessionDto>, bool), String> {
        #[cfg(windows)]
        {
            use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
            use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

            let _com = ComApartmentGuard::init_mta();
            if self.enumerator.is_none() {
                let enumerator: IMMDeviceEnumerator =
                    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                        .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;
                self.enumerator = Some(enumerator);
            }

            let enumerator = self
                .enumerator
                .as_ref()
                .ok_or_else(|| "MMDeviceEnumerator unavailable".to_string())?;

            let res = list_wasapi_sessions_with_enumerator(enumerator, &mut self.pid_cache);
            if res.is_err() {
                // Drop cached COM enumerator so the next poll self-heals (e.g. audio service restart).
                self.enumerator = None;
            }
            res
        }

        #[cfg(not(windows))]
        {
            Ok((Vec::new(), false))
        }
    }

    pub fn list_sessions(&mut self) -> Result<Vec<WasapiSessionDto>, String> {
        self.list_sessions_with_activity().map(|(sessions, _)| sessions)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WasapiSessionDto {
    pub id: String,
    pub pid: u32,
    pub name: String,
    pub channel: String, // "output" | "input"
    pub volume: u8,
    pub muted: bool,
    pub accent: String,
    pub glyph: String, // "music" | "call" | "browser" | "podcast" | "mic"
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawWasapiAppSession {
    pub pid: u32,
    pub exe_lower: String,
    pub display_name: String,
    pub accent: String,
    pub glyph: String,
    pub volume: u8,
    pub muted: bool,
    pub is_active: bool,
}

/// Aggregates multiple WASAPI render sessions sharing an executable stem into one mixer row.
pub fn aggregate_wasapi_app_sessions(raw: Vec<RawWasapiAppSession>) -> Vec<WasapiSessionDto> {
    use std::collections::HashMap;

    let mut grouped: HashMap<String, Vec<RawWasapiAppSession>> = HashMap::new();
    for entry in raw {
        grouped.entry(entry.exe_lower.clone()).or_default().push(entry);
    }

    let mut aggregated: Vec<(bool, WasapiSessionDto)> = grouped
        .into_iter()
        .map(|(exe_lower, sessions)| {
            let any_active = sessions.iter().any(|s| s.is_active);
            let rep = sessions
                .iter()
                .find(|s| s.is_active)
                .unwrap_or(&sessions[0]);
            let volume = if any_active {
                sessions
                    .iter()
                    .filter(|s| s.is_active)
                    .map(|s| s.volume)
                    .max()
                    .unwrap_or(0)
            } else {
                sessions.iter().map(|s| s.volume).max().unwrap_or(0)
            };
            let muted = sessions.iter().all(|s| s.muted);

            (
                any_active,
                WasapiSessionDto {
                    id: format!("app:{exe_lower}"),
                    pid: rep.pid,
                    name: rep.display_name.clone(),
                    channel: "output".to_string(),
                    volume: volume.min(100),
                    muted,
                    accent: rep.accent.clone(),
                    glyph: rep.glyph.clone(),
                },
            )
        })
        .collect();

    aggregated.sort_by(|(a_active, a), (b_active, b)| {
        b_active
            .cmp(a_active)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    aggregated.into_iter().map(|(_, dto)| dto).collect()
}


#[cfg(windows)]
fn with_wasapi_endpoint<T, F>(
    data_flow: windows::Win32::Media::Audio::EDataFlow,
    f: F,
) -> Result<T, String>
where
    F: FnOnce(
        &windows::Win32::Media::Audio::IMMDeviceEnumerator,
        &windows::Win32::Media::Audio::IMMDevice,
    ) -> Result<T, String>,
{
    use windows::Win32::Media::Audio::{eConsole, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

    let _com = ComApartmentGuard::init_mta();
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(data_flow, eConsole)
            .map_err(|e| format!("GetDefaultAudioEndpoint failed: {e}"))?;
        f(&enumerator, &device)
    }
}

#[cfg(windows)]
fn read_device_id(device: &windows::Win32::Media::Audio::IMMDevice) -> Option<String> {
    unsafe {
        let pwstr = device.GetId().ok()?;
        let id = pwstr.to_string().ok();
        windows::Win32::System::Com::CoTaskMemFree(Some(pwstr.as_ptr() as *const _));
        id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }
}

#[cfg(windows)]
fn read_device_friendly_name(device: &windows::Win32::Media::Audio::IMMDevice) -> String {
    use windows::core::BSTR;
    use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
    use windows::Win32::System::Com::STGM_READ;

    unsafe {
        if let Ok(store) = device.OpenPropertyStore(STGM_READ) {
            if let Ok(prop_var) = store.GetValue(&PKEY_Device_FriendlyName) {
                if let Ok(bstr) = BSTR::try_from(&prop_var) {
                    let name = bstr.to_string().trim().to_string();
                    if !name.is_empty() {
                        return name;
                    }
                }
            }
        }
    }
    "Microphone".to_string()
}

#[cfg(windows)]
fn apply_endpoint_volume(
    device: &windows::Win32::Media::Audio::IMMDevice,
    volume: Option<u8>,
    muted: Option<bool>,
    label: &str,
) -> Result<(), String> {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::System::Com::CLSCTX_ALL;

    unsafe {
        let endpoint_vol = device
            .Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate {label} IAudioEndpointVolume failed: {e}"))?;
        if let Some(v) = volume {
            let scalar = (v.min(100) as f32) / 100.0;
            endpoint_vol
                .SetMasterVolumeLevelScalar(scalar, std::ptr::null())
                .map_err(|e| format!("{label} SetMasterVolumeLevelScalar failed: {e}"))?;
        }
        if let Some(m) = muted {
            endpoint_vol
                .SetMute(m, std::ptr::null())
                .map_err(|e| format!("{label} SetMute failed: {e}"))?;
        }
        Ok(())
    }
}

#[cfg(windows)]
static SHARED_PID_EXE_CACHE: std::sync::OnceLock<std::sync::Mutex<PidExeCache>> =
    std::sync::OnceLock::new();

#[cfg(windows)]
fn shared_pid_cache() -> &'static std::sync::Mutex<PidExeCache> {
    SHARED_PID_EXE_CACHE.get_or_init(|| std::sync::Mutex::new(PidExeCache::default()))
}

#[cfg(windows)]
fn list_wasapi_sessions_with_enumerator(
    enumerator: &windows::Win32::Media::Audio::IMMDeviceEnumerator,
    pid_cache: &mut PidExeCache,
) -> Result<(Vec<WasapiSessionDto>, bool), String> {
    use windows::core::Interface;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eCapture, eConsole, eRender, AudioSessionStateActive, AudioSessionStateExpired,
        AudioSessionStateInactive, IAudioSessionControl2, IAudioSessionManager2,
        ISimpleAudioVolume, DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::CLSCTX_ALL;

    let now = Instant::now();
    unsafe {
        let mut out = Vec::new();
        let mut has_active_app_session = false;

        let render_device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok();
        if let Some(ref device) = render_device {
            if let Ok(endpoint_vol) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                let level = endpoint_vol.GetMasterVolumeLevelScalar().unwrap_or(1.0);
                let muted = endpoint_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                out.push(WasapiSessionDto {
                    id: "master".to_string(),
                    pid: 0,
                    name: "Master Output".to_string(),
                    channel: "output".to_string(),
                    volume: (level * 100.0).round().clamp(0.0, 100.0) as u8,
                    muted,
                    accent: "#38BDF8".to_string(),
                    glyph: "podcast".to_string(),
                });
            }
        }

        let mut default_mic_id: Option<String> = None;
        if let Ok(mic_device) = enumerator.GetDefaultAudioEndpoint(eCapture, eConsole) {
            default_mic_id = read_device_id(&mic_device);
            if let Ok(mic_vol) = mic_device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                let level = mic_vol.GetMasterVolumeLevelScalar().unwrap_or(1.0);
                let muted = mic_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                out.push(WasapiSessionDto {
                    id: "mic".to_string(),
                    pid: 0,
                    name: read_device_friendly_name(&mic_device),
                    channel: "input".to_string(),
                    volume: (level * 100.0).round().clamp(0.0, 100.0) as u8,
                    muted,
                    accent: "#34D399".to_string(),
                    glyph: "mic".to_string(),
                });
            }
        }

        if let Ok(collection) = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) {
            let mic_count = collection.GetCount().unwrap_or(0);
            let mut extra_mics = Vec::new();
            for idx in 0..mic_count {
                let Ok(ep) = collection.Item(idx) else {
                    continue;
                };
                let Some(dev_id) = read_device_id(&ep) else {
                    continue;
                };
                if default_mic_id.as_deref() == Some(dev_id.as_str()) {
                    continue;
                }
                let Ok(mic_vol) = ep.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else {
                    continue;
                };
                let level = mic_vol.GetMasterVolumeLevelScalar().unwrap_or(1.0);
                let muted = mic_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                extra_mics.push(WasapiSessionDto {
                    id: format!("mic-dev:{dev_id}"),
                    pid: 0,
                    name: read_device_friendly_name(&ep),
                    channel: "input".to_string(),
                    volume: (level * 100.0).round().clamp(0.0, 100.0) as u8,
                    muted,
                    accent: "#34D399".to_string(),
                    glyph: "mic".to_string(),
                });
            }
            extra_mics.sort_by(|a, b| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
                    .then_with(|| a.id.cmp(&b.id))
            });
            out.extend(extra_mics);
        }

        if let Some(device) = render_device {
            let mgr: IAudioSessionManager2 = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate IAudioSessionManager2 failed: {e}"))?;
            let session_enum = mgr
                .GetSessionEnumerator()
                .map_err(|e| format!("GetSessionEnumerator failed: {e}"))?;
            let count = session_enum.GetCount().unwrap_or(0);
            let mut raw_sessions = Vec::new();

            for idx in 0..count {
                let Ok(ctrl) = session_enum.GetSession(idx) else {
                    continue;
                };
                let state = ctrl.GetState().unwrap_or(AudioSessionStateInactive);
                if state == AudioSessionStateExpired {
                    continue;
                }
                let is_active = state == AudioSessionStateActive;
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let pid = ctrl2.GetProcessId().unwrap_or(0);
                if pid == 0 {
                    continue;
                }
                if is_active {
                    has_active_app_session = true;
                }
                let Ok(simple_vol) = ctrl.cast::<ISimpleAudioVolume>() else {
                    continue;
                };
                let vol = simple_vol.GetMasterVolume().unwrap_or(1.0);
                let muted = simple_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);

                let exe_name = pid_cache.get_or_resolve(pid, now, resolve_process_exe_name);
                let exe_lower = exe_name.trim().to_ascii_lowercase();
                let (friendly, accent, glyph) = classify_audio_session_app(&exe_name);
                let display_name = if friendly == "Audio App" {
                    exe_name
                } else {
                    friendly.to_string()
                };

                raw_sessions.push(RawWasapiAppSession {
                    pid,
                    exe_lower,
                    display_name,
                    accent: accent.to_string(),
                    glyph: glyph.to_string(),
                    volume: (vol * 100.0).round().clamp(0.0, 100.0) as u8,
                    muted,
                    is_active,
                });
            }

            out.extend(aggregate_wasapi_app_sessions(raw_sessions));
        }

        Ok((out, has_active_app_session))
    }
}

/// Lists active WASAPI master endpoint, active capture endpoints with friendly names, and aggregated per-app render sessions.
pub fn list_wasapi_sessions() -> Result<Vec<WasapiSessionDto>, String> {
    #[cfg(windows)]
    {
        use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator};
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

        let _com = ComApartmentGuard::init_mta();
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;

        let mut guard = shared_pid_cache()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        list_wasapi_sessions_with_enumerator(&enumerator, &mut guard).map(|(sessions, _)| sessions)
    }

    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

/// Adjusts volume (0..100) and/or mute for `"master"`, `"mic"`, `"mic-dev:<id>"`, `"app:<exe_lower>"`, or `"pid-<pid>"`.
pub fn set_wasapi_session_audio(
    session_id: &str,
    volume: Option<u8>,
    muted: Option<bool>,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::core::{Interface, PCWSTR};
        use windows::Win32::Media::Audio::{
            eCapture, eRender, AudioSessionStateExpired, IAudioSessionControl2,
            IAudioSessionManager2, IMMDeviceEnumerator, IMMEndpoint, ISimpleAudioVolume,
            MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

        if session_id == "mic" {
            return with_wasapi_endpoint(eCapture, |_enumerator, device| {
                apply_endpoint_volume(device, volume, muted, "Mic")
            });
        }

        if let Some(dev_id) = session_id.strip_prefix("mic-dev:") {
            let trimmed = dev_id.trim();
            if trimmed.is_empty() {
                return Err("Empty capture device id".to_string());
            }
            let _com = ComApartmentGuard::init_mta();
            return unsafe {
                let enumerator: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                        .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;
                let wide: Vec<u16> = trimmed.encode_utf16().chain(std::iter::once(0)).collect();
                let device = enumerator
                    .GetDevice(PCWSTR(wide.as_ptr()))
                    .map_err(|e| format!("GetDevice({trimmed}) failed: {e}"))?;
                if let Ok(ep) = device.cast::<IMMEndpoint>() {
                    if ep.GetDataFlow().ok() != Some(eCapture) {
                        return Err("Target audio endpoint is not a capture device".to_string());
                    }
                }
                apply_endpoint_volume(&device, volume, muted, "Capture device")
            };
        }

        with_wasapi_endpoint(eRender, |_enumerator, device| unsafe {
            if session_id == "master" {
                return apply_endpoint_volume(device, volume, muted, "Master");
            }

            let target_exe_lower = session_id
                .strip_prefix("app:")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty());
            let target_pid = session_id
                .strip_prefix("pid-")
                .and_then(|s| s.parse::<u32>().ok());

            if target_exe_lower.is_none() && target_pid.is_none() {
                return Err(format!("Invalid WASAPI session id: {session_id}"));
            }

            let mgr: IAudioSessionManager2 = device
                .Activate(CLSCTX_ALL, None)
                .map_err(|e| format!("Activate IAudioSessionManager2 failed: {e}"))?;
            let session_enum = mgr
                .GetSessionEnumerator()
                .map_err(|e| format!("GetSessionEnumerator failed: {e}"))?;
            let count = session_enum.GetCount().unwrap_or(0);

            for idx in 0..count {
                let Ok(ctrl) = session_enum.GetSession(idx) else {
                    continue;
                };
                if ctrl.GetState().ok() == Some(AudioSessionStateExpired) {
                    continue;
                }
                let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                    continue;
                };
                let pid = ctrl2.GetProcessId().unwrap_or(0);
                if pid == 0 {
                    continue;
                }
                let matches = if let Some(ref wanted_exe) = target_exe_lower {
                    let exe_lower = resolve_process_exe_name(pid)
                        .unwrap_or_else(|| format!("PID {pid}"))
                        .trim()
                        .to_ascii_lowercase();
                    exe_lower == *wanted_exe
                } else if let Some(wanted_pid) = target_pid {
                    pid == wanted_pid
                } else {
                    false
                };
                if !matches {
                    continue;
                }

                let simple_vol = ctrl
                    .cast::<ISimpleAudioVolume>()
                    .map_err(|e| format!("ISimpleAudioVolume cast failed: {e}"))?;
                if let Some(v) = volume {
                    let scalar = (v.min(100) as f32) / 100.0;
                    simple_vol
                        .SetMasterVolume(scalar, std::ptr::null())
                        .map_err(|e| format!("SetMasterVolume failed: {e}"))?;
                }
                if let Some(m) = muted {
                    simple_vol
                        .SetMute(m, std::ptr::null())
                        .map_err(|e| format!("SetMute failed: {e}"))?;
                }
            }
            Ok(())
        })
    }

    #[cfg(not(windows))]
    {
        let _ = (session_id, volume, muted);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioOutputDeviceDto {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// Resolves a user-supplied output device selector (endpoint ID, exact case-insensitive friendly name,
/// or unique substring) against active Windows render endpoints.
pub fn match_audio_output_device<'a>(
    devices: &'a [AudioOutputDeviceDto],
    query: &str,
) -> Option<&'a AudioOutputDeviceDto> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact_id) = devices.iter().find(|d| d.id == trimmed) {
        return Some(exact_id);
    }
    if let Some(exact_name) = devices
        .iter()
        .find(|d| d.name.eq_ignore_ascii_case(trimmed))
    {
        return Some(exact_name);
    }
    let lower = trimmed.to_ascii_lowercase();
    let partial: Vec<&AudioOutputDeviceDto> = devices
        .iter()
        .filter(|d| d.name.to_ascii_lowercase().contains(&lower))
        .collect();
    if partial.len() == 1 {
        Some(partial[0])
    } else {
        None
    }
}

/// Enumerates active Windows audio render endpoints (`eRender`, `DEVICE_STATE_ACTIVE`)
/// and returns `(default_device_name, devices)`.
pub fn list_audio_output_devices() -> Result<(Option<String>, Vec<AudioOutputDeviceDto>), String> {
    #[cfg(windows)]
    {
        use windows::Win32::Media::Audio::{
            eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

        let _com = ComApartmentGuard::init_mta();
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;

            let default_id = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .ok()
                .and_then(|dev| read_device_id(&dev));

            let collection = enumerator
                .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
                .map_err(|e| format!("EnumAudioEndpoints(eRender) failed: {e}"))?;
            let count = collection.GetCount().unwrap_or(0);
            let mut devices = Vec::with_capacity(count as usize);
            let mut default_name: Option<String> = None;

            for idx in 0..count {
                let Ok(ep) = collection.Item(idx) else {
                    continue;
                };
                let Some(id) = read_device_id(&ep) else {
                    continue;
                };
                let raw_name = read_device_friendly_name(&ep);
                let name = if raw_name == "Microphone" {
                    format!("Audio Output {}", idx + 1)
                } else {
                    raw_name
                };
                let is_default = default_id.as_deref() == Some(id.as_str());
                if is_default {
                    default_name = Some(name.clone());
                }
                devices.push(AudioOutputDeviceDto {
                    id,
                    name,
                    is_default,
                });
            }

            devices.sort_by(|a, b| {
                b.is_default
                    .cmp(&a.is_default)
                    .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
                    .then_with(|| a.id.cmp(&b.id))
            });

            if default_name.is_none() {
                default_name = devices.first().map(|d| d.name.clone());
            }

            Ok((default_name, devices))
        }
    }

    #[cfg(not(windows))]
    {
        Ok((None, Vec::new()))
    }
}

/// Switches the active Windows default playback device across `eConsole`, `eMultimedia`, and
/// `eCommunications` roles via COM `IPolicyConfig::SetDefaultEndpoint`, returning the resolved friendly name.
pub fn set_default_audio_output_device(device_query: &str) -> Result<String, String> {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use windows::core::{GUID, HRESULT, IUnknown, Interface, PCWSTR};
        use windows::Win32::Media::Audio::{eCommunications, eConsole, eMultimedia, ERole};
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

        const CLSID_POLICY_CONFIG_CLIENT: GUID =
            GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        const IID_POLICY_CONFIG: GUID =
            GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

        #[repr(C)]
        struct IPolicyConfigVtbl {
            // IUnknown (slots 0..=2)
            _query_interface: *const c_void,
            _add_ref: *const c_void,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            // IPolicyConfig (slots 3..=12)
            _get_mix_format: *const c_void,
            _get_device_format: *const c_void,
            _reset_device_format: *const c_void,
            _set_device_format: *const c_void,
            _get_processing_period: *const c_void,
            _set_processing_period: *const c_void,
            _get_share_mode: *const c_void,
            _set_share_mode: *const c_void,
            _get_property_value: *const c_void,
            _set_property_value: *const c_void,
            // Slot 13: SetDefaultEndpoint(PCWSTR wszDeviceId, ERole eRole)
            set_default_endpoint:
                unsafe extern "system" fn(*mut c_void, PCWSTR, ERole) -> HRESULT,
        }

        let (_, devices) = list_audio_output_devices()?;
        let target = match_audio_output_device(&devices, device_query)
            .ok_or_else(|| format!("Audio output device not found: {}", device_query.trim()))?
            .clone();

        let _com = ComApartmentGuard::init_mta();
        let wide_id: Vec<u16> = target
            .id
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        unsafe {
            let unknown: IUnknown = CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
                .map_err(|e| format!("CoCreateInstance(PolicyConfigClient) failed: {e}"))?;
            let mut raw_policy: *mut c_void = std::ptr::null_mut();
            let qi_hr = unknown.query(&IID_POLICY_CONFIG, &mut raw_policy);
            if qi_hr.is_err() || raw_policy.is_null() {
                return Err(format!("QueryInterface(IPolicyConfig) failed: {qi_hr:?}"));
            }

            let vtbl = *(raw_policy as *const *const IPolicyConfigVtbl);
            let mut last_err: Option<String> = None;
            for role in [eConsole, eMultimedia, eCommunications] {
                let hr = ((*vtbl).set_default_endpoint)(
                    raw_policy,
                    PCWSTR(wide_id.as_ptr()),
                    role,
                );
                if hr.is_err() {
                    last_err = Some(format!("SetDefaultEndpoint({role:?}) failed: {hr:?}"));
                }
            }
            ((*vtbl).release)(raw_policy);

            if let Some(err) = last_err {
                return Err(err);
            }
        }

        Ok(target.name)
    }

    #[cfg(not(windows))]
    {
        let trimmed = device_query.trim();
        if trimmed.is_empty() {
            return Err("Missing outputDevice".to_string());
        }
        Ok(trimmed.to_string())
    }
}

