use crate::config::Settings;
use crate::modules::{AppModules, MusicState, WaterViewMode};
use crate::platform::{BatteryStatus, LocalClock, MonitorInfo};
use crate::ui::layout::UiAction;
use crate::ui::renderer::{NotchRenderer, NotchVisualStyle, RenderMotion};
use crate::ui::settings_state::SettingsSection;
use crate::ui::settings_window::SettingsRenderer;
use crate::ui::state::{NotchMode, NotchPage, NotchPopup};

use std::fs;
use std::path::{Path, PathBuf};

const BACKDROP_R: u8 = 0x1B;
const BACKDROP_G: u8 = 0x1C;
const BACKDROP_B: u8 = 0x20;
const PAD_X: u32 = 40;
const PAD_BOTTOM: u32 = 40;

pub fn export_all_previews(dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(dir).map_err(|e| format!("failed to create preview dir: {e}"))?;

    let mut renderer =
        NotchRenderer::new().map_err(|e| format!("failed to initialize Direct2D renderer: {e}"))?;
    let mut settings_renderer = SettingsRenderer::new()
        .map_err(|e| format!("failed to initialize Settings Direct2D renderer: {e}"))?;
    let settings = Settings::default();
    let mut modules = AppModules::load(None, &settings);
    modules.water.consumed_ml = 45;

    let clock = LocalClock::from_parts(2026, 11, 5, 27, 21, 53);
    let battery = BatteryStatus {
        percent: Some(70),
        ac_connected: true,
    };

    let mut written = Vec::with_capacity(27);
    let sample_monitors = vec![
        MonitorInfo {
            index: 0,
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
            is_primary: true,
        },
        MonitorInfo {
            index: 1,
            left: 1920,
            top: 0,
            right: 3840,
            bottom: 1080,
            is_primary: false,
        },
    ];
    let default_style = NotchVisualStyle::from(&settings);
    let mut render_notch = |filename: &str,
                            mode: &NotchMode,
                            dock_open: bool,
                            hovered: Option<UiAction>,
                            mods: &AppModules,
                            bat: BatteryStatus,
                            clk: LocalClock,
                            style: NotchVisualStyle|
     -> Result<PathBuf, String> {
        let (tw, th) = mode.target_size_full(mods.music.lyrics_open, false, dock_open);
        let (w, h, bgra) = renderer
            .render_to_bgra(
                tw as u32,
                th as u32,
                mode,
                dock_open,
                RenderMotion::settled(dock_open),
                hovered,
                mods,
                bat,
                clk,
                style,
            )
            .ok_or_else(|| format!("render failed for {filename}"))?;
        let (out_w, out_h, rgba) = composite_over_backdrop(w, h, &bgra, 0);
        let png = encode_png_rgba(out_w, out_h, &rgba);
        let path = dir.join(filename);
        fs::write(&path, png).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        Ok(path)
    };

    written.push(render_notch(
        "01_collapsed.png",
        &NotchMode::Collapsed,
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "02_idle_mascot.png",
        &NotchMode::IdleMascot,
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "03_charging_popup.png",
        &NotchMode::Popup(NotchPopup::Charging {
            percent: 70,
            connected: true,
        }),
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "04_music.png",
        &NotchMode::Expanded {
            page: NotchPage::Music,
        },
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "05_pomodoro.png",
        &NotchMode::Expanded {
            page: NotchPage::Pomodoro,
        },
        false,
        Some(UiAction::NextPage),
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "06_water.png",
        &NotchMode::Expanded {
            page: NotchPage::Water,
        },
        false,
        Some(UiAction::NextPage),
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "07_shelf.png",
        &NotchMode::Expanded {
            page: NotchPage::Shelf,
        },
        false,
        Some(UiAction::NextPage),
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "08_todolist.png",
        &NotchMode::Expanded {
            page: NotchPage::TodoList,
        },
        false,
        Some(UiAction::NextPage),
        &modules,
        battery,
        clock,
        default_style,
    )?);
    written.push(render_notch(
        "09_water_dock_hover.png",
        &NotchMode::Expanded {
            page: NotchPage::Water,
        },
        true,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);

    let settings_cases: [(&str, SettingsSection); 2] = [
        ("10_settings_general.png", SettingsSection::General),
        ("11_settings_services.png", SettingsSection::AskLuixiang),
    ];
    for (filename, section) in settings_cases {
        let (w, h, bgra) = settings_renderer
            .render_to_bgra(
                section,
                None,
                &settings,
                &modules.water,
                &modules.services,
                &sample_monitors,
            )
            .ok_or_else(|| format!("settings render failed for {filename}"))?;
        let (out_w, out_h, rgba) = composite_over_backdrop(w, h, &bgra, PAD_BOTTOM);
        let png = encode_png_rgba(out_w, out_h, &rgba);
        let path = dir.join(filename);
        fs::write(&path, png).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        written.push(path);
    }

    let mut lyrics_modules = AppModules::load(None, &settings);
    lyrics_modules.music = MusicState::demo_synced_preview();
    written.push(render_notch(
        "12_music_lyrics_split.png",
        &NotchMode::Expanded {
            page: NotchPage::Music,
        },
        false,
        None,
        &lyrics_modules,
        battery,
        clock,
        default_style,
    )?);

    let mut water_chart_modules = AppModules::load(None, &settings);
    water_chart_modules.water.consumed_ml = 1500;
    water_chart_modules.water.view_mode = WaterViewMode::HourlyChart;
    water_chart_modules.water.hourly_ml = [300, 190, 190, 150, 150, 200, 200, 190];
    written.push(render_notch(
        "13_water_hourly_chart.png",
        &NotchMode::Expanded {
            page: NotchPage::Water,
        },
        false,
        Some(UiAction::NextPage),
        &water_chart_modules,
        battery,
        clock,
        default_style,
    )?);

    let mut widget_modules = AppModules::load(None, &settings);
    widget_modules.todo.add("Weekly sync, 11:00");
    widget_modules.todo.add("Review release checklist");
    widget_modules.todo.add("Prepare demo slides");
    let widget_battery = BatteryStatus {
        percent: Some(82),
        ac_connected: true,
    };
    written.push(render_notch(
        "15_widgets.png",
        &NotchMode::Expanded {
            page: NotchPage::Widgets,
        },
        false,
        Some(UiAction::NextPage),
        &widget_modules,
        widget_battery,
        clock,
        default_style,
    )?);

    let mut todo_pop_modules = AppModules::load(None, &settings);
    todo_pop_modules.todo.add("Revise the report");
    todo_pop_modules.todo.add("Reply to Dina");
    todo_pop_modules.todo.add("Post weekly update");
    todo_pop_modules.todo.add("Sync release notes");
    todo_pop_modules.todo.add("Archive old drafts");
    let _ = todo_pop_modules.todo.toggle(0);
    let _ = todo_pop_modules.todo.toggle(1);
    let _ = todo_pop_modules.todo.toggle(2);
    let _ = todo_pop_modules.todo.toggle(3);
    written.push(render_notch(
        "16_todolist_populated.png",
        &NotchMode::Expanded {
            page: NotchPage::TodoList,
        },
        false,
        Some(UiAction::PrevPage),
        &todo_pop_modules,
        battery,
        clock,
        default_style,
    )?);

    written.push(render_notch(
        "17_headphones_popup.png",
        &NotchMode::Popup(NotchPopup::Headphones {
            name: "AirBuds Pro".to_string(),
            percent: 70,
        }),
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);

    written.push(render_notch(
        "18_notification_popup.png",
        &NotchMode::Popup(NotchPopup::Notification {
            app: "Messages".to_string(),
            title: "Luixiang".to_string(),
            body: "Hello, Luixiang!".to_string(),
        }),
        false,
        None,
        &modules,
        battery,
        clock,
        default_style,
    )?);

    let extra_settings: [(&str, SettingsSection); 5] = [
        ("19_settings_display.png", SettingsSection::Display),
        ("20_settings_appearance.png", SettingsSection::Appearance),
        ("21_settings_widgets.png", SettingsSection::Widgets),
        ("22_settings_ask_luixiang.png", SettingsSection::AskLuixiang),
        ("23_settings_hud.png", SettingsSection::HudAndPopups),
    ];
    for (filename, section) in extra_settings {
        let (w, h, bgra) = settings_renderer
            .render_to_bgra(
                section,
                None,
                &settings,
                &modules.water,
                &modules.services,
                &sample_monitors,
            )
            .ok_or_else(|| format!("settings render failed for {filename}"))?;
        let (out_w, out_h, rgba) = composite_over_backdrop(w, h, &bgra, PAD_BOTTOM);
        let png = encode_png_rgba(out_w, out_h, &rgba);
        let path = dir.join(filename);
        fs::write(&path, png).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        written.push(path);
    }

    let mut ask_modules = AppModules::load(None, &settings);
    ask_modules.ask.draft = "Summarize today's focus plan".to_string();
    ask_modules.ask.last_prompt = Some("What is the Pomodoro technique?".to_string());
    ask_modules.ask.last_response = Some(
        "Work in focused 25-minute intervals separated by 5-minute breaks, taking a longer 15-minute rest after four sessions.".to_string(),
    );
    written.push(render_notch(
        "24_ask_luixiang_notch.png",
        &NotchMode::AskLuixiang,
        false,
        None,
        &ask_modules,
        battery,
        clock,
        default_style,
    )?);

    let mut art_music_modules = AppModules::load(None, &settings);
    art_music_modules.music.playing = true;
    art_music_modules.music.title = Some("Night Lotus".to_string());
    art_music_modules.music.artist = Some("Kurogane Synth".to_string());
    art_music_modules.music.position_secs = 84;
    art_music_modules.music.duration_secs = 218;
    art_music_modules.music.artwork = Some(MusicState::demo_artwork_tile(
        64,
        (72, 26, 114),
        (188, 62, 134),
        (232, 108, 178),
        (192, 72, 152),
    ));
    written.push(render_notch(
        "25_music_artwork_glow.png",
        &NotchMode::Expanded {
            page: NotchPage::Music,
        },
        false,
        None,
        &art_music_modules,
        battery,
        clock,
        default_style,
    )?);

    let mut collapsed_lyrics_modules = AppModules::load(None, &settings);
    collapsed_lyrics_modules.music = MusicState::demo_synced_preview();
    written.push(render_notch(
        "26_collapsed_lyrics_pill.png",
        &NotchMode::Collapsed,
        false,
        None,
        &collapsed_lyrics_modules,
        battery,
        clock,
        default_style,
    )?);

    let (w, h, bgra) = settings_renderer
        .render_to_bgra(
            SettingsSection::About,
            None,
            &settings,
            &modules.water,
            &modules.services,
            &sample_monitors,
        )
        .ok_or_else(|| "settings render failed for 27_settings_about.png".to_string())?;
    let (out_w, out_h, rgba) = composite_over_backdrop(w, h, &bgra, PAD_BOTTOM);
    let png = encode_png_rgba(out_w, out_h, &rgba);
    let about_path = dir.join("27_settings_about.png");
    fs::write(&about_path, png)
        .map_err(|e| format!("failed to write {}: {e}", about_path.display()))?;
    written.push(about_path);

    let mut settings_es = settings.clone();
    settings_es.language = 1;
    let (w, h, bgra) = settings_renderer
        .render_to_bgra(
            SettingsSection::General,
            None,
            &settings_es,
            &modules.water,
            &modules.services,
            &sample_monitors,
        )
        .ok_or_else(|| "settings render failed for 28_settings_general_es.png".to_string())?;
    let (out_w, out_h, rgba) = composite_over_backdrop(w, h, &bgra, PAD_BOTTOM);
    let png = encode_png_rgba(out_w, out_h, &rgba);
    let es_path = dir.join("28_settings_general_es.png");
    fs::write(&es_path, png)
        .map_err(|e| format!("failed to write {}: {e}", es_path.display()))?;
    written.push(es_path);

    Ok(written)
}

pub fn composite_over_backdrop(
    width: u32,
    height: u32,
    bgra_premul: &[u8],
    pad_top: u32,
) -> (u32, u32, Vec<u8>) {
    let out_w = width + PAD_X * 2;
    let out_h = height + pad_top + PAD_BOTTOM;
    let mut out = vec![0u8; (out_w as usize) * (out_h as usize) * 4];

    for px in out.chunks_exact_mut(4) {
        px[0] = BACKDROP_R;
        px[1] = BACKDROP_G;
        px[2] = BACKDROP_B;
        px[3] = 255;
    }

    for y in 0..height {
        for x in 0..width {
            let src_idx = ((y * width + x) as usize) * 4;
            let b = bgra_premul[src_idx] as u32;
            let g = bgra_premul[src_idx + 1] as u32;
            let r = bgra_premul[src_idx + 2] as u32;
            let a = bgra_premul[src_idx + 3] as u32;

            let inv_a = 255 - a;
            let out_r = (r + (BACKDROP_R as u32 * inv_a + 127) / 255).min(255) as u8;
            let out_g = (g + (BACKDROP_G as u32 * inv_a + 127) / 255).min(255) as u8;
            let out_b = (b + (BACKDROP_B as u32 * inv_a + 127) / 255).min(255) as u8;

            let dst_idx = (((y + pad_top) * out_w + (x + PAD_X)) as usize) * 4;
            out[dst_idx] = out_r;
            out[dst_idx + 1] = out_g;
            out[dst_idx + 2] = out_b;
            out[dst_idx + 3] = 255;
        }
    }

    (out_w, out_h, out)
}

pub fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let stride = (width as usize) * 4;
    let mut raw = Vec::with_capacity((stride + 1) * (height as usize));
    for row in 0..(height as usize) {
        raw.push(0);
        let start = row * stride;
        raw.extend_from_slice(&rgba[start..start + stride]);
    }

    let zlib = zlib_stored(&raw);

    let mut out = Vec::with_capacity(zlib.len() + 64);
    out.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    write_chunk(&mut out, *b"IHDR", &ihdr);
    write_chunk(&mut out, *b"IDAT", &zlib);
    write_chunk(&mut out, *b"IEND", &[]);
    out
}

fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let max_block = 65535usize;
    let blocks = data.len().div_ceil(max_block).max(1);
    let mut out = Vec::with_capacity(2 + data.len() + blocks * 5 + 4);
    out.push(0x78);
    out.push(0x01);

    let mut offset = 0usize;
    loop {
        let remaining = data.len().saturating_sub(offset);
        let chunk_len = remaining.min(max_block);
        let is_final = offset + chunk_len >= data.len();
        out.push(u8::from(is_final));
        let len = chunk_len as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(&data[offset..offset + chunk_len]);
        offset += chunk_len;
        if is_final {
            break;
        }
    }

    let adler = adler32(data);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn write_chunk(out: &mut Vec<u8>, tag: [u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&tag);
    out.extend_from_slice(data);
    let crc = crc32_tag_and_data(&tag, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

fn crc32_tag_and_data(tag: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in tag.iter().chain(data.iter()) {
        crc ^= byte as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_encoder_writes_valid_header_and_exports_all_twenty_seven_previews() {
        let dir = std::env::temp_dir().join("luixiang_preview_unit_test");
        let _ = fs::remove_dir_all(&dir);

        let files = export_all_previews(&dir).expect("preview export should succeed");
        assert_eq!(files.len(), 27);
        for path in &files {
            let bytes = fs::read(path).expect("preview file should be readable");
            assert!(bytes.len() > 100);
            assert_eq!(&bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
            assert_eq!(&bytes[12..16], b"IHDR");
        }

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn renderer_handles_scaled_minimal_and_mid_animation_layers() {
        let mut renderer = NotchRenderer::new().expect("renderer should initialize");
        let mut settings = Settings::default();
        settings.motion_blur = true;
        settings.minimal_notch = true;
        settings.todo_ordered = true;
        settings.week_monday = true;
        let modules = AppModules::load(None, &settings);
        let style = NotchVisualStyle::from(&settings);
        let clock = LocalClock::from_parts(2026, 11, 5, 27, 21, 53);
        let battery = BatteryStatus {
            percent: Some(80),
            ac_connected: true,
        };

        let minimal = renderer.render_to_bgra(
            (crate::ui::state::MINIMAL_COLLAPSED_WIDTH * 1.30).round() as u32,
            (crate::ui::state::MINIMAL_COLLAPSED_HEIGHT * 1.30).round() as u32,
            &NotchMode::Collapsed,
            false,
            RenderMotion {
                scale: 1.30,
                ..RenderMotion::settled(false)
            },
            None,
            &modules,
            battery,
            clock,
            style,
        );
        assert!(minimal.is_some());

        let morphing = renderer.render_to_bgra(
            (410.0 * 1.15f32).round() as u32,
            (150.0 * 1.15f32).round() as u32,
            &NotchMode::Expanded {
                page: NotchPage::Widgets,
            },
            true,
            RenderMotion {
                dock_progress: 0.5,
                page_offset_x: 12.0,
                page_progress: 0.45,
                content_alpha: 0.65,
                popup_alpha: 1.0,
                pulse_phase: 1.2,
                mascot_phase: 0.0,
                scale: 1.15,
            },
            None,
            &modules,
            battery,
            clock,
            style,
        );
        assert!(morphing.is_some());

        let popup_fading = renderer.render_to_bgra(
            340,
            66,
            &NotchMode::Popup(NotchPopup::Notification {
                app: "Luixiang".to_string(),
                title: "Preview".to_string(),
                body: "Preview hidden".to_string(),
            }),
            false,
            RenderMotion {
                popup_alpha: 0.45,
                ..RenderMotion::settled(false)
            },
            None,
            &modules,
            battery,
            clock,
            style,
        );
        assert!(popup_fading.is_some());

        let mascot_blink = renderer.render_to_bgra(
            200,
            36,
            &NotchMode::IdleMascot,
            false,
            RenderMotion {
                mascot_phase: 4.37,
                ..RenderMotion::settled(false)
            },
            None,
            &modules,
            battery,
            clock,
            style,
        );
        assert!(mascot_blink.is_some());
    }
}
