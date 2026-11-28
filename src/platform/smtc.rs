use std::sync::Arc;

use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapBounds, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat,
    BitmapTransform, ColorManagementMode, ExifOrientationMode,
};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession, GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionMediaProperties,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;

const TICKS_PER_SEC: i64 = 10_000_000;
const ARTWORK_TARGET_SIZE: u32 = 128;
const DEFAULT_AMBIENT_RGB: (u8, u8, u8) = (132, 140, 152);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumArtwork {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
    pub dominant_rgb: (u8, u8, u8),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MediaSnapshot {
    pub available: bool,
    pub playing: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub position_secs: u32,
    pub duration_secs: u32,
    pub artwork: Option<Arc<AlbumArtwork>>,
}

pub fn center_square_crop_bounds(width: u32, height: u32) -> (u32, u32, u32, u32) {
    let side = width.min(height);
    let x = (width - side) / 2;
    let y = (height - side) / 2;
    (x, y, side, side)
}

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

fn decode_smtc_thumbnail(
    props: &GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<Arc<AlbumArtwork>> {
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.get().ok()?;
    let pw = decoder.PixelWidth().ok()?;
    let ph = decoder.PixelHeight().ok()?;
    if pw == 0 || ph == 0 {
        return None;
    }

    // WinRT applies BitmapTransform::Bounds after ScaledWidth/ScaledHeight, so scale the shorter edge first.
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
    if bgra.len() != (bw as usize) * (bh as usize) * 4 {
        return None;
    }
    let dominant_rgb = extract_dominant_color(&bgra);

    Some(Arc::new(AlbumArtwork {
        width: bw,
        height: bh,
        bgra,
        dominant_rgb,
    }))
}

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

    // SMTC snapshots freeze Position at LastUpdatedTime, so active playback needs live interpolation.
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

fn current_filetime_100ns() -> i64 {
    let ft: FILETIME = unsafe { GetSystemTimeAsFileTime() };
    ((ft.dwHighDateTime as i64) << 32) | (ft.dwLowDateTime as u32 as i64)
}

fn non_empty(raw: String) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

type TrackArtKey = (Option<String>, Option<String>, Option<String>);

pub struct SmtcClient {
    manager: GlobalSystemMediaTransportControlsSessionManager,
    cached_art_key: Option<TrackArtKey>,
    cached_art: Option<Arc<AlbumArtwork>>,
}

impl SmtcClient {
    pub fn init() -> Option<Self> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .ok()?
            .get()
            .ok()?;
        Some(Self {
            manager,
            cached_art_key: None,
            cached_art: None,
        })
    }

    fn current_session(&self) -> Option<GlobalSystemMediaTransportControlsSession> {
        self.manager.GetCurrentSession().ok()
    }

    pub fn snapshot(&mut self) -> MediaSnapshot {
        let Some(session) = self.current_session() else {
            self.cached_art_key = None;
            self.cached_art = None;
            return MediaSnapshot {
                available: true,
                ..Default::default()
            };
        };

        let playing = session
            .GetPlaybackInfo()
            .ok()
            .and_then(|info| info.PlaybackStatus().ok())
            .is_some_and(|status| {
                status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
            });

        let props = session
            .TryGetMediaPropertiesAsync()
            .ok()
            .and_then(|op| op.get().ok());

        let (title, artist, album) = props
            .as_ref()
            .map(|p| {
                let title = p.Title().ok().and_then(|s| non_empty(s.to_string()));
                let artist = p.Artist().ok().and_then(|s| non_empty(s.to_string()));
                let album = p.AlbumTitle().ok().and_then(|s| non_empty(s.to_string()));
                (title, artist, album)
            })
            .unwrap_or((None, None, None));

        let art_key = (title.clone(), artist.clone(), album.clone());
        let has_meta = title.is_some() || artist.is_some() || album.is_some();
        let key_changed = self.cached_art_key.as_ref() != Some(&art_key);
        // Browsers often publish YouTube/media titles slightly before the thumbnail stream attaches.
        if key_changed || (self.cached_art.is_none() && has_meta) {
            self.cached_art = if has_meta {
                props.as_ref().and_then(decode_smtc_thumbnail)
            } else {
                None
            };
            self.cached_art_key = Some(art_key);
        }

        let (position_secs, duration_secs) = session
            .GetTimelineProperties()
            .ok()
            .map(|tl| {
                let start = tl.StartTime().map(|t| t.Duration).unwrap_or(0);
                let end = tl.EndTime().map(|t| t.Duration).unwrap_or(0);
                let pos = tl.Position().map(|t| t.Duration).unwrap_or(0);
                let updated = tl.LastUpdatedTime().map(|dt| dt.UniversalTime).unwrap_or(0);
                let now = current_filetime_100ns();
                compute_timeline_secs(start, end, pos, updated, now, playing)
            })
            .unwrap_or((0, 0));

        MediaSnapshot {
            available: true,
            playing,
            title,
            artist,
            album,
            position_secs,
            duration_secs,
            artwork: self.cached_art.clone(),
        }
    }

    pub fn toggle_play_pause(&self) -> bool {
        self.current_session()
            .and_then(|s| s.TryTogglePlayPauseAsync().ok())
            .and_then(|op| op.get().ok())
            .unwrap_or(false)
    }

    pub fn skip_previous(&self) -> bool {
        self.current_session()
            .and_then(|s| s.TrySkipPreviousAsync().ok())
            .and_then(|op| op.get().ok())
            .unwrap_or(false)
    }

    pub fn skip_next(&self) -> bool {
        self.current_session()
            .and_then(|s| s.TrySkipNextAsync().ok())
            .and_then(|op| op.get().ok())
            .unwrap_or(false)
    }

    pub fn seek_seconds(&self, secs: u32) -> bool {
        let Some(session) = self.current_session() else {
            return false;
        };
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

        let mut target = start.saturating_add((secs as i64).saturating_mul(TICKS_PER_SEC));
        if end > start {
            target = target.clamp(start, end);
        }
        session
            .TryChangePlaybackPositionAsync(target)
            .ok()
            .and_then(|op| op.get().ok())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn timeline_clamps_to_bounds_and_handles_offset_and_skew() {
        let start = 10 * TICKS_PER_SEC;
        let end = 110 * TICKS_PER_SEC;
        let pos = 105 * TICKS_PER_SEC;
        let updated = 2_000 * TICKS_PER_SEC;
        let now = 2_050 * TICKS_PER_SEC;

        assert_eq!(
            compute_timeline_secs(start, end, pos, updated, now, true),
            (100, 100)
        );
        assert_eq!(
            compute_timeline_secs(start, end, 0, updated, updated - TICKS_PER_SEC, true),
            (0, 100)
        );
        assert_eq!(
            compute_timeline_secs(start, end, 40 * TICKS_PER_SEC, 0, now, true),
            (30, 100)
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

        let pink = make_bgra(236, 92, 168, 16);
        assert_eq!(extract_dominant_color(&pink), (236, 92, 168));

        let dark = make_bgra(8, 8, 10, 16);
        assert_eq!(extract_dominant_color(&dark), DEFAULT_AMBIENT_RGB);
    }
}
