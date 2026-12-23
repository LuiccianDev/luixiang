//! Persistent COM/WinRT Media & Audio Worker Service.
//!
//! Architectural guarantees:
//! - Owns a single dedicated MTA thread for WinRT SMTC (`GlobalSystemMediaTransportControls`)
//!   and WASAPI session polling so Axum WebSocket loops and Tauri IPC commands never block.
//! - Decodes SMTC `Thumbnail` asynchronously into a 128x128 centered square JPEG data URI
//!   (`data:image/jpeg;base64,...`) + vibrant dominant accent hex (`#RRGGBB`) with zero
//!   placeholder flicker while switching tracks.
//! - Interpolates frozen SMTC timeline `Position` using `LastUpdatedTime` + system FILETIME.
//! - Fetches synced LRC lyrics asynchronously via `lyrics_client` with 64-track LRU cache.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::command_bus::RuntimeEventSink;
use crate::hardware_audio::{
    get_display_brightness, list_audio_output_devices, set_default_audio_output_device,
    set_wasapi_session_audio, update_cached_brightness_percent, DisplayBrightnessDto,
    GsmtcNowPlayingDto, WasapiSessionDto, WasapiSessionPoller,
};
use crate::lyrics_client::{active_lyric_index, fetch_synced_lyrics, LyricsLookupResult};

const TICKS_PER_SEC: i64 = 10_000_000;
const ARTWORK_TARGET_SIZE: u32 = 128;
const DEFAULT_AMBIENT_RGB: (u8, u8, u8) = (132, 140, 152);
const LYRICS_CACHE_CAP: usize = 64;
const SMTC_POLL_INTERVAL: Duration = Duration::from_millis(500);
const SMTC_PAUSED_POLL_INTERVAL: Duration = Duration::from_millis(1000);
const SMTC_IDLE_POLL_INTERVAL: Duration = Duration::from_millis(2000);
const AUDIO_POLL_INTERVAL: Duration = Duration::from_millis(1200);
const AUDIO_IDLE_POLL_INTERVAL: Duration = Duration::from_millis(4000);
const BRIGHTNESS_POLL_INTERVAL: Duration = Duration::from_secs(30);
const COMMAND_WAIT_TIMEOUT: Duration = Duration::from_millis(1500);

pub type TrackArtKey = (String, String, String);
type LyricsKey = (String, Option<String>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedArtwork {
    pub data_url: String,
    pub hash: String,
    pub dominant_hex: String,
}

#[derive(Debug, Clone)]
pub struct MediaRuntimeSnapshot {
    pub now_playing: GsmtcNowPlayingDto,
    pub audio_sessions: Vec<WasapiSessionDto>,
}

impl Default for MediaRuntimeSnapshot {
    fn default() -> Self {
        Self {
            now_playing: GsmtcNowPlayingDto::default(),
            audio_sessions: Vec::new(),
        }
    }
}

enum WorkerCommand {
    MediaTransport {
        command: String,
        seek_seconds: Option<u32>,
        reply: mpsc::Sender<Result<bool, String>>,
    },
    WakePoll,
    Shutdown,
}

/// Pure geometry helper: centered square crop bounds.
pub fn center_square_crop_bounds(width: u32, height: u32) -> (u32, u32, u32, u32) {
    let side = width.min(height);
    let x = (width - side) / 2;
    let y = (height - side) / 2;
    (x, y, side, side)
}

/// Pure color extraction helper: chroma & mid-tone weighted vibrant dominant RGB from BGRA8 pixels.
pub fn extract_dominant_color(bgra: &[u8]) -> (u8, u8, u8) {
    let pixel_count = bgra.len() / 4;
    if pixel_count == 0 {
        return DEFAULT_AMBIENT_RGB;
    }

    let step = if pixel_count > 4096 { 4 } else { 1 };
    let mut sum_r = 0.0f64;
    let mut sum_g = 0.0f64;
    let mut sum_b = 0.0f64;
    let mut total_w = 0.0f64;

    let mut idx = 0usize;
    while idx < pixel_count {
        let base = idx * 4;
        let a = bgra[base + 3];
        if a >= 24 {
            let a_u32 = a as u32;
            let b = ((bgra[base] as u32 * 255) / a_u32).min(255) as f64;
            let g = ((bgra[base + 1] as u32 * 255) / a_u32).min(255) as f64;
            let r = ((bgra[base + 2] as u32 * 255) / a_u32).min(255) as f64;

            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let chroma = max_c - min_c;
            if chroma >= 18.0 && max_c >= 30.0 && min_c <= 238.0 {
                let luma = 0.299 * r + 0.587 * g + 0.114 * b;
                let mid_tone = 1.0 - ((luma - 128.0).abs() / 128.0).min(1.0);
                let sat = chroma / 255.0;
                let weight = sat * sat * (0.35 + 0.65 * mid_tone);
                sum_r += r * weight;
                sum_g += g * weight;
                sum_b += b * weight;
                total_w += weight;
            }
        }
        idx += step;
    }

    if total_w <= 1e-6 {
        return DEFAULT_AMBIENT_RGB;
    }

    (
        (sum_r / total_w).round().clamp(0.0, 255.0) as u8,
        (sum_g / total_w).round().clamp(0.0, 255.0) as u8,
        (sum_b / total_w).round().clamp(0.0, 255.0) as u8,
    )
}

pub fn rgb_to_hex((r, g, b): (u8, u8, u8)) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// Pure timeline interpolation helper: SMTC freezes `Position` at `LastUpdatedTime`, so live
/// playback adds elapsed FILETIME ticks while paused playback freezes at `Position`.
pub fn compute_timeline_secs(
    start_100ns: i64,
    end_100ns: i64,
    position_100ns: i64,
    last_updated_100ns: i64,
    now_100ns: i64,
    playing: bool,
) -> (u32, u32) {
    let duration_100ns = end_100ns.saturating_sub(start_100ns).max(0);
    let mut rel_pos_100ns = position_100ns.saturating_sub(start_100ns).max(0);

    if playing && last_updated_100ns > 0 && now_100ns > last_updated_100ns {
        let elapsed = now_100ns.saturating_sub(last_updated_100ns);
        rel_pos_100ns = rel_pos_100ns.saturating_add(elapsed);
    }

    if duration_100ns > 0 {
        rel_pos_100ns = rel_pos_100ns.min(duration_100ns);
    }

    let pos_secs = (rel_pos_100ns / TICKS_PER_SEC).clamp(0, u32::MAX as i64) as u32;
    let dur_secs = (duration_100ns / TICKS_PER_SEC).clamp(0, u32::MAX as i64) as u32;
    (pos_secs, dur_secs)
}

/// Normalizes a Windows AUMID (`SourceAppUserModelId`) to a clean user-facing source label.
pub fn normalize_source_app_label(raw_aumid: &str) -> String {
    let lower = raw_aumid.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return "Windows Media".to_string();
    }
    if lower.contains("spotify") {
        "Spotify".to_string()
    } else if lower.contains("msedge") || lower.contains("edge") {
        "Microsoft Edge".to_string()
    } else if lower.contains("chrome") {
        "Google Chrome".to_string()
    } else if lower.contains("firefox") {
        "Firefox".to_string()
    } else if lower.contains("brave") {
        "Brave".to_string()
    } else if lower.contains("opera") {
        "Opera".to_string()
    } else if lower.contains("vlc") {
        "VLC".to_string()
    } else if lower.contains("applemusic") || lower.contains("apple.music") {
        "Apple Music".to_string()
    } else if lower.contains("tidal") {
        "TIDAL".to_string()
    } else if lower.contains("youtube") {
        "YouTube Music".to_string()
    } else if lower.contains("foobar") {
        "foobar2000".to_string()
    } else if lower.contains("zunemusic") || lower.contains("mediaplayer") {
        "Media Player".to_string()
    } else {
        let tail = raw_aumid
            .rsplit(['\\', '/', '!'])
            .next()
            .unwrap_or(raw_aumid)
            .trim();
        let stem = tail.strip_suffix(".exe").unwrap_or(tail);
        if stem.is_empty() {
            "Windows Media".to_string()
        } else {
            stem.to_string()
        }
    }
}

fn fnv1a_short_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPositionTickDto {
    pub position_sec: u32,
    pub duration_sec: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_lyric_index: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaEmissionKind {
    None,
    PositionTick,
    Full,
}

pub fn classify_media_change(
    prev: Option<&GsmtcNowPlayingDto>,
    next: &GsmtcNowPlayingDto,
) -> MediaEmissionKind {
    let Some(prev) = prev else {
        return MediaEmissionKind::Full;
    };

    if prev.active != next.active
        || prev.title != next.title
        || prev.artist != next.artist
        || prev.album != next.album
        || prev.source_app != next.source_app
        || prev.is_playing != next.is_playing
        || prev.duration_sec != next.duration_sec
        || prev.artwork_hash != next.artwork_hash
        || prev.artwork_data_url != next.artwork_data_url
        || prev.dominant_color_hex != next.dominant_color_hex
        || prev.volume != next.volume
        || prev.is_muted != next.is_muted
        || prev.lyrics_status != next.lyrics_status
        || prev.lyrics != next.lyrics
        || prev.output_device != next.output_device
        || prev.available_output_devices != next.available_output_devices
    {
        return MediaEmissionKind::Full;
    }

    if prev.position_sec != next.position_sec || prev.active_lyric_index != next.active_lyric_index
    {
        return MediaEmissionKind::PositionTick;
    }

    MediaEmissionKind::None
}

pub fn compute_poll_intervals(
    media_active: bool,
    media_playing: bool,
    has_active_audio_sessions: bool,
) -> (Duration, Duration) {
    if media_playing {
        (SMTC_POLL_INTERVAL, AUDIO_POLL_INTERVAL)
    } else if media_active || has_active_audio_sessions {
        (SMTC_PAUSED_POLL_INTERVAL, AUDIO_POLL_INTERVAL)
    } else {
        (SMTC_IDLE_POLL_INTERVAL, AUDIO_IDLE_POLL_INTERVAL)
    }
}

/// Builds the canonical DeskDeck v1.2 `type: "media"` JSON object from a rich `GsmtcNowPlayingDto`.
pub fn build_media_ws_value(np: &GsmtcNowPlayingDto) -> serde_json::Value {
    let lyric_strings: Vec<&str> = np.lyrics.iter().map(|l| l.text.as_str()).collect();
    let mut payload = serde_json::Map::new();
    payload.insert("type".to_string(), serde_json::json!("media"));
    payload.insert("active".to_string(), serde_json::json!(np.active));
    payload.insert("source".to_string(), serde_json::json!(np.source_app));
    payload.insert("title".to_string(), serde_json::json!(np.title));
    payload.insert("artist".to_string(), serde_json::json!(np.artist));
    payload.insert("album".to_string(), serde_json::json!(np.album));
    payload.insert(
        "albumArtUrl".to_string(),
        serde_json::json!(np.artwork_data_url.as_deref().unwrap_or("")),
    );
    payload.insert(
        "dominantColorHex".to_string(),
        serde_json::json!(np.dominant_color_hex),
    );
    payload.insert("isPlaying".to_string(), serde_json::json!(np.is_playing));
    payload.insert("positionSec".to_string(), serde_json::json!(np.position_sec));
    payload.insert("durationSec".to_string(), serde_json::json!(np.duration_sec));
    payload.insert("volume".to_string(), serde_json::json!(np.volume));
    payload.insert("isMuted".to_string(), serde_json::json!(np.is_muted));
    payload.insert("lyrics".to_string(), serde_json::json!(lyric_strings));
    payload.insert("lyricsStatus".to_string(), serde_json::json!(np.lyrics_status));
    payload.insert(
        "activeLyricIndex".to_string(),
        serde_json::json!(np.active_lyric_index.unwrap_or(0)),
    );
    if let Some(ref dev) = np.output_device {
        if !dev.trim().is_empty() {
            payload.insert("outputDevice".to_string(), serde_json::json!(dev));
        }
    }
    payload.insert(
        "availableOutputDevices".to_string(),
        serde_json::json!(np.available_output_devices),
    );
    serde_json::Value::Object(payload)
}

/// Builds the DeskDeck v1.2 `type: "media"` WebSocket JSON frame from a rich `GsmtcNowPlayingDto`.
pub fn build_media_ws_json(np: &GsmtcNowPlayingDto) -> Option<String> {
    serde_json::to_string(&build_media_ws_value(np)).ok()
}

pub fn build_media_position_tick_ws_json(np: &GsmtcNowPlayingDto) -> Option<String> {
    serde_json::to_string(&serde_json::json!({
        "type": "media",
        "active": np.active,
        "isPlaying": np.is_playing,
        "positionSec": np.position_sec,
        "durationSec": np.duration_sec,
        "activeLyricIndex": np.active_lyric_index.unwrap_or(0),
    }))
    .ok()
}

pub fn maybe_build_media_ws_json(
    np: &GsmtcNowPlayingDto,
    kind: MediaEmissionKind,
    receiver_count: usize,
) -> Option<String> {
    if receiver_count == 0 {
        return None;
    }
    match kind {
        MediaEmissionKind::None => None,
        MediaEmissionKind::Full => build_media_ws_json(np),
        MediaEmissionKind::PositionTick => build_media_position_tick_ws_json(np),
    }
}

pub fn maybe_build_audio_mixer_ws_json(
    sessions: &[WasapiSessionDto],
    receiver_count: usize,
) -> Option<String> {
    if receiver_count == 0 {
        return None;
    }
    build_audio_mixer_ws_json(sessions)
}

/// Builds the DeskDeck v1.2 `type: "audio"` WebSocket JSON frame (excluding `"master"` from per-app channels).
pub fn build_audio_mixer_ws_json(sessions: &[WasapiSessionDto]) -> Option<String> {
    if sessions.is_empty() {
        return None;
    }
    let mic = sessions
        .iter()
        .find(|s| s.channel == "input" || s.id == "mic");
    let channels: Vec<serde_json::Value> = sessions
        .iter()
        .filter(|s| s.channel != "input" && s.id != "mic" && s.id != "master")
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "appName": s.name,
                "iconKey": s.glyph,
                "volume": s.volume,
                "isMuted": s.muted,
            })
        })
        .collect();

    let mut payload = serde_json::Map::new();
    payload.insert("type".to_string(), serde_json::json!("audio"));
    if let Some(m) = mic {
        payload.insert("micVolume".to_string(), serde_json::json!(m.volume));
        payload.insert("isMicMuted".to_string(), serde_json::json!(m.muted));
    }
    payload.insert("channels".to_string(), serde_json::Value::Array(channels));
    serde_json::to_string(&serde_json::Value::Object(payload)).ok()
}

/// Cloneable handle to the persistent Media & Audio worker service.
#[derive(Clone)]
pub struct MediaServiceHandle {
    snapshot: Arc<RwLock<MediaRuntimeSnapshot>>,
    cmd_tx: Option<mpsc::Sender<WorkerCommand>>,
    running: Arc<AtomicBool>,
    events: Option<Arc<dyn RuntimeEventSink>>,
}

impl MediaServiceHandle {
    /// Creates an inert in-memory handle for unit/integration tests without spawning OS/WinRT threads.
    pub fn mock_for_tests(initial: MediaRuntimeSnapshot) -> Self {
        Self {
            snapshot: Arc::new(RwLock::new(initial)),
            cmd_tx: None,
            running: Arc::new(AtomicBool::new(false)),
            events: None,
        }
    }

    pub fn is_live(&self) -> bool {
        self.cmd_tx.is_some()
    }

    /// Spawns the dedicated persistent COM MTA media/audio worker thread.
    pub fn spawn(
        events: Arc<dyn RuntimeEventSink>,
        android_outbound_tx: tokio::sync::broadcast::Sender<String>,
    ) -> Self {
        let snapshot = Arc::new(RwLock::new(MediaRuntimeSnapshot::default()));
        let running = Arc::new(AtomicBool::new(true));
        let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCommand>();

        let snap_bg = Arc::clone(&snapshot);
        let run_bg = Arc::clone(&running);
        let events_bg = Arc::clone(&events);
        let tx_worker = cmd_tx.clone();
        let _ = std::thread::Builder::new()
            .name("luixiang-media-worker".to_string())
            .spawn(move || {
                run_media_worker_loop(
                    tx_worker,
                    cmd_rx,
                    snap_bg,
                    run_bg,
                    events_bg,
                    android_outbound_tx,
                );
            });

        Self {
            snapshot,
            cmd_tx: Some(cmd_tx),
            running,
            events: Some(events),
        }
    }

    /// Non-blocking snapshot read (< 0.1 ms). Safe to call from Axum WS loops and Tauri IPC.
    pub fn now_playing(&self) -> GsmtcNowPlayingDto {
        self.snapshot
            .read()
            .map(|g| g.now_playing.clone())
            .unwrap_or_default()
    }

    /// Non-blocking WASAPI session list read (< 0.1 ms).
    pub fn audio_sessions(&self) -> Vec<WasapiSessionDto> {
        self.snapshot
            .read()
            .map(|g| g.audio_sessions.clone())
            .unwrap_or_default()
    }

    /// Updates cached mock state directly (for deterministic unit/integration tests).
    pub fn set_snapshot_for_tests(&self, next: MediaRuntimeSnapshot) {
        if let Ok(mut guard) = self.snapshot.write() {
            *guard = next;
        }
    }

    /// Dispatches a GSMTC media transport command with bounded wait so callers never hang.
    pub fn send_media_command(
        &self,
        command: &str,
        seek_seconds: Option<u32>,
    ) -> Result<bool, String> {
        let normalized = match command {
            "play_pause" | "toggle_play" => "toggle_play",
            "next" => "next",
            "previous" | "prev" => "previous",
            "seek" => "seek",
            "play" => "play",
            "pause" => "pause",
            other => return Err(format!("Unsupported GSMTC command: {other}")),
        };
        let Some(ref tx) = self.cmd_tx else {
            return Ok(true);
        };
        let (reply_tx, reply_rx) = mpsc::channel();
        tx.send(WorkerCommand::MediaTransport {
            command: normalized.to_string(),
            seek_seconds,
            reply: reply_tx,
        })
        .map_err(|_| "Media worker channel closed".to_string())?;
        match reply_rx.recv_timeout(COMMAND_WAIT_TIMEOUT) {
            Ok(Ok(true)) => Ok(true),
            Ok(Ok(false)) | Err(_) => {
                #[cfg(windows)]
                {
                    if send_hardware_media_key(normalized) {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Ok(Err(e)) => Err(e),
        }
    }

    /// Dispatches a WASAPI volume/mute adjustment directly (never blocked by SMTC) and wakes broadcast.
    pub fn set_audio_session(
        &self,
        session_id: &str,
        volume: Option<u8>,
        muted: Option<bool>,
    ) -> Result<(), String> {
        let is_live = self.is_live();
        if is_live {
            set_wasapi_session_audio(session_id, volume, muted)?;
        }
        let updated_sessions = if let Ok(mut guard) = self.snapshot.write() {
            if session_id == "master" {
                if let Some(v) = volume {
                    guard.now_playing.volume = v.min(100);
                }
                if let Some(m) = muted {
                    guard.now_playing.is_muted = m;
                }
            }
            for sess in &mut guard.audio_sessions {
                if sess.id == session_id {
                    if let Some(v) = volume {
                        sess.volume = v.min(100);
                    }
                    if let Some(m) = muted {
                        sess.muted = m;
                    }
                }
            }
            Some(guard.audio_sessions.clone())
        } else {
            None
        };
        if is_live {
            if let (Some(ref ev), Some(sessions)) = (&self.events, updated_sessions) {
                ev.emit_json("audio:updated", serde_json::json!(sessions));
            }
        }
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(WorkerCommand::WakePoll);
        }
        Ok(())
    }

    /// Switches the active Windows default playback device (when live), updates the cached media
    /// snapshot, emits desktop `media:updated`, and wakes the worker to refresh WASAPI sessions.
    pub fn set_audio_output_device(&self, device_query: &str) -> Result<GsmtcNowPlayingDto, String> {
        let trimmed = device_query.trim();
        if trimmed.is_empty() {
            return Err("Missing outputDevice".to_string());
        }
        let is_live = self.is_live();
        let (resolved_name, refreshed_names) = if is_live {
            let name = set_default_audio_output_device(trimmed)?;
            let names = list_audio_output_devices()
                .map(|(_, devs)| devs.into_iter().map(|d| d.name).collect::<Vec<_>>())
                .unwrap_or_default();
            (name, Some(names))
        } else {
            (trimmed.to_string(), None)
        };

        let updated_np = if let Ok(mut guard) = self.snapshot.write() {
            guard.now_playing.output_device = Some(resolved_name.clone());
            if let Some(names) = refreshed_names {
                guard.now_playing.available_output_devices = names;
            } else if !guard
                .now_playing
                .available_output_devices
                .iter()
                .any(|d| d.eq_ignore_ascii_case(&resolved_name))
            {
                guard
                    .now_playing
                    .available_output_devices
                    .push(resolved_name.clone());
            }
            guard.now_playing.clone()
        } else {
            GsmtcNowPlayingDto {
                output_device: Some(resolved_name),
                ..Default::default()
            }
        };

        if is_live {
            if let Some(ref ev) = self.events {
                ev.emit_json("media:updated", serde_json::json!(&updated_np));
            }
        }
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(WorkerCommand::WakePoll);
        }
        Ok(updated_np)
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Release);
        if let Some(ref tx) = self.cmd_tx {
            let _ = tx.send(WorkerCommand::Shutdown);
        }
    }
}

struct ActiveFlagGuard(Arc<AtomicBool>);

impl Drop for ActiveFlagGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

struct LyricsFetchGuard {
    fetching: Arc<Mutex<HashSet<LyricsKey>>>,
    key: Option<LyricsKey>,
}

impl Drop for LyricsFetchGuard {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            if let Ok(mut g) = self.fetching.lock() {
                g.remove(&key);
            }
        }
    }
}

#[cfg(windows)]
fn current_filetime_100ns() -> i64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
    let ft: FILETIME = unsafe { GetSystemTimeAsFileTime() };
    ((ft.dwHighDateTime as i64) << 32) | (ft.dwLowDateTime as u32 as i64)
}

#[cfg(windows)]
fn encode_bgra_with_wic_encoder(
    bgra: &[u8],
    bw: u32,
    bh: u32,
    encoder_id: windows::core::GUID,
    alpha_mode: windows::Graphics::Imaging::BitmapAlphaMode,
) -> Option<Vec<u8>> {
    use windows::Graphics::Imaging::{BitmapEncoder, BitmapPixelFormat};
    use windows::Storage::Streams::{DataReader, InMemoryRandomAccessStream};

    let out_stream = InMemoryRandomAccessStream::new().ok()?;
    let encoder = BitmapEncoder::CreateAsync(encoder_id, &out_stream)
        .ok()?
        .get()
        .ok()?;
    encoder
        .SetPixelData(
            BitmapPixelFormat::Bgra8,
            alpha_mode,
            bw,
            bh,
            96.0,
            96.0,
            bgra,
        )
        .ok()?;
    encoder.FlushAsync().ok()?.get().ok()?;

    let size = out_stream.Size().ok()? as u32;
    if size == 0 || size > 192 * 1024 {
        return None;
    }
    let input_stream = out_stream.GetInputStreamAt(0).ok()?;
    let reader = DataReader::CreateDataReader(&input_stream).ok()?;
    let loaded = reader.LoadAsync(size).ok()?.get().ok()? as usize;
    if loaded == 0 {
        return None;
    }
    let mut encoded_bytes = vec![0u8; loaded];
    reader.ReadBytes(&mut encoded_bytes).ok()?;
    Some(encoded_bytes)
}

#[cfg(windows)]
pub fn encode_bgra_to_data_url(bgra: &[u8], bw: u32, bh: u32) -> Option<DecodedArtwork> {
    use base64::Engine as _;
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapEncoder};

    if bgra.len() != (bw as usize).saturating_mul(bh as usize).saturating_mul(4) || bw == 0 || bh == 0 {
        return None;
    }

    let dominant_rgb = extract_dominant_color(bgra);
    let dominant_hex = rgb_to_hex(dominant_rgb);

    // WIC JPEG encoder requires BitmapAlphaMode::Ignore (Premultiplied fails with E_INVALIDARG).
    let (encoded_bytes, mime) = if let Some(jpeg_id) = BitmapEncoder::JpegEncoderId().ok() {
        match encode_bgra_with_wic_encoder(bgra, bw, bh, jpeg_id, BitmapAlphaMode::Ignore) {
            Some(bytes) => (bytes, "image/jpeg"),
            None => {
                let png_id = BitmapEncoder::PngEncoderId().ok()?;
                let bytes = encode_bgra_with_wic_encoder(
                    bgra,
                    bw,
                    bh,
                    png_id,
                    BitmapAlphaMode::Premultiplied,
                )?;
                (bytes, "image/png")
            }
        }
    } else {
        let png_id = BitmapEncoder::PngEncoderId().ok()?;
        let bytes =
            encode_bgra_with_wic_encoder(bgra, bw, bh, png_id, BitmapAlphaMode::Premultiplied)?;
        (bytes, "image/png")
    };

    let hash = fnv1a_short_hex(&encoded_bytes);
    let b64 = base64::engine::general_purpose::STANDARD.encode(&encoded_bytes);
    let data_url = format!("data:{mime};base64,{b64}");

    Some(DecodedArtwork {
        data_url,
        hash,
        dominant_hex,
    })
}

#[cfg(windows)]
fn decode_smtc_thumbnail_to_jpeg(
    props: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<DecodedArtwork> {
    use windows::Graphics::Imaging::{
        BitmapAlphaMode, BitmapBounds, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat,
        BitmapTransform, ColorManagementMode, ExifOrientationMode,
    };

    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.get().ok()?;
    let pw = decoder.PixelWidth().ok()?;
    let ph = decoder.PixelHeight().ok()?;
    if pw == 0 || ph == 0 {
        return None;
    }

    let scale = (ARTWORK_TARGET_SIZE as f64) / (pw.min(ph) as f64);
    let sw = ((pw as f64) * scale).round().max(ARTWORK_TARGET_SIZE as f64) as u32;
    let sh = ((ph as f64) * scale).round().max(ARTWORK_TARGET_SIZE as f64) as u32;
    let (bx, by, bw, bh) = center_square_crop_bounds(sw, sh);

    let transform = BitmapTransform::new().ok()?;
    transform.SetScaledWidth(sw).ok()?;
    transform.SetScaledHeight(sh).ok()?;
    transform
        .SetInterpolationMode(BitmapInterpolationMode::Fant)
        .ok()?;
    transform
        .SetBounds(BitmapBounds {
            X: bx,
            Y: by,
            Width: bw,
            Height: bh,
        })
        .ok()?;

    let pixel_provider = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Premultiplied,
            &transform,
            ExifOrientationMode::RespectExifOrientation,
            ColorManagementMode::ColorManageToSRgb,
        )
        .ok()?
        .get()
        .ok()?;

    let raw = pixel_provider.DetachPixelData().ok()?;
    let bgra = raw.to_vec();
    encode_bgra_to_data_url(&bgra, bw, bh)
}

#[cfg(windows)]
fn await_winrt_op<T: windows::core::RuntimeType + 'static>(
    op: &windows::Foundation::IAsyncOperation<T>,
    timeout: Duration,
) -> Option<T> {
    use std::sync::{Arc, Condvar, Mutex};
    use windows::Foundation::{AsyncOperationCompletedHandler, AsyncStatus};

    match op.Status().ok()? {
        AsyncStatus::Completed => return op.GetResults().ok(),
        AsyncStatus::Started => {}
        _ => return None,
    }

    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair_cb = Arc::clone(&pair);
    let handler = AsyncOperationCompletedHandler::new(move |_, _| {
        let (lock, cvar) = &*pair_cb;
        if let Ok(mut done) = lock.lock() {
            *done = true;
            cvar.notify_one();
        }
        Ok(())
    });

    if op.SetCompleted(&handler).is_err() {
        return match op.Status().ok()? {
            AsyncStatus::Completed => op.GetResults().ok(),
            _ => None,
        };
    }

    let (lock, cvar) = &*pair;
    let mut done = lock.lock().ok()?;
    let deadline = Instant::now() + timeout;
    while !*done {
        if op.Status().ok()? != AsyncStatus::Started {
            break;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return None;
        }
        let (guard, wait_res) = cvar.wait_timeout(done, remaining).ok()?;
        done = guard;
        if wait_res.timed_out() && !*done {
            break;
        }
    }

    match op.Status().ok()? {
        AsyncStatus::Completed => op.GetResults().ok(),
        _ => None,
    }
}

#[cfg(windows)]
fn send_hardware_media_key(command: &str) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
        VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK,
    };

    let vk = match command {
        "toggle_play" | "play" | "pause" => VK_MEDIA_PLAY_PAUSE,
        "next" => VK_MEDIA_NEXT_TRACK,
        "previous" => VK_MEDIA_PREV_TRACK,
        _ => return false,
    };

    let make_input = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [
        make_input(KEYBD_EVENT_FLAGS(0)),
        make_input(KEYEVENTF_KEYUP),
    ];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    sent == inputs.len() as u32
}

#[cfg(windows)]
struct PersistentSmtcClient {
    manager: windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager,
}

#[cfg(windows)]
impl PersistentSmtcClient {
    fn best_session(
        &self,
    ) -> Option<(
        windows::Media::Control::GlobalSystemMediaTransportControlsSession,
        Option<windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties>,
    )> {
        use windows::Media::Control::{
            GlobalSystemMediaTransportControlsSession,
            GlobalSystemMediaTransportControlsSessionMediaProperties,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus,
        };

        let fetch_titled_props = |sess: &GlobalSystemMediaTransportControlsSession| -> Option<
            GlobalSystemMediaTransportControlsSessionMediaProperties,
        > {
            let props = sess
                .TryGetMediaPropertiesAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, Duration::from_millis(350)))?;
            let has_title = props
                .Title()
                .ok()
                .is_some_and(|t| !t.to_string_lossy().trim().is_empty());
            if has_title {
                Some(props)
            } else {
                None
            }
        };
        let is_playing = |sess: &GlobalSystemMediaTransportControlsSession| -> bool {
            sess.GetPlaybackInfo()
                .ok()
                .and_then(|info| info.PlaybackStatus().ok())
                .is_some_and(|st| {
                    st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                })
        };

        let current = self.manager.GetCurrentSession().ok();
        if let Some(ref cur) = current {
            if is_playing(cur) {
                if let Some(props) = fetch_titled_props(cur) {
                    return Some((cur.clone(), Some(props)));
                }
            }
        }

        if let Ok(sessions) = self.manager.GetSessions() {
            let count = sessions.Size().unwrap_or(0);
            let mut paused_with_title = None;
            for idx in 0..count {
                if let Ok(sess) = sessions.GetAt(idx) {
                    if is_playing(&sess) {
                        if let Some(props) = fetch_titled_props(&sess) {
                            return Some((sess, Some(props)));
                        }
                    } else if paused_with_title.is_none() {
                        if let Some(props) = fetch_titled_props(&sess) {
                            paused_with_title = Some((sess, Some(props)));
                        }
                    }
                }
            }
            if paused_with_title.is_some() {
                return paused_with_title;
            }
        }

        current.map(|s| (s, None))
    }

    fn execute_command(&self, command: &str, seek_seconds: Option<u32>) -> Result<bool, String> {
        let Some((session, _)) = self.best_session() else {
            return Ok(false);
        };
        let timeout = Duration::from_millis(450);
        let ok = match command {
            "toggle_play" => session
                .TryTogglePlayPauseAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, timeout))
                .unwrap_or(false),
            "play" => session
                .TryPlayAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, timeout))
                .unwrap_or(false),
            "pause" => session
                .TryPauseAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, timeout))
                .unwrap_or(false),
            "next" => session
                .TrySkipNextAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, timeout))
                .unwrap_or(false),
            "previous" => session
                .TrySkipPreviousAsync()
                .ok()
                .and_then(|op| await_winrt_op(&op, timeout))
                .unwrap_or(false),
            "seek" => {
                let (start, end) = session
                    .GetTimelineProperties()
                    .ok()
                    .map(|tl| {
                        (
                            tl.StartTime().map(|t| t.Duration).unwrap_or(0),
                            tl.EndTime().map(|t| t.Duration).unwrap_or(0),
                        )
                    })
                    .unwrap_or((0, 0));
                let mut target = start
                    .saturating_add((seek_seconds.unwrap_or(0) as i64).saturating_mul(TICKS_PER_SEC));
                if end > start {
                    target = target.clamp(start, end);
                }
                session
                    .TryChangePlaybackPositionAsync(target)
                    .ok()
                    .and_then(|op| await_winrt_op(&op, timeout))
                    .unwrap_or(false)
            }
            other => return Err(format!("Unsupported GSMTC command: {other}")),
        };
        Ok(ok)
    }
}

fn run_media_worker_loop(
    cmd_tx: mpsc::Sender<WorkerCommand>,
    cmd_rx: mpsc::Receiver<WorkerCommand>,
    shared_snapshot: Arc<RwLock<MediaRuntimeSnapshot>>,
    running: Arc<AtomicBool>,
    events: Arc<dyn RuntimeEventSink>,
    android_outbound_tx: tokio::sync::broadcast::Sender<String>,
) {
    #[cfg(windows)]
    let _com_init_ok = unsafe {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        CoInitializeEx(None, COINIT_MULTITHREADED).is_ok()
    };

    #[cfg(windows)]
    let mut smtc: Option<PersistentSmtcClient> = None;
    #[cfg(windows)]
    let mut pending_smtc_op: Option<(
        windows::Foundation::IAsyncOperation<
            windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager,
        >,
        Instant,
    )> = None;
    #[cfg(windows)]
    let mut next_smtc_init_attempt = Instant::now();

    let mut cached_art_key: Option<TrackArtKey> = None;
    let mut cached_art: Option<DecodedArtwork> = None;
    let mut art_retry_count: u8 = 0;
    let mut next_art_retry = Instant::now();
    let art_decoding = Arc::new(AtomicBool::new(false));
    let pending_art: Arc<Mutex<Option<(TrackArtKey, DecodedArtwork)>>> =
        Arc::new(Mutex::new(None));

    let lyrics_cache: Arc<Mutex<HashMap<LyricsKey, LyricsLookupResult>>> =
        Arc::new(Mutex::new(HashMap::new()));
    let lyrics_order: Arc<Mutex<VecDeque<LyricsKey>>> = Arc::new(Mutex::new(VecDeque::new()));
    let lyrics_fetching: Arc<Mutex<HashSet<LyricsKey>>> = Arc::new(Mutex::new(HashSet::new()));
    let lyrics_retry_after: Arc<Mutex<HashMap<LyricsKey, Instant>>> =
        Arc::new(Mutex::new(HashMap::new()));

    let mut wasapi_poller = WasapiSessionPoller::new();
    let mut master_volume: u8 = 75;
    let mut master_muted: bool = false;
    let mut current_output_device: Option<String> = None;
    let mut available_output_devices: Vec<String> = Vec::new();
    let mut last_emitted_np: Option<GsmtcNowPlayingDto> = None;
    let mut last_emitted_audio_json: Option<String> = None;
    let mut last_sessions_snapshot: Option<Vec<WasapiSessionDto>> = None;
    let last_brightness: Arc<Mutex<Option<DisplayBrightnessDto>>> = Arc::new(Mutex::new(None));
    let brightness_polling = Arc::new(AtomicBool::new(false));
    let mut has_active_audio_sessions = false;
    let mut media_active = false;
    let mut media_playing = false;

    let now = Instant::now();
    let mut next_smtc_poll = now;
    let mut next_audio_poll = now;
    let mut next_brightness_poll = now;

    while running.load(Ordering::Acquire) {
        let now = Instant::now();
        let next_wakeup = next_smtc_poll
            .min(next_audio_poll)
            .min(next_brightness_poll);
        let wait_dur = next_wakeup
            .saturating_duration_since(now)
            .min(Duration::from_millis(120));

        match cmd_rx.recv_timeout(wait_dur) {
            Ok(WorkerCommand::Shutdown) => break,
            Ok(WorkerCommand::WakePoll) => {
                next_audio_poll = Instant::now();
                next_smtc_poll = Instant::now();
            }
            Ok(WorkerCommand::MediaTransport {
                command,
                seek_seconds,
                reply,
            }) => {
                #[cfg(windows)]
                let res = {
                    let smtc_res = match smtc.as_ref() {
                        Some(client) => client.execute_command(&command, seek_seconds),
                        None => Ok(false),
                    };
                    match smtc_res {
                        Ok(true) => Ok(true),
                        Ok(false) => Ok(send_hardware_media_key(&command)),
                        Err(e) => Err(e),
                    }
                };
                #[cfg(not(windows))]
                let res: Result<bool, String> = {
                    let _ = (command, seek_seconds);
                    Ok(false)
                };
                let _ = reply.send(res);
                next_smtc_poll = Instant::now();
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }

        let tick = Instant::now();

        // 1) Poll WASAPI audio sessions using persistent IMMDeviceEnumerator + PID cache
        if tick >= next_audio_poll {
            if let Ok((sessions, active_apps)) = wasapi_poller.list_sessions_with_activity() {
                has_active_audio_sessions = active_apps;
                if let Some(master) = sessions.iter().find(|s| s.id == "master") {
                    master_volume = master.volume;
                    master_muted = master.muted;
                }
                if let Ok(mut guard) = shared_snapshot.write() {
                    guard.audio_sessions = sessions.clone();
                }

                let sessions_changed = last_sessions_snapshot.as_ref() != Some(&sessions);
                if sessions_changed {
                    last_sessions_snapshot = Some(sessions.clone());
                    events.emit_json("audio:updated", serde_json::json!(sessions));
                }

                let receiver_count = android_outbound_tx.receiver_count();
                if receiver_count == 0 {
                    last_emitted_audio_json = None;
                } else if let Some(audio_json) =
                    maybe_build_audio_mixer_ws_json(&sessions, receiver_count)
                {
                    if last_emitted_audio_json.as_deref() != Some(audio_json.as_str()) {
                        last_emitted_audio_json = Some(audio_json.clone());
                        let _ = android_outbound_tx.send(audio_json);
                    }
                }
            }
            if let Ok((default_out, out_devices)) = list_audio_output_devices() {
                let names: Vec<String> = out_devices.into_iter().map(|d| d.name).collect();
                let outputs_changed =
                    current_output_device != default_out || available_output_devices != names;
                current_output_device = default_out;
                available_output_devices = names;
                if outputs_changed {
                    next_smtc_poll = tick;
                }
            }
            let (_, audio_interval) =
                compute_poll_intervals(media_active, media_playing, has_active_audio_sessions);
            next_audio_poll = tick + audio_interval;
        }

        // 1b) Slow off-worker display brightness refresh (>= 30 s) so DDC/CI I2C never stalls media commands
        if tick >= next_brightness_poll {
            next_brightness_poll = tick + BRIGHTNESS_POLL_INTERVAL;
            if brightness_polling
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                let flag = Arc::clone(&brightness_polling);
                let last_bri_slot = Arc::clone(&last_brightness);
                let events_bri = Arc::clone(&events);
                let tx_bri = android_outbound_tx.clone();
                let _ = std::thread::Builder::new()
                    .name("luixiang-brightness-poll".to_string())
                    .spawn(move || {
                        let _guard = ActiveFlagGuard(flag);
                        if let Ok(bri) = get_display_brightness() {
                            if bri.supported {
                                update_cached_brightness_percent(Some(bri.percent));
                                let should_emit = last_bri_slot
                                    .lock()
                                    .ok()
                                    .map(|mut slot| {
                                        if slot.as_ref() != Some(&bri) {
                                            *slot = Some(bri.clone());
                                            true
                                        } else {
                                            false
                                        }
                                    })
                                    .unwrap_or(false);
                                if should_emit {
                                    events_bri.emit_json("brightness:updated", serde_json::json!(bri));
                                    if let Ok(ws_json) = serde_json::to_string(&serde_json::json!({
                                        "type": "brightness",
                                        "brightnessPercent": bri.percent.min(100),
                                    })) {
                                        let _ = tx_bri.send(ws_json);
                                    }
                                }
                            }
                        }
                    });
            }
        }

        // 2) Poll SMTC (non-blocking init) + drain decoded artwork + lookup/attach lyrics
        if tick >= next_smtc_poll {
            #[cfg(windows)]
            {
                if smtc.is_none() {
                    use windows::Foundation::AsyncStatus;
                    use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;

                    if let Some((ref op, started)) = pending_smtc_op {
                        match op.Status() {
                            Ok(AsyncStatus::Completed) => {
                                if let Ok(manager) = op.GetResults() {
                                    smtc = Some(PersistentSmtcClient { manager });
                                }
                                pending_smtc_op = None;
                            }
                            Ok(AsyncStatus::Started)
                                if started.elapsed() < Duration::from_secs(6) => {}
                            _ => {
                                pending_smtc_op = None;
                                next_smtc_init_attempt = tick + Duration::from_secs(10);
                            }
                        }
                    } else if tick >= next_smtc_init_attempt {
                        if let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                        {
                            pending_smtc_op = Some((op, tick));
                        } else {
                            next_smtc_init_attempt = tick + Duration::from_secs(10);
                        }
                    }
                }

                let mut np = GsmtcNowPlayingDto {
                    volume: master_volume,
                    is_muted: master_muted,
                    output_device: current_output_device.clone(),
                    available_output_devices: available_output_devices.clone(),
                    ..Default::default()
                };

                if let Some(client) = smtc.as_ref() {
                    if let Some((session, props)) = client.best_session() {
                        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionPlaybackStatus;

                        let playing = session
                            .GetPlaybackInfo()
                            .ok()
                            .and_then(|info| info.PlaybackStatus().ok())
                            .is_some_and(|st| {
                                st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
                            });

                        let source_app = session
                            .SourceAppUserModelId()
                            .ok()
                            .map(|h| normalize_source_app_label(&h.to_string_lossy()))
                            .unwrap_or_else(|| "Windows Media".to_string());

                        let title = props
                            .as_ref()
                            .and_then(|p| p.Title().ok())
                            .map(|h| h.to_string_lossy().trim().to_string())
                            .unwrap_or_default();
                        let artist = props
                            .as_ref()
                            .and_then(|p| p.Artist().ok())
                            .map(|h| h.to_string_lossy().trim().to_string())
                            .unwrap_or_default();
                        let album = props
                            .as_ref()
                            .and_then(|p| p.AlbumTitle().ok())
                            .map(|h| h.to_string_lossy().trim().to_string())
                            .unwrap_or_default();

                        let (position_sec, duration_sec) = session
                            .GetTimelineProperties()
                            .ok()
                            .map(|tl| {
                                let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
                                let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
                                let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
                                let updated =
                                    tl.LastUpdatedTime().map(|dt| dt.UniversalTime).unwrap_or(0);
                                let now_ft = current_filetime_100ns();
                                compute_timeline_secs(start, end, pos, updated, now_ft, playing)
                            })
                            .unwrap_or((0, 0));

                        let has_meta = !title.is_empty() || !artist.is_empty() || !album.is_empty();
                        let current_key: TrackArtKey =
                            (title.clone(), artist.clone(), album.clone());

                        // Drain finished background artwork decode
                        if let Some((art_key, art)) =
                            pending_art.lock().ok().and_then(|mut slot| slot.take())
                        {
                            if art_key == current_key {
                                cached_art = Some(art);
                            }
                        }

                        let key_changed = cached_art_key.as_ref() != Some(&current_key);
                        if !has_meta {
                            cached_art_key = None;
                            cached_art = None;
                            art_retry_count = 0;
                        } else {
                            if key_changed {
                                cached_art_key = Some(current_key.clone());
                                cached_art = None;
                                art_retry_count = 0;
                                next_art_retry = tick;
                                art_decoding.store(false, Ordering::SeqCst);
                            }

                            if cached_art.is_none() && art_retry_count < 3 && tick >= next_art_retry
                            {
                                if let Some(p) = props {
                                    if art_decoding
                                        .compare_exchange(
                                            false,
                                            true,
                                            Ordering::AcqRel,
                                            Ordering::Acquire,
                                        )
                                        .is_ok()
                                    {
                                        art_retry_count = art_retry_count.saturating_add(1);
                                        next_art_retry = tick + Duration::from_secs(1);
                                        let flag = Arc::clone(&art_decoding);
                                        let pending_slot = Arc::clone(&pending_art);
                                        let key_bg = current_key.clone();
                                        let tx_wake = cmd_tx.clone();
                                        let _ = std::thread::Builder::new()
                                            .name("luixiang-art-decode".to_string())
                                            .spawn(move || {
                                                let _guard = ActiveFlagGuard(flag);
                                                let com_ok = unsafe {
                                                    use windows::Win32::System::Com::{
                                                        CoInitializeEx, COINIT_MULTITHREADED,
                                                    };
                                                    CoInitializeEx(None, COINIT_MULTITHREADED)
                                                        .is_ok()
                                                };
                                                let deadline =
                                                    Instant::now() + Duration::from_secs(6);
                                                let decoded = decode_smtc_thumbnail_to_jpeg(&p);
                                                if Instant::now() < deadline {
                                                    if let Some(art) = decoded {
                                                        if let Ok(mut slot) = pending_slot.lock() {
                                                            *slot = Some((key_bg, art));
                                                        }
                                                        let _ = tx_wake.send(WorkerCommand::WakePoll);
                                                    }
                                                }
                                                if com_ok {
                                                    unsafe {
                                                        windows::Win32::System::Com::CoUninitialize();
                                                    }
                                                }
                                            });
                                    }
                                }
                            }
                        }

                        // Lyrics cache lookup / background fetch (never caches transient errors)
                        let (lyrics, lyrics_status, active_idx) = if !title.is_empty() {
                            let artist_opt = if artist.is_empty() {
                                None
                            } else {
                                Some(artist.clone())
                            };
                            let lkey: LyricsKey = (title.clone(), artist_opt.clone());
                            let cached_l = lyrics_cache
                                .lock()
                                .ok()
                                .and_then(|g| g.get(&lkey).cloned());
                            if let Some(found) = cached_l {
                                if found.lines.is_empty() {
                                    (Vec::new(), "unavailable".to_string(), None)
                                } else {
                                    let idx = active_lyric_index(
                                        &found.lines,
                                        position_sec,
                                        found.is_synced,
                                    );
                                    let status = if found.is_synced { "synced" } else { "plain" };
                                    (found.lines, status.to_string(), idx)
                                }
                            } else {
                                let in_cooldown = lyrics_retry_after
                                    .lock()
                                    .ok()
                                    .and_then(|g| g.get(&lkey).copied())
                                    .is_some_and(|retry_at| tick < retry_at);
                                let already = lyrics_fetching
                                    .lock()
                                    .ok()
                                    .map(|g| g.contains(&lkey))
                                    .unwrap_or(true);
                                if !already && !in_cooldown {
                                    if let Ok(mut g) = lyrics_fetching.lock() {
                                        g.insert(lkey.clone());
                                    }
                                    let cache_bg = Arc::clone(&lyrics_cache);
                                    let order_bg = Arc::clone(&lyrics_order);
                                    let retry_bg = Arc::clone(&lyrics_retry_after);
                                    let tx_wake = cmd_tx.clone();
                                    let guard_bg = LyricsFetchGuard {
                                        fetching: Arc::clone(&lyrics_fetching),
                                        key: Some(lkey.clone()),
                                    };
                                    let title_bg = title.clone();
                                    let artist_bg = artist_opt;
                                    let dur_bg = duration_sec;
                                    let _ = std::thread::Builder::new()
                                        .name("luixiang-lyrics-fetch".to_string())
                                        .spawn(move || {
                                            let _guard = guard_bg;
                                            match fetch_synced_lyrics(
                                                &title_bg,
                                                artist_bg.as_deref(),
                                                dur_bg,
                                            ) {
                                                Ok(result) => {
                                                    if let Ok(mut retries) = retry_bg.lock() {
                                                        retries.remove(&(
                                                            title_bg.clone(),
                                                            artist_bg.clone(),
                                                        ));
                                                    }
                                                    if let Ok(mut cache) = cache_bg.lock() {
                                                        if cache.len() >= LYRICS_CACHE_CAP {
                                                            if let Ok(mut order) = order_bg.lock() {
                                                                if let Some(oldest) =
                                                                    order.pop_front()
                                                                {
                                                                    cache.remove(&oldest);
                                                                }
                                                            }
                                                        }
                                                        let k = (title_bg, artist_bg);
                                                        cache.insert(k.clone(), result);
                                                        if let Ok(mut order) = order_bg.lock() {
                                                            order.push_back(k);
                                                        }
                                                    }
                                                }
                                                Err(_) => {
                                                    if let Ok(mut retries) = retry_bg.lock() {
                                                        retries.insert(
                                                            (title_bg, artist_bg),
                                                            Instant::now()
                                                                + Duration::from_secs(10),
                                                        );
                                                    }
                                                }
                                            }
                                            let _ = tx_wake.send(WorkerCommand::WakePoll);
                                        });
                                }
                                (Vec::new(), "loading".to_string(), None)
                            }
                        } else {
                            (Vec::new(), "idle".to_string(), None)
                        };

                        np = GsmtcNowPlayingDto {
                            active: !title.is_empty(),
                            title,
                            artist,
                            album,
                            source_app,
                            is_playing: playing,
                            position_sec,
                            duration_sec,
                            artwork_data_url: cached_art.as_ref().map(|a| a.data_url.clone()),
                            artwork_hash: cached_art.as_ref().map(|a| a.hash.clone()),
                            dominant_color_hex: cached_art
                                .as_ref()
                                .map(|a| a.dominant_hex.clone()),
                            volume: master_volume,
                            is_muted: master_muted,
                            lyrics,
                            lyrics_status,
                            active_lyric_index: active_idx,
                            output_device: current_output_device.clone(),
                            available_output_devices: available_output_devices.clone(),
                        };
                    } else {
                        cached_art_key = None;
                        cached_art = None;
                    }
                }

                media_active = np.active;
                media_playing = np.is_playing;

                if let Ok(mut guard) = shared_snapshot.write() {
                    guard.now_playing = np.clone();
                }

                let emission_kind = classify_media_change(last_emitted_np.as_ref(), &np);
                match emission_kind {
                    MediaEmissionKind::None => {}
                    MediaEmissionKind::Full => {
                        last_emitted_np = Some(np.clone());
                        events.emit_json("media:updated", serde_json::json!(np));
                        let receiver_count = android_outbound_tx.receiver_count();
                        if let Some(ws_json) =
                            maybe_build_media_ws_json(&np, emission_kind, receiver_count)
                        {
                            let _ = android_outbound_tx.send(ws_json);
                        }
                    }
                    MediaEmissionKind::PositionTick => {
                        last_emitted_np = Some(np.clone());
                        let tick_dto = MediaPositionTickDto {
                            position_sec: np.position_sec,
                            duration_sec: np.duration_sec,
                            active_lyric_index: np.active_lyric_index,
                        };
                        events.emit_json("media:position", serde_json::json!(tick_dto));
                        let receiver_count = android_outbound_tx.receiver_count();
                        if let Some(ws_json) =
                            maybe_build_media_ws_json(&np, emission_kind, receiver_count)
                        {
                            let _ = android_outbound_tx.send(ws_json);
                        }
                    }
                }
            }
            let (smtc_interval, _) =
                compute_poll_intervals(media_active, media_playing, has_active_audio_sessions);
            next_smtc_poll = tick + smtc_interval;
        }
    }

    // Release COM objects explicitly before CoUninitialize on the MTA worker thread.
    drop(wasapi_poller);
    #[cfg(windows)]
    {
        drop(pending_smtc_op);
        drop(smtc);
        if _com_init_ok {
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lyrics_client::LyricLineDto;

    #[cfg(windows)]
    #[test]
    fn encodes_bgra_to_jpeg_data_url_via_winrt_bitmap_encoder() {
        use base64::Engine as _;
        use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

        let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
        let w = 64u32;
        let h = 64u32;
        let mut bgra = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..(w * h) {
            // Vivid crimson BGRA pixel (R=228, G=38, B=74, A=255)
            bgra.extend_from_slice(&[74, 38, 228, 255]);
        }

        let decoded = encode_bgra_to_data_url(&bgra, w, h).expect("WinRT JPEG artwork encode");
        assert!(
            decoded.data_url.starts_with("data:image/jpeg;base64,"),
            "expected JPEG data URL, got prefix {}",
            &decoded.data_url[..decoded.data_url.len().min(32)]
        );
        let b64_payload = decoded
            .data_url
            .strip_prefix("data:image/jpeg;base64,")
            .unwrap();
        let raw_jpeg = base64::engine::general_purpose::STANDARD
            .decode(b64_payload)
            .expect("valid base64");
        assert!(raw_jpeg.len() > 200);
        assert_eq!(&raw_jpeg[..2], &[0xFF, 0xD8], "valid JPEG SOI header");
        assert_eq!(decoded.dominant_hex, "#E4264A");

        if com_ok {
            unsafe {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn timeline_interpolates_when_playing_and_freezes_when_paused() {
        let start = 0;
        let end = 240 * TICKS_PER_SEC;
        let pos = 30 * TICKS_PER_SEC;
        let updated = 1_000 * TICKS_PER_SEC;
        let now = 1_015 * TICKS_PER_SEC;

        assert_eq!(
            compute_timeline_secs(start, end, pos, updated, now, false),
            (30, 240)
        );
        assert_eq!(
            compute_timeline_secs(start, end, pos, updated, now, true),
            (45, 240)
        );
    }

    #[test]
    fn center_square_crop_bounds_handles_landscape_portrait_and_square() {
        assert_eq!(center_square_crop_bounds(1920, 1080), (420, 0, 1080, 1080));
        assert_eq!(center_square_crop_bounds(720, 1280), (0, 280, 720, 720));
        assert_eq!(center_square_crop_bounds(128, 128), (0, 0, 128, 128));
    }

    #[test]
    fn extract_dominant_color_picks_vibrant_hues_and_falls_back_on_dark() {
        let make_bgra = |r: u8, g: u8, b: u8, count: usize| -> Vec<u8> {
            let mut buf = Vec::with_capacity(count * 4);
            for _ in 0..count {
                buf.extend_from_slice(&[b, g, r, 255]);
            }
            buf
        };

        let mut blue_with_dark = make_bgra(10, 10, 14, 12);
        blue_with_dark.extend_from_slice(&make_bgra(38, 112, 232, 4));
        assert_eq!(extract_dominant_color(&blue_with_dark), (38, 112, 232));
        assert_eq!(rgb_to_hex((38, 112, 232)), "#2670E8");

        let dark = make_bgra(8, 8, 10, 16);
        assert_eq!(extract_dominant_color(&dark), DEFAULT_AMBIENT_RGB);
    }

    #[test]
    fn build_media_and_audio_ws_json_include_artwork_lyrics_and_filter_master() {
        let np = GsmtcNowPlayingDto {
            active: true,
            title: "Paper Sky".to_string(),
            artist: "Lumen Coast".to_string(),
            album: "Summer".to_string(),
            source_app: "Spotify".to_string(),
            is_playing: true,
            position_sec: 12,
            duration_sec: 210,
            artwork_data_url: Some("data:image/jpeg;base64,AAAA".to_string()),
            artwork_hash: Some("deadbeef".to_string()),
            dominant_color_hex: Some("#2670E8".to_string()),
            volume: 64,
            is_muted: false,
            lyrics: vec![LyricLineDto {
                timestamp_ms: 10_000,
                text: "Hello world".to_string(),
            }],
            lyrics_status: "synced".to_string(),
            active_lyric_index: Some(0),
            output_device: Some("Headphones (USB)".to_string()),
            available_output_devices: vec![
                "Headphones (USB)".to_string(),
                "Speakers (Realtek)".to_string(),
            ],
        };
        let media_json: serde_json::Value =
            serde_json::from_str(&build_media_ws_json(&np).unwrap()).unwrap();
        assert_eq!(media_json["source"], "Spotify");
        assert_eq!(media_json["albumArtUrl"], "data:image/jpeg;base64,AAAA");
        assert_eq!(media_json["volume"], 64);
        assert_eq!(media_json["lyrics"][0], "Hello world");
        assert_eq!(media_json["activeLyricIndex"], 0);
        assert_eq!(media_json["outputDevice"], "Headphones (USB)");
        assert_eq!(
            media_json["availableOutputDevices"],
            serde_json::json!(["Headphones (USB)", "Speakers (Realtek)"])
        );

        let sessions = vec![
            WasapiSessionDto {
                id: "master".to_string(),
                pid: 0,
                name: "Master Output".to_string(),
                channel: "output".to_string(),
                volume: 64,
                muted: false,
                accent: "#38BDF8".to_string(),
                glyph: "podcast".to_string(),
            },
            WasapiSessionDto {
                id: "mic".to_string(),
                pid: 0,
                name: "Microphone".to_string(),
                channel: "input".to_string(),
                volume: 80,
                muted: true,
                accent: "#34D399".to_string(),
                glyph: "mic".to_string(),
            },
            WasapiSessionDto {
                id: "pid-1234".to_string(),
                pid: 1234,
                name: "Spotify".to_string(),
                channel: "output".to_string(),
                volume: 90,
                muted: false,
                accent: "#1DB954".to_string(),
                glyph: "music".to_string(),
            },
        ];
        let audio_json: serde_json::Value =
            serde_json::from_str(&build_audio_mixer_ws_json(&sessions).unwrap()).unwrap();
        assert_eq!(audio_json["micVolume"], 80);
        assert_eq!(audio_json["isMicMuted"], true);
        let ch = audio_json["channels"].as_array().unwrap();
        assert_eq!(ch.len(), 1);
        assert_eq!(ch[0]["id"], "pid-1234");
    }

    #[test]
    fn classifies_media_position_ticks_vs_full_metadata_updates() {
        let base = GsmtcNowPlayingDto {
            active: true,
            title: "Paper Sky".to_string(),
            artist: "Lumen Coast".to_string(),
            album: "Summer".to_string(),
            source_app: "Spotify".to_string(),
            is_playing: true,
            position_sec: 12,
            duration_sec: 210,
            artwork_data_url: Some("data:image/jpeg;base64,AAAA".to_string()),
            artwork_hash: Some("deadbeef".to_string()),
            dominant_color_hex: Some("#2670E8".to_string()),
            volume: 64,
            is_muted: false,
            lyrics: vec![LyricLineDto {
                timestamp_ms: 10_000,
                text: "Hello world".to_string(),
            }],
            lyrics_status: "synced".to_string(),
            active_lyric_index: Some(0),
            output_device: None,
            available_output_devices: Vec::new(),
        };

        // First emission is always Full
        assert_eq!(classify_media_change(None, &base), MediaEmissionKind::Full);
        // Identical snapshot emits None
        assert_eq!(classify_media_change(Some(&base), &base), MediaEmissionKind::None);

        // Position or active lyric index change only -> PositionTick
        let mut tick_pos = base.clone();
        tick_pos.position_sec = 13;
        assert_eq!(
            classify_media_change(Some(&base), &tick_pos),
            MediaEmissionKind::PositionTick
        );

        let mut tick_lyric = base.clone();
        tick_lyric.active_lyric_index = Some(1);
        assert_eq!(
            classify_media_change(Some(&base), &tick_lyric),
            MediaEmissionKind::PositionTick
        );

        // Metadata, artwork, lyrics, playback state, or volume change -> Full
        let mut paused = base.clone();
        paused.is_playing = false;
        assert_eq!(classify_media_change(Some(&base), &paused), MediaEmissionKind::Full);

        let mut vol_changed = base.clone();
        vol_changed.volume = 70;
        assert_eq!(
            classify_media_change(Some(&base), &vol_changed),
            MediaEmissionKind::Full
        );

        let mut art_changed = base.clone();
        art_changed.artwork_hash = Some("cafebabe".to_string());
        assert_eq!(
            classify_media_change(Some(&base), &art_changed),
            MediaEmissionKind::Full
        );

        let mut title_changed = base.clone();
        title_changed.title = "Night Drive".to_string();
        assert_eq!(
            classify_media_change(Some(&base), &title_changed),
            MediaEmissionKind::Full
        );
    }

    #[test]
    fn tick_ws_json_omits_artwork_and_lyrics_and_skips_when_zero_receivers() {
        let np = GsmtcNowPlayingDto {
            active: true,
            title: "Paper Sky".to_string(),
            artist: "Lumen Coast".to_string(),
            album: "Summer".to_string(),
            source_app: "Spotify".to_string(),
            is_playing: true,
            position_sec: 42,
            duration_sec: 210,
            artwork_data_url: Some("data:image/jpeg;base64,HUGE_ARTWORK".to_string()),
            artwork_hash: Some("deadbeef".to_string()),
            dominant_color_hex: Some("#2670E8".to_string()),
            volume: 64,
            is_muted: false,
            lyrics: vec![LyricLineDto {
                timestamp_ms: 10_000,
                text: "Hello world".to_string(),
            }],
            lyrics_status: "synced".to_string(),
            active_lyric_index: Some(2),
            output_device: None,
            available_output_devices: Vec::new(),
        };

        // Zero Android receivers -> skip serialization completely
        assert!(maybe_build_media_ws_json(&np, MediaEmissionKind::Full, 0).is_none());
        assert!(maybe_build_media_ws_json(&np, MediaEmissionKind::PositionTick, 0).is_none());
        assert!(maybe_build_media_ws_json(&np, MediaEmissionKind::None, 1).is_none());

        let sessions = vec![WasapiSessionDto {
            id: "pid-1".to_string(),
            pid: 1,
            name: "Spotify".to_string(),
            channel: "output".to_string(),
            volume: 80,
            muted: false,
            accent: "#1DB954".to_string(),
            glyph: "music".to_string(),
        }];
        assert!(maybe_build_audio_mixer_ws_json(&sessions, 0).is_none());
        assert!(maybe_build_audio_mixer_ws_json(&sessions, 1).is_some());

        // With receiver connected, PositionTick omits albumArtUrl and lyrics
        let tick_raw = maybe_build_media_ws_json(&np, MediaEmissionKind::PositionTick, 1)
            .expect("position tick ws json");
        let tick_json: serde_json::Value = serde_json::from_str(&tick_raw).unwrap();
        assert_eq!(tick_json["type"], "media");
        assert_eq!(tick_json["positionSec"], 42);
        assert_eq!(tick_json["durationSec"], 210);
        assert_eq!(tick_json["activeLyricIndex"], 2);
        assert!(tick_json.get("albumArtUrl").is_none());
        assert!(tick_json.get("lyrics").is_none());

        // Full frame includes albumArtUrl and lyrics
        let full_raw =
            maybe_build_media_ws_json(&np, MediaEmissionKind::Full, 1).expect("full ws json");
        let full_json: serde_json::Value = serde_json::from_str(&full_raw).unwrap();
        assert_eq!(full_json["albumArtUrl"], "data:image/jpeg;base64,HUGE_ARTWORK");
        assert_eq!(full_json["lyrics"][0], "Hello world");
    }

    #[test]
    fn poll_intervals_apply_idle_backoff_when_inactive() {
        assert_eq!(
            compute_poll_intervals(true, true, true),
            (SMTC_POLL_INTERVAL, AUDIO_POLL_INTERVAL)
        );
        assert_eq!(
            compute_poll_intervals(true, false, false),
            (SMTC_PAUSED_POLL_INTERVAL, AUDIO_POLL_INTERVAL)
        );
        assert_eq!(
            compute_poll_intervals(false, false, true),
            (SMTC_PAUSED_POLL_INTERVAL, AUDIO_POLL_INTERVAL)
        );
        assert_eq!(
            compute_poll_intervals(false, false, false),
            (SMTC_IDLE_POLL_INTERVAL, AUDIO_IDLE_POLL_INTERVAL)
        );
        assert!(SMTC_IDLE_POLL_INTERVAL > SMTC_POLL_INTERVAL);
        assert!(AUDIO_IDLE_POLL_INTERVAL > AUDIO_POLL_INTERVAL);
        assert!(BRIGHTNESS_POLL_INTERVAL >= Duration::from_secs(30));
    }
}
