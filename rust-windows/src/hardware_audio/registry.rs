use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceEnclosureKind {
    InternalLaptop,
    ExternalPeripheral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaHardwareDevice {
    pub device_id: String,
    pub label: String,
    pub enclosure: DeviceEnclosureKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareRegistry {
    pub microphones: Vec<MediaHardwareDevice>,
    pub cameras: Vec<MediaHardwareDevice>,
    pub selected_mic_id: String,
    pub selected_camera_id: String,
    pub camera_auto_frame: bool,
    pub camera_mirrored: bool,
    pub voice_command_listening: bool,
    /// Strictly opt-in experimental Windows Hello biometric security (`UserConsentVerifier`).
    pub windows_hello_enabled: bool,
    pub windows_hello_verified: bool,
}

impl Default for HardwareRegistry {
    fn default() -> Self {
        Self {
            microphones: vec![
                MediaHardwareDevice {
                    device_id: "mic-internal-array".to_string(),
                    label: "Realtek Array Microphone (Integrado)".to_string(),
                    enclosure: DeviceEnclosureKind::InternalLaptop,
                },
                MediaHardwareDevice {
                    device_id: "mic-external-usb".to_string(),
                    label: "Shure MV7 USB Podcast Microphone (Externo)".to_string(),
                    enclosure: DeviceEnclosureKind::ExternalPeripheral,
                },
            ],
            cameras: vec![
                MediaHardwareDevice {
                    device_id: "cam-internal-ir".to_string(),
                    label: "Integrated FHD IR Webcam (Integrada)".to_string(),
                    enclosure: DeviceEnclosureKind::InternalLaptop,
                },
                MediaHardwareDevice {
                    device_id: "cam-external-4k".to_string(),
                    label: "Elgato Facecam Pro 4K60 (Externa)".to_string(),
                    enclosure: DeviceEnclosureKind::ExternalPeripheral,
                },
            ],
            selected_mic_id: "mic-internal-array".to_string(),
            selected_camera_id: "cam-internal-ir".to_string(),
            camera_auto_frame: true,
            camera_mirrored: true,
            voice_command_listening: false,
            windows_hello_enabled: false,
            windows_hello_verified: false,
        }
    }
}

/// Bilingual voice phrase matcher for opening the Face Camera ("abrir cámara", "abre la cámara", "open camera").
pub fn matches_open_camera_command(transcript: &str) -> bool {
    let cleaned = transcript
        .trim()
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u");

    const PATTERNS: [&str; 9] = [
        "abrir camara",
        "abre la camara",
        "abre camara",
        "activar camara",
        "enciende la camara",
        "mostrar camara",
        "open camera",
        "turn on camera",
        "start camera",
    ];

    PATTERNS.iter().any(|p| cleaned.contains(p))
}

/// Real-time BPM beat phase and 5-lobe spectrum synchronization for active GSMTC / WASAPI playback.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MusicRhythmState {
    pub track_title: String,
    pub track_artist: String,
    pub bpm: f32,
    pub is_playing: bool,
    pub beat_phase: f32,
    pub beat_pulse: f32,
    pub lobe_spectrum: [f32; 5],
}

impl Default for MusicRhythmState {
    fn default() -> Self {
        Self {
            track_title: "Midnight Horizon".to_string(),
            track_artist: "Luixiang Synth".to_string(),
            bpm: 122.0,
            is_playing: true,
            beat_phase: 0.0,
            beat_pulse: 0.0,
            lobe_spectrum: [0.35, 0.55, 0.72, 0.50, 0.32],
        }
    }
}

impl MusicRhythmState {
    pub fn advance(&mut self, dt_seconds: f32) {
        if !self.is_playing {
            self.beat_pulse *= 0.85;
            for v in &mut self.lobe_spectrum {
                *v *= 0.88;
            }
            return;
        }

        let beats_per_sec = (self.bpm.max(60.0) / 60.0).min(3.5);
        self.beat_phase = (self.beat_phase + dt_seconds * beats_per_sec).fract();
        let wave = (self.beat_phase * TAU).cos() * 0.5 + 0.5;
        self.beat_pulse = wave.powf(2.2);

        for (i, lobe) in self.lobe_spectrum.iter_mut().enumerate() {
            let phase_offset = (i as f32) * 0.62;
            let harmonic = ((self.beat_phase * TAU) + phase_offset).sin() * 0.5 + 0.5;
            *lobe = (0.28 + self.beat_pulse * 0.45 + harmonic * 0.27).clamp(0.0, 1.0);
        }
    }
}
