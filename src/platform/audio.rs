use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AudioSnapshot {
    pub available: bool,
    pub muted: bool,
    pub volume_percent: u8,
}

pub struct AudioController {
    enumerator: IMMDeviceEnumerator,
}

impl AudioController {
    pub fn init() -> Option<Self> {
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok()?;
        let ctrl = Self { enumerator };
        if ctrl.default_endpoint().is_some() {
            Some(ctrl)
        } else {
            None
        }
    }

    // Resolve the default render endpoint per call so audio device switches stay tracked.
    fn default_endpoint(&self) -> Option<IAudioEndpointVolume> {
        unsafe {
            let device = self
                .enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .ok()?;
            device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()
        }
    }

    pub fn snapshot(&self) -> AudioSnapshot {
        let Some(endpoint) = self.default_endpoint() else {
            return AudioSnapshot::default();
        };
        let muted = unsafe { endpoint.GetMute() }
            .map(|b| b.as_bool())
            .unwrap_or(false);
        let volume_percent = unsafe { endpoint.GetMasterVolumeLevelScalar() }
            .map(|s| (s.clamp(0.0, 1.0) * 100.0).round() as u8)
            .unwrap_or(0);
        AudioSnapshot {
            available: true,
            muted,
            volume_percent,
        }
    }

    pub fn set_mute(&self, muted: bool) -> bool {
        let Some(endpoint) = self.default_endpoint() else {
            return false;
        };
        unsafe { endpoint.SetMute(muted, std::ptr::null()) }.is_ok()
    }

    pub fn toggle_mute(&self) -> Option<AudioSnapshot> {
        let endpoint = self.default_endpoint()?;
        let current = unsafe { endpoint.GetMute() }.ok()?.as_bool();
        unsafe { endpoint.SetMute(!current, std::ptr::null()) }.ok()?;
        Some(self.snapshot())
    }

    pub fn step_volume(&self, delta_pct: i8) -> Option<AudioSnapshot> {
        let endpoint = self.default_endpoint()?;
        let current = unsafe { endpoint.GetMasterVolumeLevelScalar() }.ok()?;
        let next = (current + (delta_pct as f32) / 100.0).clamp(0.0, 1.0);
        unsafe { endpoint.SetMasterVolumeLevelScalar(next, std::ptr::null()) }.ok()?;
        Some(self.snapshot())
    }
}
