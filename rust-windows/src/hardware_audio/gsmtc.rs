use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GsmtcNowPlayingDto {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    #[serde(default)]
    pub source_app: String,
    pub is_playing: bool,
    pub position_sec: u32,
    pub duration_sec: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_data_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dominant_color_hex: Option<String>,
    #[serde(default = "default_media_volume")]
    pub volume: u8,
    #[serde(default)]
    pub is_muted: bool,
    #[serde(default)]
    pub lyrics: Vec<crate::lyrics_client::LyricLineDto>,
    #[serde(default = "default_lyrics_status")]
    pub lyrics_status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_lyric_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_device: Option<String>,
    #[serde(default)]
    pub available_output_devices: Vec<String>,
}

fn default_media_volume() -> u8 {
    75
}

fn default_lyrics_status() -> String {
    "idle".to_string()
}

impl Default for GsmtcNowPlayingDto {
    fn default() -> Self {
        Self {
            active: false,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            source_app: "Windows Media".to_string(),
            is_playing: false,
            position_sec: 0,
            duration_sec: 0,
            artwork_data_url: None,
            artwork_hash: None,
            dominant_color_hex: None,
            volume: default_media_volume(),
            is_muted: false,
            lyrics: Vec::new(),
            lyrics_status: default_lyrics_status(),
            active_lyric_index: None,
            output_device: None,
            available_output_devices: Vec::new(),
        }
    }
}

/// Reads current Windows media playback via WinRT GSMTC (`GlobalSystemMediaTransportControls`).
pub fn query_gsmtc_now_playing() -> Result<GsmtcNowPlayingDto, String> {
    #[cfg(windows)]
    {
        use windows::Media::Control::{
            GlobalSystemMediaTransportControlsSessionManager,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus,
        };

        let _com = ComApartmentGuard::init_mta();
        let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|op| op.get())
            .map_err(|e| format!("GSMTC RequestAsync failed: {e}"))?;

        let Ok(session) = mgr.GetCurrentSession() else {
            return Ok(GsmtcNowPlayingDto::default());
        };

        let props = session
            .TryGetMediaPropertiesAsync()
            .and_then(|op| op.get())
            .ok();
        let playback = session.GetPlaybackInfo().ok();
        let timeline = session.GetTimelineProperties().ok();

        let title = props
            .as_ref()
            .and_then(|p| p.Title().ok())
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();
        let artist = props
            .as_ref()
            .and_then(|p| p.Artist().ok())
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();
        let album = props
            .as_ref()
            .and_then(|p| p.AlbumTitle().ok())
            .map(|h| h.to_string_lossy())
            .unwrap_or_default();

        let is_playing = playback
            .and_then(|pb| pb.PlaybackStatus().ok())
            .is_some_and(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing);

        let position_sec = timeline
            .as_ref()
            .and_then(|t| t.Position().ok())
            .map(|ts| (ts.Duration.max(0) / 10_000_000) as u32)
            .unwrap_or(0);
        let duration_sec = timeline
            .as_ref()
            .and_then(|t| t.EndTime().ok())
            .map(|ts| (ts.Duration.max(0) / 10_000_000) as u32)
            .unwrap_or(0);

        Ok(GsmtcNowPlayingDto {
            active: !title.trim().is_empty(),
            title,
            artist,
            album,
            is_playing,
            position_sec,
            duration_sec,
            ..Default::default()
        })
    }

    #[cfg(not(windows))]
    {
        Ok(GsmtcNowPlayingDto::default())
    }
}

/// Sends a media transport command (`"toggle_play"`, `"next"`, `"previous"`, `"seek"`) to GSMTC.
pub fn send_gsmtc_command(command: &str, seek_seconds: Option<u32>) -> Result<bool, String> {
    #[cfg(windows)]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

        let _com = ComApartmentGuard::init_mta();
        let mgr = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .and_then(|op| op.get())
            .map_err(|e| format!("GSMTC RequestAsync failed: {e}"))?;
        let Ok(session) = mgr.GetCurrentSession() else {
            return Ok(false);
        };

        let ok = match command {
            "toggle_play" => session
                .TryTogglePlayPauseAsync()
                .and_then(|op| op.get())
                .unwrap_or(false),
            "next" => session
                .TrySkipNextAsync()
                .and_then(|op| op.get())
                .unwrap_or(false),
            "previous" => session
                .TrySkipPreviousAsync()
                .and_then(|op| op.get())
                .unwrap_or(false),
            "seek" => {
                let ticks = (seek_seconds.unwrap_or(0) as i64) * 10_000_000;
                session
                    .TryChangePlaybackPositionAsync(ticks)
                    .and_then(|op| op.get())
                    .unwrap_or(false)
            }
            _ => return Err(format!("Unsupported GSMTC command: {command}")),
        };
        Ok(ok)
    }

    #[cfg(not(windows))]
    {
        let _ = (command, seek_seconds);
        Ok(false)
    }
}
