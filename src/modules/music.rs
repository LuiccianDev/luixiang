use std::sync::Arc;

use crate::config::AppLang;
use crate::modules::integrations::LyricLine;
use crate::platform::smtc::{AlbumArtwork, MediaSnapshot};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MusicState {
    pub playing: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub position_secs: u32,
    pub duration_secs: u32,
    pub lyrics_open: bool,
    pub muted: bool,
    pub lyrics: Vec<LyricLine>,
    pub artwork: Option<Arc<AlbumArtwork>>,
}

impl MusicState {
    pub fn display_title(&self) -> &str {
        self.display_title_for(AppLang::En)
    }

    pub fn display_title_for(&self, lang: AppLang) -> &str {
        self.title
            .as_deref()
            .unwrap_or(lang.tr("Not Playing", "Sin reproducción"))
    }

    pub fn display_subtitle(&self) -> Option<String> {
        match (&self.artist, &self.album) {
            (Some(artist), Some(album)) => Some(format!("{artist} · {album}")),
            (Some(artist), None) => Some(artist.clone()),
            (None, Some(album)) => Some(album.clone()),
            (None, None) => None,
        }
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    pub fn prev(&mut self) {
        self.position_secs = 0;
    }

    pub fn next(&mut self) {
        self.position_secs = 0;
    }

    pub fn toggle_lyrics(&mut self) {
        self.lyrics_open = !self.lyrics_open;
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn apply_smtc_snapshot(&mut self, snap: &MediaSnapshot) {
        let track_changed = self.title != snap.title || self.artist != snap.artist;
        self.playing = snap.playing;
        self.title = snap.title.clone();
        self.artist = snap.artist.clone();
        self.album = snap.album.clone();
        self.artwork = snap.artwork.clone();
        self.duration_secs = snap.duration_secs;
        self.position_secs = if snap.duration_secs > 0 {
            snap.position_secs.min(snap.duration_secs)
        } else {
            snap.position_secs
        };
        if track_changed {
            self.lyrics.clear();
        }
    }

    pub fn ambient_rgb(&self) -> (u8, u8, u8) {
        self.artwork
            .as_ref()
            .map(|a| a.dominant_rgb)
            .unwrap_or((126, 134, 146))
    }

    pub fn active_lyric_text(&self) -> Option<&str> {
        let idx = self.active_lyric_index()?;
        self.lyrics.get(idx).map(|line| line.text.as_str())
    }

    pub fn seek_ratio(&mut self, ratio: f32) -> u32 {
        let clamped = ratio.clamp(0.0, 1.0);
        let target = if self.duration_secs > 0 {
            ((self.duration_secs as f32) * clamped).round() as u32
        } else {
            0
        };
        self.position_secs = target.min(self.duration_secs);
        self.position_secs
    }

    pub fn has_lyrics(&self) -> bool {
        !self.lyrics.is_empty()
    }

    pub fn active_lyric_index(&self) -> Option<usize> {
        if self.lyrics.is_empty() {
            return None;
        }
        let pos_ms = (self.position_secs as u64) * 1000;
        let mut active = 0usize;
        for (idx, line) in self.lyrics.iter().enumerate() {
            if line.timestamp_ms <= pos_ms {
                active = idx;
            } else {
                break;
            }
        }
        Some(active)
    }

    pub fn seek_to_lyric(&mut self, index: usize) -> bool {
        let Some(line) = self.lyrics.get(index) else {
            return false;
        };
        let target = (line.timestamp_ms / 1000) as u32;
        self.position_secs = if self.duration_secs > 0 {
            target.min(self.duration_secs)
        } else {
            target
        };
        true
    }

    pub fn visible_lyric_window(&self, max_rows: usize) -> Vec<(usize, &LyricLine, bool)> {
        if self.lyrics.is_empty() || max_rows == 0 {
            return Vec::new();
        }
        let active = self.active_lyric_index().unwrap_or(0);
        let start = active.saturating_sub(1);
        let end = (start + max_rows).min(self.lyrics.len());
        (start..end)
            .map(|idx| (idx, &self.lyrics[idx], idx == active))
            .collect()
    }

    pub fn tick_second(&mut self) {
        if !self.playing || self.duration_secs == 0 {
            return;
        }
        if self.position_secs < self.duration_secs {
            self.position_secs += 1;
        } else {
            self.playing = false;
        }
    }

    pub fn progress_ratio(&self) -> f32 {
        if self.duration_secs == 0 {
            return 0.0;
        }
        (self.position_secs as f32 / self.duration_secs as f32).clamp(0.0, 1.0)
    }

    pub fn formatted_elapsed(&self) -> String {
        let mins = self.position_secs / 60;
        let secs = self.position_secs % 60;
        format!("{mins:02}:{secs:02}")
    }

    pub fn formatted_remaining(&self) -> String {
        let rem = self.duration_secs.saturating_sub(self.position_secs);
        let mins = rem / 60;
        let secs = rem % 60;
        format!("-{mins:02}:{secs:02}")
    }

    pub fn demo_artwork_tile(
        size: u32,
        top_rgb: (u8, u8, u8),
        bottom_rgb: (u8, u8, u8),
        orb_rgb: (u8, u8, u8),
        dominant_rgb: (u8, u8, u8),
    ) -> Arc<AlbumArtwork> {
        let mut bgra = vec![0u8; (size as usize) * (size as usize) * 4];
        let s_f = (size.saturating_sub(1)).max(1) as f32;
        let orb_cx = size as f32 * 0.36;
        let orb_cy = size as f32 * 0.56;
        let orb_r = size as f32 * 0.28;
        let ring_r = size as f32 * 0.36;

        for y in 0..size {
            let t = (y as f32) / s_f;
            let base_r = top_rgb.0 as f32 + (bottom_rgb.0 as f32 - top_rgb.0 as f32) * t;
            let base_g = top_rgb.1 as f32 + (bottom_rgb.1 as f32 - top_rgb.1 as f32) * t;
            let base_b = top_rgb.2 as f32 + (bottom_rgb.2 as f32 - top_rgb.2 as f32) * t;
            let rule_line = y % 9 == 4;

            for x in 0..size {
                let mut r = base_r;
                let mut g = base_g;
                let mut b = base_b;
                if rule_line {
                    r = (r * 0.90).clamp(0.0, 255.0);
                    g = (g * 0.92).clamp(0.0, 255.0);
                    b = (b * 0.95).clamp(0.0, 255.0);
                }

                let dx = x as f32 - orb_cx;
                let dy = y as f32 - orb_cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist <= orb_r {
                    let shade = 1.0 - (dist / orb_r) * 0.18;
                    r = orb_rgb.0 as f32 * shade;
                    g = orb_rgb.1 as f32 * shade;
                    b = orb_rgb.2 as f32 * shade;
                } else if (dist - ring_r).abs() <= 1.25 {
                    r = dominant_rgb.0 as f32;
                    g = dominant_rgb.1 as f32;
                    b = dominant_rgb.2 as f32;
                }

                let idx = ((y * size + x) as usize) * 4;
                bgra[idx] = b.round().clamp(0.0, 255.0) as u8;
                bgra[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
                bgra[idx + 2] = r.round().clamp(0.0, 255.0) as u8;
                bgra[idx + 3] = 255;
            }
        }

        Arc::new(AlbumArtwork {
            width: size,
            height: size,
            bgra,
            dominant_rgb,
        })
    }

    pub fn demo_synced_preview() -> Self {
        Self {
            playing: true,
            title: Some("Paper Sky".to_string()),
            artist: Some("Lumen Coast".to_string()),
            album: Some("Summ...".to_string()),
            position_secs: 179,
            duration_secs: 256,
            lyrics_open: true,
            muted: false,
            artwork: Some(Self::demo_artwork_tile(
                64,
                (232, 238, 248),
                (198, 218, 246),
                (59, 130, 246),
                (44, 112, 224),
            )),
            lyrics: vec![
                LyricLine {
                    timestamp_ms: 162_000,
                    text: "every wing a little song".to_string(),
                },
                LyricLine {
                    timestamp_ms: 175_000,
                    text: "that carries us along".to_string(),
                },
                LyricLine {
                    timestamp_ms: 192_000,
                    text: "across the quiet bay at dawn".to_string(),
                },
                LyricLine {
                    timestamp_ms: 210_000,
                    text: "until the harbor lights are gone".to_string(),
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_idle_and_active_music_timestamps() {
        let mut music = MusicState::default();
        assert_eq!(music.display_title(), "Not Playing");
        assert_eq!(music.formatted_elapsed(), "00:00");
        assert_eq!(music.formatted_remaining(), "-00:00");
        assert!(!music.has_lyrics());
        assert_eq!(music.active_lyric_index(), None);
        assert_eq!(music.active_lyric_text(), None);
        assert_eq!(music.ambient_rgb(), (126, 134, 146));

        music.title = Some("Local Track".to_string());
        music.duration_secs = 125;
        music.position_secs = 65;
        assert_eq!(music.formatted_elapsed(), "01:05");
        assert_eq!(music.formatted_remaining(), "-01:00");
        music.prev();
        assert_eq!(music.position_secs, 0);
    }

    #[test]
    fn synced_lyrics_highlight_and_seek_correctly() {
        let mut music = MusicState::demo_synced_preview();
        assert!(music.has_lyrics());
        assert_eq!(music.active_lyric_index(), Some(1));
        assert_eq!(music.active_lyric_text(), Some("that carries us along"));
        assert_eq!(music.ambient_rgb(), (44, 112, 224));
        assert_eq!(music.formatted_elapsed(), "02:59");
        assert_eq!(music.formatted_remaining(), "-01:17");

        assert!(music.seek_to_lyric(2));
        assert_eq!(music.position_secs, 192);
        assert_eq!(music.active_lyric_index(), Some(2));
        assert!(!music.seek_to_lyric(99));
    }

    #[test]
    fn smtc_snapshot_preserves_lyrics_on_same_track_and_clears_on_track_change() {
        let mut music = MusicState::demo_synced_preview();
        assert!(music.has_lyrics());

        let same_track = MediaSnapshot {
            available: true,
            playing: true,
            title: Some("Paper Sky".to_string()),
            artist: Some("Lumen Coast".to_string()),
            album: Some("Summer".to_string()),
            position_secs: 185,
            duration_secs: 256,
            artwork: music.artwork.clone(),
        };
        music.apply_smtc_snapshot(&same_track);
        assert!(music.has_lyrics());
        assert_eq!(music.position_secs, 185);
        assert_eq!(music.seek_ratio(0.5), 128);
        assert_eq!(music.position_secs, 128);

        let next_track = MediaSnapshot {
            available: true,
            playing: false,
            title: Some("Night Harbor".to_string()),
            artist: Some("Lumen Coast".to_string()),
            album: None,
            position_secs: 12,
            duration_secs: 200,
            artwork: None,
        };
        music.apply_smtc_snapshot(&next_track);
        assert!(!music.has_lyrics());
        assert!(!music.playing);
        assert!(music.artwork.is_none());
        assert_eq!(music.display_title(), "Night Harbor");
        assert_eq!(music.position_secs, 12);
    }
}
