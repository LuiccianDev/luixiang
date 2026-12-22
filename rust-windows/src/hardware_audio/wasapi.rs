use super::*;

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
        grouped
            .entry(entry.exe_lower.clone())
            .or_default()
            .push(entry);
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
            .then_with(|| {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            })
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

/// Lists active WASAPI master endpoint, active capture endpoints with friendly names, and aggregated per-app render sessions.
pub fn list_wasapi_sessions() -> Result<Vec<WasapiSessionDto>, String> {
    #[cfg(windows)]
    {
        use windows::core::Interface;
        use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
        use windows::Win32::Media::Audio::{
            eCapture, eConsole, eRender, AudioSessionStateActive, AudioSessionStateExpired,
            AudioSessionStateInactive, IAudioSessionControl2, IAudioSessionManager2,
            IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        };
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

        let _com = ComApartmentGuard::init_mta();
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|e| format!("MMDeviceEnumerator failed: {e}"))?;
            let mut out = Vec::new();

            let render_device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok();
            if let Some(ref device) = render_device {
                if let Ok(endpoint_vol) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
                {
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
                    let Ok(simple_vol) = ctrl.cast::<ISimpleAudioVolume>() else {
                        continue;
                    };
                    let vol = simple_vol.GetMasterVolume().unwrap_or(1.0);
                    let muted = simple_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);

                    let exe_name =
                        resolve_process_exe_name(pid).unwrap_or_else(|| format!("PID {pid}"));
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

            Ok(out)
        }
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
