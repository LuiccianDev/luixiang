use crate::config::settings::{COUNTDOWN_TARGETS, WORLD_CLOCK_CITIES};
use crate::config::{AppLang, Settings};
use crate::modules::{AppModules, ServiceId, ServiceStatus, ShelfTab, WaterViewMode};
use crate::platform::{AlbumArtwork, BatteryStatus, LocalClock};
use crate::ui::layout::{
    compute_dock_layout_for_pages, compute_hit_regions_with_options, region_for,
    todo_display_order, HitRegion, RectF, UiAction,
};
use crate::ui::state::{
    enabled_pages, NotchMode, NotchPage, NotchPopup, ASK_HEIGHT, ASK_WIDTH, EXPANDED_HEIGHT,
    EXPANDED_WIDTH, LYRICS_EXPANDED_HEIGHT, LYRICS_EXPANDED_WIDTH, POPUP_HEIGHT, POPUP_WIDTH,
};

use std::f32::consts::PI;
use std::ffi::c_void;
use std::mem::{size_of, ManuallyDrop};
use std::ptr::{copy_nonoverlapping, null_mut};

use windows::core::w;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN, D2D1_GRADIENT_STOP,
    D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Geometry, ID2D1PathGeometry,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_FLAT, D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_CUSTOM,
    D2D1_DASH_STYLE_SOLID, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_GAMMA_2_2,
    D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_LINE_JOIN_ROUND, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
    AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP,
    HDC, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

#[derive(Debug, Clone, Copy)]
pub struct NotchVisualStyle {
    pub lang: AppLang,
    pub notch_style: u32,
    pub glass: bool,
    pub glass_tint: u32,
    pub ring_mode: u32,
    pub show_clock: bool,
    pub widget_left: u32,
    pub widget_right: u32,
    pub world_clock_1: u32,
    pub world_clock_2: u32,
    pub countdown_target: u32,
    pub widgets_enabled: bool,
    pub todo_ordered: bool,
    pub week_monday: bool,
    pub motion_blur: bool,
}

impl From<&Settings> for NotchVisualStyle {
    fn from(s: &Settings) -> Self {
        Self {
            lang: s.app_lang(),
            notch_style: s.notch_style,
            glass: s.glass,
            glass_tint: s.glass_tint,
            ring_mode: s.ring_mode,
            show_clock: s.show_clock,
            widget_left: s.widget_left,
            widget_right: s.widget_right,
            world_clock_1: s.world_clock_1,
            world_clock_2: s.world_clock_2,
            countdown_target: s.countdown_target,
            widgets_enabled: s.widgets_enabled,
            todo_ordered: s.todo_ordered,
            week_monday: s.week_monday,
            motion_blur: s.motion_blur,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RenderMotion {
    pub dock_progress: f32,
    pub page_offset_x: f32,
    pub page_progress: f32,
    pub content_alpha: f32,
    pub popup_alpha: f32,
    pub pulse_phase: f32,
    pub mascot_phase: f32,
    pub scale: f32,
}

impl RenderMotion {
    pub const fn settled(dock_open: bool) -> Self {
        Self {
            dock_progress: if dock_open { 1.0 } else { 0.0 },
            page_offset_x: 0.0,
            page_progress: 1.0,
            content_alpha: 1.0,
            popup_alpha: 1.0,
            pulse_phase: 0.0,
            mascot_phase: 0.0,
            scale: 1.0,
        }
    }
}

struct TextFormats {
    page_title: IDWriteTextFormat,
    header_date: IDWriteTextFormat,
    header_time: IDWriteTextFormat,
    collapsed_time: IDWriteTextFormat,
    popup_title: IDWriteTextFormat,
    popup_sub: IDWriteTextFormat,
    popup_meta: IDWriteTextFormat,
    popup_pct: IDWriteTextFormat,
    music_title: IDWriteTextFormat,
    music_time_left: IDWriteTextFormat,
    music_time_right: IDWriteTextFormat,
    lyric_active: IDWriteTextFormat,
    lyric_dim: IDWriteTextFormat,
    big_num: IDWriteTextFormat,
    battery_big: IDWriteTextFormat,
    gauge_num: IDWriteTextFormat,
    medium_bold: IDWriteTextFormat,
    medium_muted: IDWriteTextFormat,
    small_muted: IDWriteTextFormat,
    small_center: IDWriteTextFormat,
    micro_muted: IDWriteTextFormat,
    micro_center: IDWriteTextFormat,
    micro_center_bold: IDWriteTextFormat,
    widget_header: IDWriteTextFormat,
    btn_label: IDWriteTextFormat,
    btn_center: IDWriteTextFormat,
    card_empty: IDWriteTextFormat,
    ask_body: IDWriteTextFormat,
}

pub struct NotchRenderer {
    d2d_factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    formats: TextFormats,
    round_stroke: ID2D1StrokeStyle,
    dashed_stroke: ID2D1StrokeStyle,
}

impl NotchRenderer {
    pub fn new() -> windows::core::Result<Self> {
        let d2d_factory: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let dwrite_factory: IDWriteFactory =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };

        let pixel_format = D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        };
        let default_props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: pixel_format,
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let target = unsafe {
            d2d_factory.CreateDCRenderTarget(&default_props).or_else(|_| {
                let sw_props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                    ..default_props
                };
                d2d_factory.CreateDCRenderTarget(&sw_props)
            })?
        };

        let round_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 10.0,
            dashStyle: D2D1_DASH_STYLE_SOLID,
            dashOffset: 0.0,
        };
        let round_stroke = unsafe { d2d_factory.CreateStrokeStyle(&round_props, None)? };

        let dashed_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            dashCap: D2D1_CAP_STYLE_FLAT,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            miterLimit: 10.0,
            dashStyle: D2D1_DASH_STYLE_CUSTOM,
            dashOffset: 0.0,
        };
        let dashes = [4.5f32, 4.5f32];
        let dashed_stroke =
            unsafe { d2d_factory.CreateStrokeStyle(&dashed_props, Some(&dashes))? };

        let formats = create_formats(&dwrite_factory)?;

        Ok(Self {
            d2d_factory,
            target,
            formats,
            round_stroke,
            dashed_stroke,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_to_bgra(
        &mut self,
        width: u32,
        height: u32,
        mode: &NotchMode,
        dock_open: bool,
        motion: RenderMotion,
        hovered: Option<UiAction>,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) -> Option<(u32, u32, Vec<u8>)> {
        let surface = DibSurface::create(width, height)?;
        self.render_into_hdc(
            surface.hdc,
            width,
            height,
            mode,
            dock_open,
            motion,
            hovered,
            modules,
            battery,
            clock,
            style,
        )?;
        let len = (width as usize) * (height as usize) * 4;
        let mut pixels = vec![0u8; len];
        unsafe {
            copy_nonoverlapping(surface.bits as *const u8, pixels.as_mut_ptr(), len);
        }
        Some((width, height, pixels))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn present_layered(
        &mut self,
        hwnd: HWND,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        mode: &NotchMode,
        dock_open: bool,
        motion: RenderMotion,
        hovered: Option<UiAction>,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) {
        let Some(surface) = DibSurface::create(width, height) else {
            return;
        };
        if self
            .render_into_hdc(
                surface.hdc,
                width,
                height,
                mode,
                dock_open,
                motion,
                hovered,
                modules,
                battery,
                clock,
                style,
            )
            .is_none()
        {
            return;
        }

        let dst_pos = POINT { x, y };
        let size = SIZE {
            cx: width as i32,
            cy: height as i32,
        };
        let src_pos = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = unsafe {
            UpdateLayeredWindow(
                hwnd,
                HDC::default(),
                Some(&dst_pos),
                Some(&size),
                surface.hdc,
                Some(&src_pos),
                windows::Win32::Foundation::COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
    }

    #[allow(clippy::too_many_arguments)]
    fn render_into_hdc(
        &mut self,
        hdc: HDC,
        width: u32,
        height: u32,
        mode: &NotchMode,
        dock_open: bool,
        motion: RenderMotion,
        hovered: Option<UiAction>,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) -> Option<()> {
        let rect = RECT {
            left: 0,
            top: 0,
            right: width as i32,
            bottom: height as i32,
        };
        unsafe {
            self.target.BindDC(hdc, &rect).ok()?;
            self.target.BeginDraw();
            let scale = motion.scale.clamp(0.75, 1.75);
            let base_xform = scale_translate(scale, 0.0, 0.0);
            self.target.SetTransform(&base_xform);
            self.target.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            // ClearType corrupts alpha channels on premultiplied layered surfaces.
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&rgba(0, 0, 0, 0.0)));

            let w = (width as f32) / scale;
            let h = (height as f32) / scale;
            let (ear_r, bottom_r) = match mode {
                NotchMode::Collapsed | NotchMode::IdleMascot => (14.0, 16.0),
                NotchMode::Popup(_) => (14.0, 18.0),
                NotchMode::Expanded { .. } | NotchMode::AskLuixiang => (16.0, 26.0),
            };
            let is_floating = style.notch_style == 1;
            let geom_res = if is_floating {
                let pill_r = match mode {
                    NotchMode::Collapsed | NotchMode::IdleMascot => (h * 0.5).min(18.0),
                    NotchMode::Popup(_) => 18.0,
                    NotchMode::Expanded { .. } | NotchMode::AskLuixiang => 24.0,
                };
                build_floating_geometry(&self.d2d_factory, w, h, pill_r)
            } else {
                build_notch_geometry(&self.d2d_factory, w, h, ear_r, bottom_r)
            };

            if let Ok(notch_geom) = geom_res {
                let fill_color = if style.glass {
                    let tint = (style.glass_tint.clamp(10, 90) as f32) / 100.0;
                    let alpha = (0.38 + tint * 0.52).clamp(0.42, 0.92);
                    rgba(12, 14, 20, alpha)
                } else {
                    rgb(0, 0, 0)
                };
                if let Ok(fill_b) = self.target.CreateSolidColorBrush(&fill_color, None) {
                    self.target.FillGeometry(&notch_geom, &fill_b, None);
                }

                let active_pages = enabled_pages(style.widgets_enabled);

                match mode {
                    NotchMode::Collapsed => {
                        self.draw_collapsed(
                            &notch_geom,
                            w,
                            h,
                            modules,
                            battery,
                            clock,
                            motion.pulse_phase,
                            style,
                        );
                    }
                    NotchMode::IdleMascot => {
                        self.draw_idle_mascot(&notch_geom, w, h, motion.mascot_phase);
                    }
                    NotchMode::Popup(popup) => {
                        let popup_alpha = motion.popup_alpha.clamp(0.0, 1.0);
                        let needs_layer =
                            popup_alpha < 0.999 || w < POPUP_WIDTH - 1.0 || h < POPUP_HEIGHT - 1.0;
                        let draw_popup = || {
                            if needs_layer {
                                let y_shift = (1.0 - popup_alpha) * -5.0;
                                self.target.SetTransform(&scale_translate(scale, 0.0, y_shift));
                            }
                            match popup {
                                NotchPopup::Charging { percent, connected } => {
                                    self.draw_charging_popup(w, h, *percent, *connected, style.lang);
                                }
                                NotchPopup::Headphones { name, percent } => {
                                    self.draw_headphones_popup(w, h, name, *percent);
                                }
                                NotchPopup::Notification { app, title, body } => {
                                    self.draw_notification_popup(w, h, app, title, body);
                                }
                            }
                            self.target.SetTransform(&base_xform);
                        };
                        if needs_layer {
                            self.with_masked_layer(&notch_geom, popup_alpha, draw_popup);
                        } else {
                            draw_popup();
                        }
                    }
                    NotchMode::Expanded { page } => {
                        let regions = compute_hit_regions_with_options(
                            mode,
                            w,
                            h,
                            dock_open,
                            modules,
                            &active_pages,
                            style.todo_ordered,
                        );
                        self.draw_expanded(
                            &notch_geom,
                            w,
                            h,
                            *page,
                            dock_open,
                            motion,
                            hovered,
                            &regions,
                            &active_pages,
                            modules,
                            battery,
                            clock,
                            style,
                        );
                    }
                    NotchMode::AskLuixiang => {
                        let regions = compute_hit_regions_with_options(
                            mode,
                            w,
                            h,
                            false,
                            modules,
                            &active_pages,
                            style.todo_ordered,
                        );
                        self.draw_ask_luixiang(
                            &notch_geom,
                            w,
                            h,
                            motion,
                            hovered,
                            &regions,
                            modules,
                            style.lang,
                        );
                    }
                }

                self.target.SetTransform(&base_xform);
                if style.glass {
                    if let Ok(border_b) = self.brush(rgba(255, 255, 255, 0.14)) {
                        self.target.DrawGeometry(&notch_geom, &border_b, 1.0, None);
                    }
                } else if is_floating {
                    if let Ok(border_b) = self.brush(rgba(255, 255, 255, 0.08)) {
                        self.target.DrawGeometry(&notch_geom, &border_b, 1.0, None);
                    }
                }
            }

            self.target.SetTransform(&Matrix3x2::identity());
            self.target.EndDraw(None, None).ok()?;
        }
        Some(())
    }

    unsafe fn with_masked_layer<F>(&self, notch_geom: &ID2D1PathGeometry, opacity: f32, draw: F)
    where
        F: FnOnce(),
    {
        let mask_geom: ID2D1Geometry = notch_geom.clone().into();
        let mut params = D2D1_LAYER_PARAMETERS {
            contentBounds: D2D_RECT_F {
                left: f32::NEG_INFINITY,
                top: f32::NEG_INFINITY,
                right: f32::INFINITY,
                bottom: f32::INFINITY,
            },
            geometricMask: ManuallyDrop::new(Some(mask_geom)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: opacity.clamp(0.0, 1.0),
            opacityBrush: ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS_NONE,
        };
        if let Ok(layer) = self.target.CreateLayer(None) {
            self.target.PushLayer(&params, &layer);
            draw();
            self.target.PopLayer();
        } else {
            draw();
        }
        ManuallyDrop::drop(&mut params.geometricMask);
        ManuallyDrop::drop(&mut params.opacityBrush);
    }

    unsafe fn draw_rounded_artwork(&self, rect: RectF, radius: f32, artwork: &AlbumArtwork) {
        let expected_len = (artwork.width as usize)
            .saturating_mul(artwork.height as usize)
            .saturating_mul(4);
        if artwork.width == 0 || artwork.height == 0 || artwork.bgra.len() < expected_len {
            return;
        }
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        let Ok(bitmap) = self.target.CreateBitmap(
            D2D_SIZE_U {
                width: artwork.width,
                height: artwork.height,
            },
            Some(artwork.bgra.as_ptr() as *const c_void),
            artwork.width * 4,
            &props,
        ) else {
            return;
        };

        let rr = D2D1_ROUNDED_RECT {
            rect: rect.to_d2d(),
            radiusX: radius,
            radiusY: radius,
        };
        let Ok(clip_geom) = self.d2d_factory.CreateRoundedRectangleGeometry(&rr) else {
            self.target.DrawBitmap(
                &bitmap,
                Some(&rect.to_d2d()),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
            return;
        };
        let mask_geom: ID2D1Geometry = clip_geom.into();
        let mut params = D2D1_LAYER_PARAMETERS {
            contentBounds: rect.to_d2d(),
            geometricMask: ManuallyDrop::new(Some(mask_geom)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS_NONE,
        };
        if let Ok(layer) = self.target.CreateLayer(None) {
            self.target.PushLayer(&params, &layer);
            self.target.DrawBitmap(
                &bitmap,
                Some(&rect.to_d2d()),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
            self.target.PopLayer();
        }
        ManuallyDrop::drop(&mut params.geometricMask);
        ManuallyDrop::drop(&mut params.opacityBrush);
    }

    unsafe fn draw_ambient_bottom_glow(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        rgb_col: (u8, u8, u8),
        intensity: f32,
    ) {
        let (r, g, b) = rgb_col;
        let alpha = intensity.clamp(0.0, 1.0);
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(r, g, b, alpha),
            },
            D2D1_GRADIENT_STOP {
                position: 0.55,
                color: rgba(r, g, b, alpha * 0.42),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(0, 0, 0, 0.0),
            },
        ];
        if let Ok(col) = self.target.CreateGradientStopCollection(
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(w * 0.5, h + (h * 0.08).min(14.0)),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: w * 0.56,
                radiusY: (h * 0.62).max(24.0),
            };
            if let Ok(glow) = self.target.CreateRadialGradientBrush(&props, None, &col) {
                self.target.FillGeometry(notch_geom, &glow, None);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_collapsed(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        pulse_phase: f32,
        style: NotchVisualStyle,
    ) {
        let cy = h * 0.5;
        if modules.music.lyrics_open && w >= 250.0 {
            self.draw_ambient_bottom_glow(notch_geom, w, h, modules.music.ambient_rgb(), 0.45);
            let mini_rect = RectF::new(24.0, cy - 10.0, 44.0, cy + 10.0);
            if let Some(art) = &modules.music.artwork {
                self.draw_rounded_artwork(mini_rect, 5.0, art);
            } else {
                if let Ok(bg) = self.brush(rgb(28, 30, 36)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: mini_rect.to_d2d(),
                            radiusX: 5.0,
                            radiusY: 5.0,
                        },
                        &bg,
                    );
                }
                let (mcx, mcy) = mini_rect.center();
                self.draw_dock_music_icon(mcx, mcy, rgb(166, 172, 184));
            }
            let lyric = modules
                .music
                .active_lyric_text()
                .unwrap_or(style.lang.tr("Lyrics not available", "Letras no disponibles"));
            let text_color = if modules.music.has_lyrics() {
                rgb(245, 247, 252)
            } else {
                rgb(174, 180, 192)
            };
            if let Ok(text_b) = self.brush(text_color) {
                self.draw_text(
                    lyric,
                    &self.formats.small_center,
                    RectF::new(50.0, 1.0, w - 26.0, h - 1.0),
                    &text_b,
                );
            }
            return;
        }

        if w < 165.0 {
            let show_ring = style.ring_mode != 3;
            if show_ring && style.show_clock {
                self.draw_clock_ring(34.0, cy, 7.4, 2.1, style.ring_mode, modules, battery);
                if let Ok(white) = self.brush(rgb(255, 255, 255)) {
                    let time_str = clock.format_time();
                    self.draw_text(
                        &time_str,
                        &self.formats.collapsed_time,
                        RectF::new(48.0, 1.0, w - 20.0, h - 1.0),
                        &white,
                    );
                }
            } else if style.show_clock {
                if let Ok(white) = self.brush(rgb(255, 255, 255)) {
                    let time_str = clock.format_time();
                    self.draw_text(
                        &time_str,
                        &self.formats.collapsed_time,
                        RectF::new(18.0, 1.0, w - 18.0, h - 1.0),
                        &white,
                    );
                }
            } else if show_ring {
                self.draw_clock_ring(w * 0.5, cy, 7.6, 2.2, style.ring_mode, modules, battery);
            }
            return;
        }

        if modules.music.playing {
            if let Some(art) = &modules.music.artwork {
                self.draw_ambient_bottom_glow(notch_geom, w, h, art.dominant_rgb, 0.25);
                let mini_rect = RectF::new(30.0, cy - 10.0, 50.0, cy + 10.0);
                self.draw_rounded_artwork(mini_rect, 5.0, art);
            } else {
                self.draw_clock_ring(40.0, cy, 8.8, 2.4, style.ring_mode, modules, battery);
            }
        } else {
            self.draw_clock_ring(40.0, cy, 8.8, 2.4, style.ring_mode, modules, battery);
        }

        if style.show_clock {
            if let Ok(white) = self.brush(rgb(255, 255, 255)) {
                let time_str = clock.format_time();
                self.draw_text(
                    &time_str,
                    &self.formats.collapsed_time,
                    RectF::new(56.0, 2.0, w - 56.0, h - 2.0),
                    &white,
                );
            }
        }

        self.draw_waveform_bars(w - 37.0, cy, 0.88, pulse_phase);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_clock_ring(
        &self,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_w: f32,
        ring_mode: u32,
        modules: &AppModules,
        battery: BatteryStatus,
    ) {
        match ring_mode {
            0 => {
                let pct = battery.percent.unwrap_or(100);
                self.draw_charging_ring(cx, cy, radius, stroke_w, pct, battery.ac_connected, false);
            }
            1 => {
                let ratio = modules.water.progress_ratio().clamp(0.08, 0.995);
                if let Ok(track) = self.brush(rgb(18, 42, 62)) {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &track,
                        stroke_w,
                        None,
                    );
                }
                if let Ok(cyan) = self.brush(rgb(56, 189, 248)) {
                    self.draw_arc(cx, cy, radius, -90.0, 360.0 * ratio, stroke_w, &cyan);
                }
                self.draw_droplet_icon(cx, cy + 0.5, radius * 0.36, rgb(125, 211, 252));
            }
            2 => {
                let total = modules.todo.items.len();
                let done = modules.todo.count_done();
                let ratio = if total == 0 {
                    0.25
                } else {
                    (done as f32 / total as f32).clamp(0.10, 0.995)
                };
                if let Ok(track) = self.brush(rgb(18, 46, 30)) {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: radius,
                            radiusY: radius,
                        },
                        &track,
                        stroke_w,
                        None,
                    );
                }
                if let Ok(green) = self.brush(rgb(34, 197, 94)) {
                    self.draw_arc(cx, cy, radius, -90.0, 360.0 * ratio, stroke_w, &green);
                }
                if let Ok(white) = self.brush(rgb(255, 255, 255)) {
                    let s = radius * 0.36;
                    self.target.DrawLine(
                        pt(cx - s * 0.8, cy + s * 0.1),
                        pt(cx - s * 0.15, cy + s * 0.75),
                        &white,
                        1.4,
                        &self.round_stroke,
                    );
                    self.target.DrawLine(
                        pt(cx - s * 0.15, cy + s * 0.75),
                        pt(cx + s * 0.85, cy - s * 0.6),
                        &white,
                        1.4,
                        &self.round_stroke,
                    );
                }
            }
            _ => {}
        }
    }

    unsafe fn draw_idle_mascot(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        mascot_phase: f32,
    ) {
        let breath = 0.88 + 0.12 * (mascot_phase * 1.6).cos();
        let left_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(139, 92, 246, 0.62 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 0.55,
                color: rgba(109, 40, 217, 0.28 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(0, 0, 0, 0.0),
            },
        ];
        if let Ok(stop_col) = self.target.CreateGradientStopCollection(
            &left_stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(w * 0.26, h + 1.0),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: w * 0.34,
                radiusY: 20.0,
            };
            if let Ok(glow) = self
                .target
                .CreateRadialGradientBrush(&props, None, &stop_col)
            {
                self.target.FillGeometry(notch_geom, &glow, None);
            }
        }

        let mid_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(236, 72, 153, 0.54 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 0.55,
                color: rgba(219, 39, 119, 0.24 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(0, 0, 0, 0.0),
            },
        ];
        if let Ok(stop_col) = self.target.CreateGradientStopCollection(
            &mid_stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(w * 0.54, h + 1.0),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: w * 0.32,
                radiusY: 19.0,
            };
            if let Ok(glow) = self
                .target
                .CreateRadialGradientBrush(&props, None, &stop_col)
            {
                self.target.FillGeometry(notch_geom, &glow, None);
            }
        }

        let right_stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(245, 158, 11, 0.52 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 0.55,
                color: rgba(217, 119, 6, 0.22 * breath),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(0, 0, 0, 0.0),
            },
        ];
        if let Ok(stop_col) = self.target.CreateGradientStopCollection(
            &right_stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        ) {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(w * 0.78, h + 1.0),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: w * 0.30,
                radiusY: 18.0,
            };
            if let Ok(glow) = self
                .target
                .CreateRadialGradientBrush(&props, None, &stop_col)
            {
                self.target.FillGeometry(notch_geom, &glow, None);
            }
        }

        let blink_cycle = mascot_phase % 4.5;
        let eye_open = if blink_cycle > 4.28 && blink_cycle < 4.46 {
            let dist = ((blink_cycle - 4.37).abs() / 0.09).clamp(0.0, 1.0);
            0.16 + 0.84 * dist
        } else {
            1.0
        };
        let eye_half_h = (5.2 * eye_open).max(1.0);
        let eye_r = (3.3f32).min(eye_half_h);

        let eye_cy = h * 0.50;
        let eye_centers = [w * 0.5 - 10.5, w * 0.5 + 10.5];
        if let Ok(white) = self.brush(rgb(255, 255, 255)) {
            let halo_stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: rgba(200, 235, 255, 0.45 * breath),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: rgba(200, 235, 255, 0.0),
                },
            ];
            let halo_col = self.target.CreateGradientStopCollection(
                &halo_stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            );
            for cx in eye_centers {
                if let Ok(ref stop_col) = halo_col {
                    let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                        center: pt(cx, eye_cy),
                        gradientOriginOffset: pt(0.0, 0.0),
                        radiusX: 8.5,
                        radiusY: 10.5 * (0.4 + 0.6 * eye_open),
                    };
                    if let Ok(halo) = self
                        .target
                        .CreateRadialGradientBrush(&props, None, stop_col)
                    {
                        self.target.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx, eye_cy),
                                radiusX: 8.5,
                                radiusY: 10.5 * (0.4 + 0.6 * eye_open),
                            },
                            &halo,
                        );
                    }
                }
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(
                            cx - 3.3,
                            eye_cy - eye_half_h,
                            cx + 3.3,
                            eye_cy + eye_half_h,
                        )
                        .to_d2d(),
                        radiusX: eye_r,
                        radiusY: eye_r,
                    },
                    &white,
                );
            }
        }
    }

    unsafe fn draw_charging_popup(
        &self,
        w: f32,
        h: f32,
        percent: u8,
        connected: bool,
        lang: AppLang,
    ) {
        let cy = h * 0.5;
        self.draw_charging_ring(48.0, cy, 12.0, 3.0, percent, connected, true);

        if let (Ok(white), Ok(muted)) = (self.brush(rgb(255, 255, 255)), self.brush(rgb(142, 146, 155))) {
            let title = if connected {
                lang.tr("Charging", "Cargando")
            } else {
                lang.tr("On Battery", "Con batería")
            };
            let subtitle = if connected {
                lang.tr("Charger connected", "Cargador conectado")
            } else {
                lang.tr("Charger disconnected", "Cargador desconectado")
            };
            self.draw_text(
                title,
                &self.formats.popup_title,
                RectF::new(72.0, 14.0, 220.0, 36.0),
                &white,
            );
            self.draw_text(
                subtitle,
                &self.formats.popup_sub,
                RectF::new(72.0, 34.0, 226.0, 54.0),
                &muted,
            );
            self.draw_text(
                &format!("{percent}%"),
                &self.formats.popup_pct,
                RectF::new(w - 110.0, 14.0, w - 30.0, h - 14.0),
                &white,
            );
        }
    }

    unsafe fn draw_headphones_popup(&self, w: f32, h: f32, name: &str, percent: u8) {
        let cy = h * 0.5;
        let cx = 48.0;
        let r = 12.2;
        if let Ok(track) = self.brush(rgb(20, 44, 68)) {
            self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: r,
                    radiusY: r,
                },
                &track,
                3.0,
                None,
            );
        }
        let ratio = (percent as f32 / 100.0).clamp(0.06, 0.995);
        if let Ok(cyan) = self.brush(rgb(96, 186, 255)) {
            self.draw_arc(cx, cy, r, -90.0, 360.0 * ratio, 3.0, &cyan);
        }
        self.draw_bluetooth_rune(cx, cy);

        if let (Ok(white), Ok(muted)) = (self.brush(rgb(255, 255, 255)), self.brush(rgb(142, 146, 155))) {
            self.draw_text(
                name,
                &self.formats.popup_title,
                RectF::new(72.0, 14.0, w - 82.0, 36.0),
                &white,
            );
            self.draw_text(
                &format!("Connected · {percent}%"),
                &self.formats.popup_sub,
                RectF::new(72.0, 34.0, w - 82.0, 54.0),
                &muted,
            );
        }

        let badge_cx = w - 48.0;
        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgba(56, 189, 248, 0.24),
            },
            D2D1_GRADIENT_STOP {
                position: 0.72,
                color: rgba(37, 99, 235, 0.14),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgba(0, 0, 0, 0.0),
            },
        ];
        if let Ok(col) = self
            .target
            .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
        {
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: pt(badge_cx, cy),
                gradientOriginOffset: pt(0.0, 0.0),
                radiusX: 22.0,
                radiusY: 22.0,
            };
            if let Ok(glow) = self.target.CreateRadialGradientBrush(&props, None, &col) {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(badge_cx, cy),
                        radiusX: 22.0,
                        radiusY: 22.0,
                    },
                    &glow,
                );
            }
        }
        if let (Ok(outer_b), Ok(inner_b)) = (
            self.brush(rgba(96, 165, 250, 0.40)),
            self.brush(rgba(96, 165, 250, 0.20)),
        ) {
            self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(badge_cx, cy),
                    radiusX: 19.0,
                    radiusY: 19.0,
                },
                &outer_b,
                1.0,
                None,
            );
            self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(badge_cx, cy),
                    radiusX: 14.5,
                    radiusY: 14.5,
                },
                &inner_b,
                1.0,
                None,
            );
        }
        self.draw_headphones_icon(badge_cx, cy);
    }

    unsafe fn draw_notification_popup(&self, w: f32, h: f32, app: &str, title: &str, body: &str) {
        let badge = RectF::new(28.0, (h - 32.0) * 0.5, 60.0, (h + 32.0) * 0.5);
        if let (Ok(green), Ok(white)) = (self.brush(rgb(34, 197, 94)), self.brush(rgb(255, 255, 255))) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: badge.to_d2d(),
                    radiusX: 8.5,
                    radiusY: 8.5,
                },
                &green,
            );
            let (cx, cy) = badge.center();
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy - 0.8),
                    radiusX: 7.4,
                    radiusY: 6.0,
                },
                &white,
            );
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(cx - 4.0, cy + 3.2), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(cx - 6.6, cy + 7.2));
                    sink.AddLine(pt(cx - 0.4, cy + 4.8));
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.FillGeometry(&geom, &white, None);
                }
            }
        }

        if let (Ok(white), Ok(body_b), Ok(muted)) = (
            self.brush(rgb(255, 255, 255)),
            self.brush(rgb(206, 210, 220)),
            self.brush(rgb(138, 142, 152)),
        ) {
            self.draw_text(
                app,
                &self.formats.micro_muted,
                RectF::new(72.0, 9.0, w - 76.0, 23.0),
                &muted,
            );
            self.draw_text(
                "now",
                &self.formats.popup_meta,
                RectF::new(w - 76.0, 9.0, w - 26.0, 23.0),
                &muted,
            );
            self.draw_text(
                title,
                &self.formats.popup_title,
                RectF::new(72.0, 21.0, w - 28.0, 41.0),
                &white,
            );
            self.draw_text(
                body,
                &self.formats.popup_sub,
                RectF::new(72.0, 39.0, w - 28.0, 57.0),
                &body_b,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_expanded(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        page: NotchPage,
        dock_open: bool,
        motion: RenderMotion,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        active_pages: &[NotchPage],
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) {
        let ease = motion.content_alpha.clamp(0.0, 1.0);
        if ease < 0.02 || w < 220.0 || h < 56.0 {
            return;
        }

        let scale = motion.scale.clamp(0.75, 1.75);
        let base_xform = scale_translate(scale, 0.0, 0.0);
        let y_slide = (1.0 - ease) * -10.0;
        let lyrics_split = page == NotchPage::Music && modules.music.lyrics_open;
        let expected_w = if lyrics_split {
            LYRICS_EXPANDED_WIDTH
        } else {
            EXPANDED_WIDTH
        };
        let expected_h = if lyrics_split {
            LYRICS_EXPANDED_HEIGHT
        } else {
            EXPANDED_HEIGHT
        };
        let needs_outer_layer = ease < 0.999 || w < expected_w - 1.0 || h < expected_h - 1.0;

        let draw_body = || {
            if lyrics_split {
                if w >= 420.0 {
                    self.target.SetTransform(&scale_translate(scale, 0.0, y_slide));
                    self.draw_music_lyrics_split(
                        notch_geom,
                        w,
                        h,
                        hovered,
                        regions,
                        modules,
                        style.lang,
                    );
                    self.target.SetTransform(&base_xform);
                }
                return;
            }

            if page == NotchPage::Music {
                if let Some(art) = &modules.music.artwork {
                    self.draw_ambient_bottom_glow(notch_geom, w, h, art.dominant_rgb, 0.34);
                }
            }

            self.target.SetTransform(&scale_translate(scale, 0.0, y_slide));
            self.draw_status_header(w, modules, battery, clock, motion.pulse_phase, style);
            self.draw_nav_arrows(regions, hovered);

            let draw_page = || match page {
                NotchPage::Music => self.draw_music_page(hovered, regions, modules, style.lang),
                NotchPage::Pomodoro => self.draw_pomodoro_page(hovered, regions, modules, style.lang),
                NotchPage::Water => self.draw_water_page(hovered, regions, modules, style.lang),
                NotchPage::Shelf => self.draw_shelf_page(hovered, regions, modules, style.lang),
                NotchPage::TodoList => {
                    self.draw_todolist_page(hovered, regions, modules, style.todo_ordered, style.lang)
                }
                NotchPage::Widgets => self.draw_widgets_page(modules, battery, clock, style),
            };

            if motion.page_progress < 0.995 || motion.page_offset_x.abs() > 0.15 {
                let page_ease = 1.0 - (1.0 - motion.page_progress.clamp(0.0, 1.0)).powi(3);
                let slide_opacity = (0.15 + 0.85 * page_ease).clamp(0.0, 1.0);
                self.target.SetTransform(&base_xform);

                if style.motion_blur && motion.page_offset_x.abs() > 2.0 {
                    self.with_masked_layer(notch_geom, 0.22 * slide_opacity, || {
                        self.target.SetTransform(&scale_translate(
                            scale,
                            motion.page_offset_x * 1.45,
                            y_slide,
                        ));
                        draw_page();
                        self.target.SetTransform(&base_xform);
                    });
                }

                self.with_masked_layer(notch_geom, slide_opacity, || {
                    self.target
                        .SetTransform(&scale_translate(scale, motion.page_offset_x, y_slide));
                    draw_page();
                    self.target.SetTransform(&base_xform);
                });
            } else {
                draw_page();
            }

            self.target.SetTransform(&scale_translate(scale, 0.0, y_slide));

            let dock_p = motion.dock_progress.clamp(0.0, 1.0);
            if dock_p < 0.92 {
                self.draw_pager_dots(w, h, page, 1.0 - dock_p, active_pages);
            }
            if dock_open || dock_p > 0.04 {
                let y_shift = y_slide + (1.0 - dock_p) * 10.0;
                self.target
                    .SetTransform(&scale_translate(scale, 0.0, y_shift));
                self.draw_dock_pill(w, h, page, hovered, dock_p.max(0.15), active_pages);
            }
            self.target.SetTransform(&base_xform);
        };

        if needs_outer_layer {
            self.target.SetTransform(&base_xform);
            self.with_masked_layer(notch_geom, ease, draw_body);
        } else {
            draw_body();
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_status_header(
        &self,
        w: f32,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        pulse_phase: f32,
        style: NotchVisualStyle,
    ) {
        self.draw_clock_ring(196.0, 26.0, 8.2, 2.4, style.ring_mode, modules, battery);

        if style.show_clock {
            if let (Ok(date_b), Ok(time_b)) = (
                self.brush(rgb(225, 228, 234)),
                self.brush(rgb(255, 255, 255)),
            ) {
                let date_str = clock.format_date_for_lang(style.lang);
                let time_str = clock.format_time();
                self.draw_text(
                    &date_str,
                    &self.formats.header_date,
                    RectF::new(212.0, 15.0, 326.0, 36.0),
                    &date_b,
                );
                self.draw_text(
                    &time_str,
                    &self.formats.header_time,
                    RectF::new(317.0, 15.0, 376.0, 36.0),
                    &time_b,
                );
            }
        }

        self.draw_waveform_bars(w - 66.0, 26.0, 1.0, pulse_phase);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_ask_luixiang(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        motion: RenderMotion,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let ease = motion.content_alpha.clamp(0.0, 1.0);
        if ease < 0.02 || w < 220.0 || h < 56.0 {
            return;
        }
        let scale = motion.scale.clamp(0.75, 1.75);
        let base_xform = scale_translate(scale, 0.0, 0.0);
        let y_slide = (1.0 - ease) * -10.0;
        let needs_layer = ease < 0.999 || w < ASK_WIDTH - 1.0 || h < ASK_HEIGHT - 1.0;

        let draw_body = || {
            self.target.SetTransform(&scale_translate(scale, 0.0, y_slide));
            self.draw_ask_luixiang_inner(w, h, hovered, regions, modules, lang);
            self.target.SetTransform(&base_xform);
        };
        if needs_layer {
            self.target.SetTransform(&base_xform);
            self.with_masked_layer(notch_geom, ease, draw_body);
        } else {
            draw_body();
        }
    }

    unsafe fn draw_ask_luixiang_inner(
        &self,
        w: f32,
        h: f32,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(144, 148, 160)) else {
            return;
        };
        let Ok(accent) = self.brush(rgb(245, 158, 11)) else {
            return;
        };

        self.draw_dock_sparkle_icon(40.0, 26.0, rgb(245, 158, 11));
        self.draw_text(
            lang.tr("Ask Luixiang", "Preguntar a Luixiang"),
            &self.formats.page_title,
            RectF::new(54.0, 13.0, 210.0, 38.0),
            &white,
        );

        let gemini_ready = matches!(
            modules.services.status(ServiceId::AiGemini),
            Some(ServiceStatus::Ready | ServiceStatus::Configured)
        );
        let badge_rect = RectF::new(166.0, 16.0, 288.0, 34.0);
        let (badge_bg, badge_fg, badge_text) = if gemini_ready {
            (rgb(44, 28, 34), rgb(249, 168, 212), "Gemini 2.5 Flash")
        } else {
            (
                rgb(42, 44, 52),
                rgb(162, 166, 178),
                lang.tr("Key not set", "Sin clave"),
            )
        };
        if let (Ok(bg_b), Ok(fg_b)) = (self.brush(badge_bg), self.brush(badge_fg)) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: badge_rect.to_d2d(),
                    radiusX: 9.0,
                    radiusY: 9.0,
                },
                &bg_b,
            );
            self.draw_text(badge_text, &self.formats.micro_center_bold, badge_rect, &fg_b);
        }

        let hint_rect = RectF::new(w - 134.0, 14.0, w - 28.0, 36.0);
        let hint_text = if hovered == Some(UiAction::AskOpenSettings) {
            "API Settings ›"
        } else {
            "Esc to close"
        };
        self.draw_text(hint_text, &self.formats.popup_meta, hint_rect, &muted);

        let input_rect = RectF::new(28.0, 44.0, w - 28.0, 78.0);
        if let Ok(in_bg) = self.brush(rgb(18, 20, 26)) {
            let rr = D2D1_ROUNDED_RECT {
                rect: input_rect.to_d2d(),
                radiusX: 11.0,
                radiusY: 11.0,
            };
            self.target.FillRoundedRectangle(&rr, &in_bg);
            self.target.DrawRoundedRectangle(&rr, &accent, 1.2, None);
        }

        let ask = &modules.ask;
        let prompt_display = if ask.draft.is_empty() {
            "Type a question and press Enter...".to_string()
        } else {
            format!("{}|", ask.draft)
        };
        let prompt_brush = if ask.draft.is_empty() { &muted } else { &white };
        self.draw_text(
            &prompt_display,
            &self.formats.btn_label,
            RectF::new(input_rect.left + 12.0, input_rect.top, w - 98.0, input_rect.bottom),
            prompt_brush,
        );

        if let Some(send_rect) = region_for(regions, UiAction::AskSubmit) {
            let send_bg = if ask.loading {
                rgb(54, 58, 72)
            } else if hovered == Some(UiAction::AskSubmit) {
                rgb(112, 118, 248)
            } else {
                rgb(99, 102, 241)
            };
            if let Ok(bg_b) = self.brush(send_bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: send_rect.to_d2d(),
                        radiusX: 8.0,
                        radiusY: 8.0,
                    },
                    &bg_b,
                );
            }
            self.draw_text(
                if ask.loading { "..." } else { "Ask" },
                &self.formats.small_center,
                send_rect,
                &white,
            );
        }

        let resp_card = RectF::new(28.0, 86.0, w - 28.0, h - 42.0);
        if let (Ok(card_bg), Ok(card_border)) =
            (self.brush(rgb(17, 19, 24)), self.brush(rgb(34, 37, 46)))
        {
            let rr = D2D1_ROUNDED_RECT {
                rect: resp_card.to_d2d(),
                radiusX: 12.0,
                radiusY: 12.0,
            };
            self.target.FillRoundedRectangle(&rr, &card_bg);
            self.target.DrawRoundedRectangle(&rr, &card_border, 1.0, None);
        }

        let body_rect = RectF::new(
            resp_card.left + 12.0,
            resp_card.top + 8.0,
            resp_card.right - 12.0,
            resp_card.bottom - 8.0,
        );
        if ask.loading {
            let prompt_line = ask
                .last_prompt
                .as_deref()
                .map(|p| format!("Thinking about \"{p}\"..."))
                .unwrap_or_else(|| "Thinking...".to_string());
            self.draw_text(&prompt_line, &self.formats.ask_body, body_rect, &accent);
        } else if let Some(err) = &ask.last_error {
            if let Ok(err_b) = self.brush(rgb(248, 113, 113)) {
                self.draw_text(err, &self.formats.ask_body, body_rect, &err_b);
            }
        } else if let Some(resp) = &ask.last_response {
            if let Ok(resp_b) = self.brush(rgb(232, 236, 244)) {
                self.draw_text(resp, &self.formats.ask_body, body_rect, &resp_b);
            }
        } else if !gemini_ready {
            self.draw_text(
                "Paste your Gemini API key in Settings > Ask Luixiang",
                &self.formats.small_center,
                RectF::new(resp_card.left + 12.0, resp_card.top + 14.0, resp_card.right - 12.0, resp_card.top + 38.0),
                &muted,
            );
            let btn_rect = RectF::new(w * 0.5 - 66.0, 134.0, w * 0.5 + 66.0, 160.0);
            let btn_bg = if hovered == Some(UiAction::AskOpenSettings) {
                rgb(251, 191, 36)
            } else {
                rgb(245, 158, 11)
            };
            if let Ok(bg_b) = self.brush(btn_bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: btn_rect.to_d2d(),
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &bg_b,
                );
            }
            self.draw_text("Open Settings", &self.formats.small_center, btn_rect, &white);
        } else {
            self.draw_text(
                "Ready. Ask a question, translate text, or summarize a snippet.",
                &self.formats.ask_body,
                body_rect,
                &muted,
            );
        }

        self.draw_text(
            "generativelanguage.googleapis.com",
            &self.formats.micro_muted,
            RectF::new(30.0, h - 32.0, w - 168.0, h - 12.0),
            &muted,
        );

        if let Some(copy_rect) = region_for(regions, UiAction::AskCopyAnswer) {
            let bg = if hovered == Some(UiAction::AskCopyAnswer) {
                rgb(54, 58, 72)
            } else {
                rgb(32, 35, 44)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: copy_rect.to_d2d(),
                        radiusX: 9.0,
                        radiusY: 9.0,
                    },
                    &bg_b,
                );
            }
            self.draw_text("Copy", &self.formats.small_center, copy_rect, &white);
        }

        if let Some(clear_rect) = region_for(regions, UiAction::AskClear) {
            let bg = if hovered == Some(UiAction::AskClear) {
                rgb(54, 58, 72)
            } else {
                rgb(32, 35, 44)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: clear_rect.to_d2d(),
                        radiusX: 9.0,
                        radiusY: 9.0,
                    },
                    &bg_b,
                );
            }
            self.draw_text("Clear", &self.formats.small_center, clear_rect, &white);
        }
    }

    unsafe fn draw_waveform_bars(&self, cx: f32, cy: f32, scale: f32, pulse_phase: f32) {
        let Ok(white) = self.brush(rgb(240, 242, 247)) else {
            return;
        };
        let base_heights = [4.0f32, 9.0, 13.0, 8.0, 4.0];
        let step = 3.6 * scale;
        let bar_w = 1.8 * scale;
        let start_x = cx - step * 2.0;
        for (i, base_h) in base_heights.iter().enumerate() {
            let x = start_x + (i as f32) * step;
            let wave = if pulse_phase > 0.001 {
                0.78 + 0.34 * ((pulse_phase + (i as f32) * 0.95).sin() * 0.5 + 0.5)
            } else {
                1.0
            };
            let half_h = (*base_h * wave * scale) * 0.5;
            self.target.DrawLine(
                pt(x, cy - half_h),
                pt(x, cy + half_h),
                &white,
                bar_w,
                &self.round_stroke,
            );
        }
    }

    unsafe fn draw_nav_arrows(&self, regions: &[HitRegion], hovered: Option<UiAction>) {
        if let Some(left_rect) = region_for(regions, UiAction::PrevPage) {
            let is_hov = hovered == Some(UiAction::PrevPage);
            self.draw_chevron_button(left_rect, false, is_hov);
        }
        if let Some(right_rect) = region_for(regions, UiAction::NextPage) {
            let is_hov = hovered == Some(UiAction::NextPage);
            self.draw_chevron_button(right_rect, true, is_hov);
        }
    }

    unsafe fn draw_chevron_button(&self, rect: RectF, right: bool, hovered: bool) {
        let (cx, cy) = rect.center();
        if hovered {
            if let Ok(pill) = self.brush(rgb(52, 54, 61)) {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 13.5,
                        radiusY: 13.5,
                    },
                    &pill,
                );
            }
        }
        let color = if hovered {
            rgb(255, 255, 255)
        } else {
            rgb(112, 116, 126)
        };
        if let Ok(stroke_b) = self.brush(color) {
            let dir = if right { 1.0 } else { -1.0 };
            let dx = 3.2 * dir;
            let dy = 5.0;
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(cx - dx, cy - dy), D2D1_FIGURE_BEGIN_HOLLOW);
                    sink.AddLine(pt(cx + dx, cy));
                    sink.AddLine(pt(cx - dx, cy + dy));
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    self.target.DrawGeometry(
                        &geom,
                        &stroke_b,
                        if hovered { 2.0 } else { 1.6 },
                        &self.round_stroke,
                    );
                }
            }
        }
    }

    unsafe fn draw_pager_dots(
        &self,
        w: f32,
        h: f32,
        active: NotchPage,
        alpha: f32,
        pages: &[NotchPage],
    ) {
        let active_w = 18.0;
        let inactive_w = 5.0;
        let gap = 6.0;
        let n = pages.len().max(1) as f32;
        let total = active_w + inactive_w * (n - 1.0) + gap * (n - 1.0);
        let mut x = (w - total) * 0.5;
        let cy = h - 18.0;

        let Ok(white) = self.brush(rgba(255, 255, 255, alpha)) else {
            return;
        };
        let Ok(dim) = self.brush(rgba(94, 98, 108, alpha)) else {
            return;
        };

        for &page in pages {
            if page == active {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(x, cy - 2.4, x + active_w, cy + 2.4).to_d2d(),
                        radiusX: 2.4,
                        radiusY: 2.4,
                    },
                    &white,
                );
                x += active_w + gap;
            } else {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(x + inactive_w * 0.5, cy),
                        radiusX: 2.4,
                        radiusY: 2.4,
                    },
                    &dim,
                );
                x += inactive_w + gap;
            }
        }
    }

    unsafe fn draw_dock_pill(
        &self,
        w: f32,
        h: f32,
        active: NotchPage,
        hovered: Option<UiAction>,
        alpha: f32,
        pages: &[NotchPage],
    ) {
        let dock = compute_dock_layout_for_pages(w, h, pages);

        for (page, slot) in dock.page_slots {
            let is_active = page == active;
            let is_hov = hovered == Some(UiAction::SelectPage(page));
            if is_hov {
                if let Ok(hov_b) = self.brush(rgba(35, 38, 46, alpha)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: slot.to_d2d(),
                            radiusX: 8.0,
                            radiusY: 8.0,
                        },
                        &hov_b,
                    );
                }
            }
            let mut color = if is_active {
                page_accent_color(page)
            } else if is_hov {
                rgb(230, 233, 240)
            } else {
                rgb(142, 146, 156)
            };
            color.a *= alpha;
            let (cx, cy) = slot.center();
            match page {
                NotchPage::Music => self.draw_dock_music_icon(cx, cy, color),
                NotchPage::Pomodoro => self.draw_dock_stopwatch_icon(cx, cy, color),
                NotchPage::Water => self.draw_dock_droplet_icon(cx, cy, color),
                NotchPage::Shelf => self.draw_dock_tray_icon(cx, cy, color),
                NotchPage::TodoList => self.draw_dock_checklist_icon(cx, cy, color),
                NotchPage::Widgets => self.draw_dock_widgets_icon(cx, cy, color),
            }
        }

        if let Ok(div_b) = self.brush(rgba(44, 47, 54, alpha)) {
            self.target.DrawLine(
                pt(dock.divider_x, dock.pill.top + 7.0),
                pt(dock.divider_x, dock.pill.bottom - 7.0),
                &div_b,
                1.0,
                None,
            );
        }

        let ask_hov = hovered == Some(UiAction::OpenAskLuixiang);
        if ask_hov {
            if let Ok(hov_b) = self.brush(rgba(35, 38, 46, alpha)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: dock.ask_slot.to_d2d(),
                        radiusX: 8.0,
                        radiusY: 8.0,
                    },
                    &hov_b,
                );
            }
        }
        let mut ask_color = if ask_hov {
            rgb(165, 180, 252)
        } else {
            rgb(129, 140, 248)
        };
        ask_color.a *= alpha;
        let (ax, ay) = dock.ask_slot.center();
        self.draw_dock_sparkle_icon(ax, ay, ask_color);

        let gear_hov = hovered == Some(UiAction::OpenSettings);
        if gear_hov {
            if let Ok(hov_b) = self.brush(rgba(35, 38, 46, alpha)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: dock.settings_slot.to_d2d(),
                        radiusX: 8.0,
                        radiusY: 8.0,
                    },
                    &hov_b,
                );
            }
        }
        let mut gear_color = if gear_hov {
            rgb(245, 247, 250)
        } else {
            rgb(154, 158, 168)
        };
        gear_color.a *= alpha;
        let (gx, gy) = dock.settings_slot.center();
        self.draw_dock_gear_icon(gx, gy, gear_color);
    }

    unsafe fn draw_dock_sparkle_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                let outer = 6.2;
                let inner = 2.0;
                sink.BeginFigure(pt(cx, cy - outer), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx + inner, cy - inner));
                sink.AddLine(pt(cx + outer, cy));
                sink.AddLine(pt(cx + inner, cy + inner));
                sink.AddLine(pt(cx, cy + outer));
                sink.AddLine(pt(cx - inner, cy + inner));
                sink.AddLine(pt(cx - outer, cy));
                sink.AddLine(pt(cx - inner, cy - inner));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &brush, None);
            }
        }
    }

    unsafe fn draw_dock_widgets_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        for dx in [-4.8f32, 0.8f32] {
            for dy in [-4.8f32, 0.8f32] {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(cx + dx, cy + dy, cx + dx + 4.0, cy + dy + 4.0).to_d2d(),
                        radiusX: 1.2,
                        radiusY: 1.2,
                    },
                    &brush,
                );
            }
        }
    }

    unsafe fn draw_dock_music_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx - 2.2, cy + 4.4),
                radiusX: 2.5,
                radiusY: 2.0,
            },
            &brush,
        );
        self.target.DrawLine(
            pt(cx - 0.1, cy + 4.0),
            pt(cx - 0.1, cy - 5.2),
            &brush,
            1.6,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx - 0.1, cy - 5.2),
            pt(cx + 4.6, cy - 3.4),
            &brush,
            1.7,
            &self.round_stroke,
        );
    }

    unsafe fn draw_dock_stopwatch_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        let body_cy = cy + 1.2;
        self.target.DrawEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx, body_cy),
                radiusX: 5.2,
                radiusY: 5.2,
            },
            &brush,
            1.4,
            None,
        );
        self.target.DrawLine(
            pt(cx - 2.0, cy - 6.0),
            pt(cx + 2.0, cy - 6.0),
            &brush,
            1.4,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx, cy - 6.0),
            pt(cx, cy - 4.0),
            &brush,
            1.4,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx, body_cy),
            pt(cx, body_cy - 2.8),
            &brush,
            1.4,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx, body_cy),
            pt(cx + 2.1, body_cy + 1.2),
            &brush,
            1.4,
            &self.round_stroke,
        );
    }

    unsafe fn draw_dock_droplet_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                let r = 4.6;
                sink.BeginFigure(pt(cx, cy - 6.2), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(pt(cx + r, cy + 1.4));
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(cx - r, cy + 1.4),
                    size: D2D_SIZE_F {
                        width: r,
                        height: r,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target
                    .DrawGeometry(&geom, &brush, 1.6, &self.round_stroke);
            }
        }
    }

    unsafe fn draw_dock_tray_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 4.5, cy - 4.5), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(pt(cx - 6.2, cy + 0.6));
                sink.AddLine(pt(cx - 6.2, cy + 4.8));
                sink.AddLine(pt(cx + 6.2, cy + 4.8));
                sink.AddLine(pt(cx + 6.2, cy + 0.6));
                sink.AddLine(pt(cx + 4.5, cy - 4.5));
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                self.target
                    .DrawGeometry(&geom, &brush, 1.4, &self.round_stroke);
            }
        }
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 6.0, cy + 0.8), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(pt(cx - 2.6, cy + 0.8));
                sink.AddLine(pt(cx - 1.6, cy + 2.6));
                sink.AddLine(pt(cx + 1.6, cy + 2.6));
                sink.AddLine(pt(cx + 2.6, cy + 0.8));
                sink.AddLine(pt(cx + 6.0, cy + 0.8));
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                self.target
                    .DrawGeometry(&geom, &brush, 1.35, &self.round_stroke);
            }
        }
    }

    unsafe fn draw_dock_checklist_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        for dy in [-3.0f32, 3.0f32] {
            self.target.DrawLine(
                pt(cx - 6.2, cy + dy),
                pt(cx - 4.6, cy + dy + 1.6),
                &brush,
                1.4,
                &self.round_stroke,
            );
            self.target.DrawLine(
                pt(cx - 4.6, cy + dy + 1.6),
                pt(cx - 2.2, cy + dy - 1.6),
                &brush,
                1.4,
                &self.round_stroke,
            );
            self.target.DrawLine(
                pt(cx + 0.2, cy + dy),
                pt(cx + 6.2, cy + dy),
                &brush,
                1.4,
                &self.round_stroke,
            );
        }
    }

    unsafe fn draw_dock_gear_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        let outer_r = 4.6;
        let tooth_r = 6.5;
        self.target.DrawEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: outer_r,
                radiusY: outer_r,
            },
            &brush,
            1.5,
            None,
        );
        self.target.DrawEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx, cy),
                radiusX: 1.9,
                radiusY: 1.9,
            },
            &brush,
            1.3,
            None,
        );
        for i in 0..8 {
            let angle = (i as f32) * (PI / 4.0);
            let c = angle.cos();
            let s = angle.sin();
            self.target.DrawLine(
                pt(cx + outer_r * c, cy + outer_r * s),
                pt(cx + tooth_r * c, cy + tooth_r * s),
                &brush,
                1.7,
                &self.round_stroke,
            );
        }
    }

    unsafe fn draw_music_lyrics_split(
        &self,
        notch_geom: &ID2D1PathGeometry,
        w: f32,
        h: f32,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        self.draw_ambient_bottom_glow(notch_geom, w, h, modules.music.ambient_rgb(), 0.62);

        let art_rect = RectF::new(38.0, 24.0, 106.0, 92.0);
        if let Some(art) = &modules.music.artwork {
            self.draw_rounded_artwork(art_rect, 13.0, art);
        } else {
            if let Ok(art_bg) = self.brush(rgb(25, 26, 30)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: art_rect.to_d2d(),
                        radiusX: 13.0,
                        radiusY: 13.0,
                    },
                    &art_bg,
                );
            }
            self.draw_music_note_icon(art_rect.center().0, art_rect.center().1);
        }

        if let (Ok(white), Ok(muted)) = (
            self.brush(rgb(255, 255, 255)),
            self.brush(rgb(156, 163, 175)),
        ) {
            self.draw_text(
                modules.music.display_title_for(lang),
                &self.formats.music_title,
                RectF::new(120.0, 44.0, 294.0, 68.0),
                &white,
            );
            if let Some(sub) = modules.music.display_subtitle() {
                self.draw_text(
                    &sub,
                    &self.formats.small_muted,
                    RectF::new(120.0, 68.0, 294.0, 88.0),
                    &muted,
                );
            }

            let elapsed = modules.music.formatted_elapsed();
            let remaining = modules.music.formatted_remaining();
            self.draw_text(
                &elapsed,
                &self.formats.small_muted,
                RectF::new(38.0, 102.0, 82.0, 122.0),
                &white,
            );
            self.draw_text(
                &remaining,
                &self.formats.music_time_right,
                RectF::new(244.0, 102.0, 296.0, 122.0),
                &white,
            );
        }

        let bar_l = 84.0;
        let bar_r = 242.0;
        let bar_y = 110.0;
        if let (Ok(track), Ok(fill)) = (
            self.brush(rgba(255, 255, 255, 0.22)),
            self.brush(rgb(255, 255, 255)),
        ) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(bar_l, bar_y, bar_r, bar_y + 4.0).to_d2d(),
                    radiusX: 2.0,
                    radiusY: 2.0,
                },
                &track,
            );
            let ratio = modules.music.progress_ratio();
            if ratio > 0.0 {
                let fw = ((bar_r - bar_l) * ratio).max(4.0);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(bar_l, bar_y, bar_l + fw, bar_y + 4.0).to_d2d(),
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    &fill,
                );
            }
        }

        if let Some(r) = region_for(regions, UiAction::MusicLyrics) {
            let (cx, cy) = r.center();
            self.draw_lyrics_filled_badge(cx, cy);
        }
        if let Some(r) = region_for(regions, UiAction::MusicPrev) {
            let (cx, cy) = r.center();
            self.draw_skip_icon(cx, cy, false, true);
            let _ = hovered;
        }
        if let Some(r) = region_for(regions, UiAction::MusicPlayPause) {
            let (cx, cy) = r.center();
            self.draw_play_pause_icon(cx, cy, modules.music.playing, true);
        }
        if let Some(r) = region_for(regions, UiAction::MusicNext) {
            let (cx, cy) = r.center();
            self.draw_skip_icon(cx, cy, true, true);
        }

        if let Ok(div_b) = self.brush(rgba(255, 255, 255, 0.10)) {
            self.target
                .DrawLine(pt(306.0, 24.0), pt(306.0, h - 24.0), &div_b, 1.0, None);
        }

        let visible = modules.music.visible_lyric_window(4);
        if visible.is_empty() {
            if let Ok(muted) = self.brush(rgb(142, 148, 160)) {
                self.draw_text(
                    lang.tr("Lyrics not available", "Letras no disponibles"),
                    &self.formats.card_empty,
                    RectF::new(318.0, 24.0, w - 24.0, h - 24.0),
                    &muted,
                );
            }
            return;
        }

        let active_idx = modules.music.active_lyric_index().unwrap_or(0);
        for (lyric_idx, line, is_active) in visible {
            let Some(row_rect) = region_for(regions, UiAction::MusicSeekLyric(lyric_idx)) else {
                continue;
            };
            let is_hov = hovered == Some(UiAction::MusicSeekLyric(lyric_idx));
            if is_hov {
                if let Ok(hov_b) = self.brush(rgba(255, 255, 255, 0.08)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: row_rect.to_d2d(),
                            radiusX: 8.0,
                            radiusY: 8.0,
                        },
                        &hov_b,
                    );
                }
            }
            let (fmt, color) = if is_active {
                (&self.formats.lyric_active, rgb(255, 255, 255))
            } else if lyric_idx < active_idx {
                (&self.formats.lyric_dim, rgba(168, 178, 194, 0.56))
            } else {
                (&self.formats.lyric_dim, rgba(203, 213, 225, 0.68))
            };
            if let Ok(text_b) = self.brush(color) {
                self.draw_text(
                    &line.text,
                    fmt,
                    RectF::new(row_rect.left + 4.0, row_rect.top, row_rect.right - 4.0, row_rect.bottom),
                    &text_b,
                );
            }
        }
    }

    unsafe fn draw_lyrics_filled_badge(&self, cx: f32, cy: f32) {
        if let (Ok(white), Ok(dark)) = (self.brush(rgb(255, 255, 255)), self.brush(rgb(20, 26, 40))) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(cx - 9.0, cy - 7.0, cx + 9.0, cy + 5.0).to_d2d(),
                    radiusX: 3.8,
                    radiusY: 3.8,
                },
                &white,
            );
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(cx - 4.5, cy + 4.5), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(cx - 6.0, cy + 8.5));
                    sink.AddLine(pt(cx - 0.5, cy + 4.5));
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.FillGeometry(&geom, &white, None);
                }
            }
            for dx in [-2.6f32, 2.6f32] {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx + dx, cy - 1.0),
                        radiusX: 1.4,
                        radiusY: 1.4,
                    },
                    &dark,
                );
            }
        }
    }

    unsafe fn draw_music_page(
        &self,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let art_rect = RectF::new(56.0, 22.0, 124.0, 90.0);
        if let Some(art) = &modules.music.artwork {
            self.draw_rounded_artwork(art_rect, 14.0, art);
        } else {
            if let Ok(art_bg) = self.brush(rgb(25, 26, 30)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: art_rect.to_d2d(),
                        radiusX: 14.0,
                        radiusY: 14.0,
                    },
                    &art_bg,
                );
            }
            self.draw_music_note_icon(art_rect.center().0, art_rect.center().1);
        }

        if let (Ok(white), Ok(muted)) = (self.brush(rgb(255, 255, 255)), self.brush(rgb(118, 122, 132))) {
            self.draw_text(
                modules.music.display_title_for(lang),
                &self.formats.music_title,
                RectF::new(146.0, 48.0, 430.0, 74.0),
                &white,
            );
            if let Some(artist) = &modules.music.artist {
                self.draw_text(
                    artist,
                    &self.formats.small_muted,
                    RectF::new(146.0, 74.0, 430.0, 94.0),
                    &muted,
                );
            }

            let elapsed = modules.music.formatted_elapsed();
            let remaining = modules.music.formatted_remaining();
            self.draw_text(
                &elapsed,
                &self.formats.music_time_left,
                RectF::new(56.0, 102.0, 112.0, 124.0),
                &muted,
            );
            self.draw_text(
                &remaining,
                &self.formats.music_time_right,
                RectF::new(374.0, 102.0, 438.0, 124.0),
                &muted,
            );
        }

        let bar_left = 116.0;
        let bar_right = 370.0;
        let bar_y = 112.0;
        if let (Ok(track), Ok(fill)) = (self.brush(rgb(38, 40, 46)), self.brush(rgb(255, 255, 255))) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(bar_left, bar_y, bar_right, bar_y + 4.0).to_d2d(),
                    radiusX: 2.0,
                    radiusY: 2.0,
                },
                &track,
            );
            let ratio = modules.music.progress_ratio();
            if ratio > 0.0 {
                let fill_w = (bar_right - bar_left) * ratio;
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(bar_left, bar_y, bar_left + fill_w.max(4.0), bar_y + 4.0)
                            .to_d2d(),
                        radiusX: 2.0,
                        radiusY: 2.0,
                    },
                    &fill,
                );
            }
        }

        if let Some(r) = region_for(regions, UiAction::MusicLyrics) {
            let (cx, cy) = r.center();
            let active = modules.music.lyrics_open || hovered == Some(UiAction::MusicLyrics);
            self.draw_lyrics_icon(cx, cy, active);
        }
        if let Some(r) = region_for(regions, UiAction::MusicPrev) {
            let (cx, cy) = r.center();
            self.draw_skip_icon(cx, cy, false, hovered == Some(UiAction::MusicPrev));
        }
        if let Some(r) = region_for(regions, UiAction::MusicPlayPause) {
            let (cx, cy) = r.center();
            self.draw_play_pause_icon(
                cx,
                cy,
                modules.music.playing,
                hovered == Some(UiAction::MusicPlayPause),
            );
        }
        if let Some(r) = region_for(regions, UiAction::MusicNext) {
            let (cx, cy) = r.center();
            self.draw_skip_icon(cx, cy, true, hovered == Some(UiAction::MusicNext));
        }
        if let Some(r) = region_for(regions, UiAction::MusicVolume) {
            let (cx, cy) = r.center();
            self.draw_speaker_icon(
                cx,
                cy,
                modules.music.muted,
                hovered == Some(UiAction::MusicVolume),
            );
        }
    }

    unsafe fn draw_pomodoro_page(
        &self,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let focus = &modules.focus;
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(138, 141, 150)) else {
            return;
        };
        let Ok(purple) = self.brush(rgb(147, 83, 255)) else {
            return;
        };
        let Ok(divider) = self.brush(rgb(34, 36, 42)) else {
            return;
        };

        self.draw_text(
            "Pomodoro",
            &self.formats.page_title,
            RectF::new(48.0, 14.0, 185.0, 38.0),
            &white,
        );

        let phase_line = format!(
            "{} · {} {} {}",
            focus.phase.label_for(lang),
            focus.current_session,
            lang.tr("of", "de"),
            focus.sessions_per_round
        );
        self.draw_text(
            &phase_line,
            &self.formats.small_muted,
            RectF::new(48.0, 50.0, 224.0, 68.0),
            &muted,
        );

        self.draw_text(
            &focus.formatted_remaining(),
            &self.formats.big_num,
            RectF::new(48.0, 68.0, 224.0, 114.0),
            &white,
        );

        let mins_text = format!("{} min", focus.phase_minutes());
        self.draw_text(
            &mins_text,
            &self.formats.medium_bold,
            RectF::new(48.0, 118.0, 114.0, 140.0),
            &white,
        );
        self.draw_text(
            focus.status_label_for(lang),
            &self.formats.medium_bold,
            RectF::new(112.0, 118.0, 210.0, 140.0),
            &purple,
        );

        let bar_l = 48.0;
        let bar_r = 222.0;
        let bar_y = 148.0;
        if let Ok(track) = self.brush(rgb(38, 40, 46)) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(bar_l, bar_y, bar_r, bar_y + 5.0).to_d2d(),
                    radiusX: 2.5,
                    radiusY: 2.5,
                },
                &track,
            );
            let ratio = focus.progress_ratio();
            if ratio > 0.0 {
                let fw = ((bar_r - bar_l) * ratio).max(5.0);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(bar_l, bar_y, bar_l + fw, bar_y + 5.0).to_d2d(),
                        radiusX: 2.5,
                        radiusY: 2.5,
                    },
                    &purple,
                );
            }
        }

        self.target
            .DrawLine(pt(242.0, 54.0), pt(242.0, 156.0), &divider, 1.0, None);

        self.draw_text(
            "This round",
            &self.formats.medium_muted,
            RectF::new(258.0, 60.0, 330.0, 82.0),
            &muted,
        );

        if let Some(start_rect) = region_for(regions, UiAction::PomodoroStartPause) {
            let is_hov = hovered == Some(UiAction::PomodoroStartPause);
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: if is_hov {
                        rgb(120, 108, 255)
                    } else {
                        rgb(104, 92, 255)
                    },
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: if is_hov {
                        rgb(176, 102, 255)
                    } else {
                        rgb(158, 84, 255)
                    },
                },
            ];
            if let Ok(col) = self.target.CreateGradientStopCollection(
                &stops,
                D2D1_GAMMA_2_2,
                D2D1_EXTEND_MODE_CLAMP,
            ) {
                let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                    startPoint: pt(start_rect.left, start_rect.top),
                    endPoint: pt(start_rect.right, start_rect.bottom),
                };
                if let Ok(grad) = self.target.CreateLinearGradientBrush(&props, None, &col) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: start_rect.to_d2d(),
                            radiusX: 15.0,
                            radiusY: 15.0,
                        },
                        &grad,
                    );
                }
            }
            let btn_text = if focus.running { "Pause" } else { "Start" };
            self.draw_text(btn_text, &self.formats.btn_center, start_rect, &white);
        }

        if let Some(reset_rect) = region_for(regions, UiAction::PomodoroReset) {
            let (cx, cy) = reset_rect.center();
            let bg = if hovered == Some(UiAction::PomodoroReset) {
                rgb(46, 48, 56)
            } else {
                rgb(28, 30, 36)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 14.0,
                        radiusY: 14.0,
                    },
                    &bg_b,
                );
            }
            self.draw_reset_icon(cx, cy);
        }

        let seg_y = 104.0;
        let seg_w = 29.0;
        let dot_gap = 10.0;
        let mut sx = 258.0;
        if let Ok(seg_dim) = self.brush(rgb(38, 40, 46)) {
            for idx in 1..=4u8 {
                let is_done = idx < focus.current_session
                    || (idx == focus.current_session && focus.running);
                let seg_brush = if is_done { &purple } else { &seg_dim };
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(sx, seg_y, sx + seg_w, seg_y + 6.0).to_d2d(),
                        radiusX: 3.0,
                        radiusY: 3.0,
                    },
                    seg_brush,
                );
                let label_brush = if idx == focus.current_session {
                    &white
                } else {
                    &muted
                };
                self.draw_text(
                    &idx.to_string(),
                    &self.formats.small_center,
                    RectF::new(sx, seg_y + 13.0, sx + seg_w, seg_y + 30.0),
                    label_brush,
                );
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(sx + seg_w + dot_gap * 0.5, seg_y + 3.0),
                        radiusX: 2.1,
                        radiusY: 2.1,
                    },
                    &seg_dim,
                );
                sx += seg_w + dot_gap;
            }
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(sx, seg_y, sx + 22.0, seg_y + 6.0).to_d2d(),
                    radiusX: 3.0,
                    radiusY: 3.0,
                },
                &seg_dim,
            );
            self.draw_text(
                "Long",
                &self.formats.small_center,
                RectF::new(sx - 5.0, seg_y + 13.0, sx + 28.0, seg_y + 30.0),
                &muted,
            );
        }

        self.draw_text(
            &focus.formatted_round_summary(),
            &self.formats.small_muted,
            RectF::new(258.0, 140.0, 446.0, 158.0),
            &muted,
        );
    }

    unsafe fn draw_water_page(
        &self,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let water = &modules.water;
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(142, 146, 155)) else {
            return;
        };
        let Ok(cyan) = self.brush(rgb(56, 189, 248)) else {
            return;
        };
        let Ok(divider) = self.brush(rgb(34, 36, 42)) else {
            return;
        };

        self.draw_text(
            lang.tr("Water", "Agua"),
            &self.formats.page_title,
            RectF::new(48.0, 14.0, 104.0, 38.0),
            &white,
        );
        self.draw_text(
            lang.tr("Reminder", "Aviso"),
            &self.formats.medium_bold,
            RectF::new(102.0, 15.0, 184.0, 38.0),
            &cyan,
        );

        let liters_str = format!("{:.1}", water.liters_consumed());
        let goal_str = format!("/ {:.1} L", water.liters_goal());
        self.draw_text(
            &liters_str,
            &self.formats.big_num,
            RectF::new(48.0, 48.0, 114.0, 92.0),
            &white,
        );
        self.draw_text(
            &goal_str,
            &self.formats.medium_muted,
            RectF::new(104.0, 68.0, 166.0, 90.0),
            &muted,
        );

        if let Some(toggle_rect) = region_for(regions, UiAction::WaterToggleBell) {
            self.draw_water_toggle(
                toggle_rect,
                water.reminder_enabled,
                hovered == Some(UiAction::WaterToggleBell),
            );
        }

        let pct = water.percent_int();
        self.draw_text(
            "Today ·",
            &self.formats.small_muted,
            RectF::new(48.0, 92.0, 94.0, 110.0),
            &muted,
        );
        let pct_label = format!("{pct}%");
        self.draw_text(
            &pct_label,
            &self.formats.small_muted,
            RectF::new(92.0, 92.0, 128.0, 110.0),
            &cyan,
        );
        let rem_offset = if pct >= 100 {
            130.0
        } else if pct >= 10 {
            122.0
        } else {
            116.0
        };
        self.draw_text(
            &format!("· {}", water.next_reminder_label()),
            &self.formats.small_muted,
            RectF::new(rem_offset, 92.0, 214.0, 110.0),
            &muted,
        );

        let bar_l = 48.0;
        let bar_r = 212.0;
        let bar_y = 113.0;
        if let Ok(track) = self.brush(rgb(38, 40, 46)) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(bar_l, bar_y, bar_r, bar_y + 4.5).to_d2d(),
                    radiusX: 2.25,
                    radiusY: 2.25,
                },
                &track,
            );
            let fill_w = ((bar_r - bar_l) * water.progress_ratio()).max(if water.consumed_ml > 0 { 5.0 } else { 0.0 });
            if fill_w > 0.0 {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(bar_l, bar_y, bar_l + fill_w, bar_y + 4.5).to_d2d(),
                        radiusX: 2.25,
                        radiusY: 2.25,
                    },
                    &cyan,
                );
            }
        }

        if let Some(drink_rect) = region_for(regions, UiAction::WaterDrink) {
            let bg = if hovered == Some(UiAction::WaterDrink) {
                rgb(20, 96, 152)
            } else {
                rgb(13, 74, 122)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: drink_rect.to_d2d(),
                        radiusX: 15.0,
                        radiusY: 15.0,
                    },
                    &bg_b,
                );
            }
            self.draw_droplet_icon(drink_rect.left + 17.0, drink_rect.center().1, 6.2, rgb(94, 210, 255));
            self.draw_text(
                lang.tr("Drink", "Beber"),
                &self.formats.btn_label,
                RectF::new(drink_rect.left + 30.0, drink_rect.top, drink_rect.right - 4.0, drink_rect.bottom),
                &white,
            );
        }

        if let Some(set_rect) = region_for(regions, UiAction::WaterSettings) {
            let bg = if hovered == Some(UiAction::WaterSettings) {
                rgb(44, 46, 54)
            } else {
                rgb(27, 28, 32)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: set_rect.to_d2d(),
                        radiusX: 15.0,
                        radiusY: 15.0,
                    },
                    &bg_b,
                );
            }
            self.draw_sliders_icon(set_rect.left + 16.0, set_rect.center().1);
            self.draw_text(
                lang.tr("Settings", "Ajustes"),
                &self.formats.btn_label,
                RectF::new(set_rect.left + 29.0, set_rect.top, set_rect.right - 4.0, set_rect.bottom),
                &white,
            );
        }

        self.target
            .DrawLine(pt(226.0, 54.0), pt(226.0, 156.0), &divider, 1.0, None);

        if let Ok(dim) = self.brush(rgb(72, 76, 86)) {
            let gauge_active = water.view_mode == WaterViewMode::Gauge;
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(396.0, 62.0),
                    radiusX: if gauge_active { 3.0 } else { 2.0 },
                    radiusY: if gauge_active { 3.0 } else { 2.0 },
                },
                if gauge_active { &white } else { &dim },
            );
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(406.0, 62.0),
                    radiusX: if gauge_active { 2.0 } else { 3.0 },
                    radiusY: if gauge_active { 2.0 } else { 3.0 },
                },
                if gauge_active { &dim } else { &white },
            );
        }

        match water.view_mode {
            WaterViewMode::Gauge => {
                self.draw_water_gauge(330.0, 108.0, 39.0, water.progress_ratio(), pct);
            }
            WaterViewMode::HourlyChart => {
                self.draw_water_hourly_chart(&water.hourly_ml);
            }
        }
    }

    unsafe fn draw_water_hourly_chart(&self, hourly_ml: &[u32; 8]) {
        let Ok(muted) = self.brush(rgb(122, 128, 140)) else {
            return;
        };
        let Ok(grid) = self.brush(rgba(120, 130, 150, 0.22)) else {
            return;
        };
        let Ok(track) = self.brush(rgb(20, 23, 30)) else {
            return;
        };

        let chart_top = 74.0;
        let chart_bottom = 136.0;
        let chart_h = chart_bottom - chart_top;
        let chart_left = 246.0;
        let chart_right = 388.0;

        for (y, label) in [
            (chart_top, "400"),
            (chart_top + chart_h * 0.5, "200"),
            (chart_bottom, "0 ml"),
        ] {
            self.target.DrawLine(
                pt(chart_left, y),
                pt(chart_right, y),
                &grid,
                1.0,
                &self.dashed_stroke,
            );
            self.draw_text(
                label,
                &self.formats.micro_muted,
                RectF::new(chart_right + 5.0, y - 7.0, chart_right + 42.0, y + 7.0),
                &muted,
            );
        }

        let bar_w = 8.4;
        let step = 17.5;
        let start_x = chart_left + 4.0;

        let stops = [
            D2D1_GRADIENT_STOP {
                position: 0.0,
                color: rgb(96, 210, 255),
            },
            D2D1_GRADIENT_STOP {
                position: 1.0,
                color: rgb(37, 99, 235),
            },
        ];
        let stop_col = self.target.CreateGradientStopCollection(
            &stops,
            D2D1_GAMMA_2_2,
            D2D1_EXTEND_MODE_CLAMP,
        );

        for (idx, &ml) in hourly_ml.iter().enumerate() {
            let x = start_x + (idx as f32) * step;
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(x, chart_top, x + bar_w, chart_bottom).to_d2d(),
                    radiusX: 4.2,
                    radiusY: 4.2,
                },
                &track,
            );

            let ratio = (ml as f32 / 400.0).clamp(0.0, 1.0);
            if ratio > 0.02 {
                let bh = (chart_h * ratio).max(8.0);
                let top = chart_bottom - bh;
                if let Ok(ref col) = stop_col {
                    let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                        startPoint: pt(x, top),
                        endPoint: pt(x, chart_bottom),
                    };
                    if let Ok(grad) = self.target.CreateLinearGradientBrush(&props, None, col) {
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: RectF::new(x, top, x + bar_w, chart_bottom).to_d2d(),
                                radiusX: 4.2,
                                radiusY: 4.2,
                            },
                            &grad,
                        );
                    }
                }
            }

            if idx == 0 || idx == 3 || idx == 6 {
                let hr = 9 + idx;
                self.draw_text(
                    &format!("{hr:02}"),
                    &self.formats.micro_center,
                    RectF::new(x - 6.0, chart_bottom + 4.0, x + bar_w + 6.0, chart_bottom + 18.0),
                    &muted,
                );
            }
        }
    }

    unsafe fn draw_widgets_page(
        &self,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };

        self.draw_text(
            "Widgets",
            &self.formats.page_title,
            RectF::new(48.0, 14.0, 156.0, 38.0),
            &white,
        );

        let left_card = RectF::new(52.0, 48.0, 240.0, 160.0);
        let right_card = RectF::new(252.0, 48.0, 440.0, 160.0);
        if let (Ok(card_bg), Ok(card_border)) =
            (self.brush(rgb(18, 20, 24)), self.brush(rgb(32, 35, 42)))
        {
            for card in [left_card, right_card] {
                let rr = D2D1_ROUNDED_RECT {
                    rect: card.to_d2d(),
                    radiusX: 14.0,
                    radiusY: 14.0,
                };
                self.target.FillRoundedRectangle(&rr, &card_bg);
                self.target.DrawRoundedRectangle(&rr, &card_border, 1.0, None);
            }
        }

        self.draw_widget_slot(left_card, style.widget_left, modules, battery, clock, style);
        self.draw_widget_slot(right_card, style.widget_right, modules, battery, clock, style);
    }

    unsafe fn draw_widget_slot(
        &self,
        card: RectF,
        widget_id: u32,
        modules: &AppModules,
        battery: BatteryStatus,
        clock: LocalClock,
        style: NotchVisualStyle,
    ) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(138, 142, 152)) else {
            return;
        };
        let Ok(green) = self.brush(rgb(34, 197, 94)) else {
            return;
        };
        let Ok(blue) = self.brush(rgb(37, 99, 235)) else {
            return;
        };

        let ox = card.left;
        let oy = card.top;

        match widget_id {
            0 => {
                self.draw_text(
                    "THIS WEEK",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, ox + 128.0, oy + 22.0),
                    &muted,
                );
                let (week_labels, today_idx) = if style.week_monday {
                    (
                        ["M", "T", "W", "T", "F", "S", "S"],
                        match clock.day_of_week {
                            0 => 6i32,
                            d => (d as i32) - 1,
                        },
                    )
                } else {
                    (["S", "M", "T", "W", "T", "F", "S"], clock.day_of_week as i32)
                };
                let start_day = (clock.day as i32) - today_idx;
                let col_w = 24.5;
                let strip_x = ox + 8.0;
                let dot_colors = [
                    Some(rgb(59, 130, 246)),
                    None,
                    None,
                    Some(rgb(34, 197, 94)),
                    Some(rgb(239, 68, 68)),
                    None,
                    Some(rgb(245, 158, 11)),
                ];

                for i in 0..7usize {
                    let cx_l = strip_x + (i as f32) * col_w;
                    let cx = cx_l + col_w * 0.5;
                    self.draw_text(
                        week_labels[i],
                        &self.formats.micro_center,
                        RectF::new(cx_l, oy + 24.0, cx_l + col_w, oy + 37.0),
                        &muted,
                    );

                    let raw_day = start_day + (i as i32);
                    let display_day = if raw_day <= 0 {
                        (30 + raw_day) as u32
                    } else if raw_day > 30 {
                        (raw_day - 30) as u32
                    } else {
                        raw_day as u32
                    };
                    let is_today = i as i32 == today_idx;
                    if is_today {
                        self.target.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx, oy + 47.0),
                                radiusX: 9.2,
                                radiusY: 9.2,
                            },
                            &blue,
                        );
                    }
                    let day_brush = if is_today { &white } else { &muted };
                    self.draw_text(
                        &display_day.to_string(),
                        if is_today {
                            &self.formats.micro_center_bold
                        } else {
                            &self.formats.micro_center
                        },
                        RectF::new(cx_l, oy + 38.0, cx_l + col_w, oy + 56.0),
                        day_brush,
                    );
                    if let Some(col) = dot_colors[i] {
                        if let Ok(db) = self.brush(col) {
                            self.target.FillEllipse(
                                &D2D1_ELLIPSE {
                                    point: pt(cx, oy + 60.5),
                                    radiusX: 1.7,
                                    radiusY: 1.7,
                                },
                                &db,
                            );
                        }
                    }
                }

                let pending_count = modules.todo.items.iter().filter(|t| !t.done).count();
                let tasks_label = if pending_count == 1 {
                    "1 task today".to_string()
                } else {
                    format!("{pending_count} tasks today")
                };
                let next_task = modules
                    .todo
                    .items
                    .iter()
                    .find(|t| !t.done)
                    .map(|t| format!("Next: {}", t.title))
                    .unwrap_or_else(|| "Next: Weekly sync, 11:00".to_string());

                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(ox + 14.0, oy + 80.0),
                        radiusX: 3.0,
                        radiusY: 3.0,
                    },
                    &green,
                );
                self.draw_text(
                    &tasks_label,
                    &self.formats.btn_label,
                    RectF::new(ox + 23.0, oy + 71.0, card.right - 8.0, oy + 89.0),
                    &white,
                );
                self.draw_text(
                    &next_task,
                    &self.formats.micro_muted,
                    RectF::new(ox + 23.0, oy + 89.0, card.right - 8.0, oy + 104.0),
                    &muted,
                );
            }
            1 => {
                self.draw_text(
                    style.lang.tr("WATER", "AGUA"),
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                let cx = ox + 46.0;
                let cy = oy + 64.0;
                let ratio = modules.water.progress_ratio().clamp(0.05, 0.995);
                if let Ok(track) = self.brush(rgb(18, 44, 68)) {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: 22.0,
                            radiusY: 22.0,
                        },
                        &track,
                        4.5,
                        None,
                    );
                }
                if let Ok(cyan) = self.brush(rgb(56, 189, 248)) {
                    self.draw_arc(cx, cy, 22.0, -90.0, 360.0 * ratio, 4.5, &cyan);
                    self.draw_droplet_icon(cx, cy + 1.0, 7.5, rgb(56, 189, 248));
                    self.draw_text(
                        &format!("{}%", modules.water.percent_int()),
                        &self.formats.battery_big,
                        RectF::new(ox + 84.0, oy + 34.0, card.right - 8.0, oy + 66.0),
                        &white,
                    );
                    self.draw_text(
                        &format!("{} ml", modules.water.consumed_ml),
                        &self.formats.btn_label,
                        RectF::new(ox + 84.0, oy + 64.0, card.right - 8.0, oy + 82.0),
                        &cyan,
                    );
                }
                self.draw_text(
                    &format!("{} {} ml", style.lang.tr("Goal", "Meta"), modules.water.goal_ml),
                    &self.formats.small_muted,
                    RectF::new(ox + 84.0, oy + 80.0, card.right - 8.0, oy + 98.0),
                    &muted,
                );
            }
            2 => {
                self.draw_text(
                    style.lang.tr("FOCUS TODAY", "ENFOQUE HOY"),
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                let phase = modules.focus.phase.label_for(style.lang);
                let mins_done = modules.focus.completed_sessions * (modules.focus.focus_seconds / 60);
                if let Ok(purple) = self.brush(rgb(167, 139, 250)) {
                    self.draw_text(
                        &modules.focus.formatted_remaining(),
                        &self.formats.battery_big,
                        RectF::new(ox + 12.0, oy + 26.0, card.right - 12.0, oy + 58.0),
                        &white,
                    );
                    self.draw_text(
                        phase,
                        &self.formats.btn_label,
                        RectF::new(ox + 12.0, oy + 60.0, card.right - 12.0, oy + 78.0),
                        &purple,
                    );
                }
                self.draw_text(
                    &format!("{} sessions · {} min", modules.focus.completed_sessions, mins_done),
                    &self.formats.small_muted,
                    RectF::new(ox + 12.0, oy + 82.0, card.right - 12.0, oy + 102.0),
                    &muted,
                );
            }
            3 => {
                self.draw_text(
                    "WORLD CLOCK",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                let c1 = WORLD_CLOCK_CITIES[(style.world_clock_1 as usize) % WORLD_CLOCK_CITIES.len()];
                let c2 = WORLD_CLOCK_CITIES[(style.world_clock_2 as usize) % WORLD_CLOCK_CITIES.len()];
                for (idx, (city, offset_h)) in [c1, c2].into_iter().enumerate() {
                    let row_y = oy + 28.0 + (idx as f32) * 38.0;
                    let total_mins = (clock.hour as i32) * 60 + (clock.minute as i32) + offset_h * 60;
                    let wrapped = total_mins.rem_euclid(24 * 60);
                    let hh = wrapped / 60;
                    let mm = wrapped % 60;
                    let sign = if offset_h >= 0 { "+" } else { "" };
                    self.draw_text(
                        city,
                        &self.formats.btn_label,
                        RectF::new(ox + 12.0, row_y, ox + 114.0, row_y + 18.0),
                        &white,
                    );
                    self.draw_text(
                        &format!("UTC{sign}{offset_h}"),
                        &self.formats.micro_muted,
                        RectF::new(ox + 12.0, row_y + 16.0, ox + 114.0, row_y + 30.0),
                        &muted,
                    );
                    self.draw_text(
                        &format!("{hh:02}:{mm:02}"),
                        &self.formats.medium_bold,
                        RectF::new(ox + 116.0, row_y + 2.0, card.right - 12.0, row_y + 28.0),
                        &white,
                    );
                }
            }
            4 => {
                self.draw_text(
                    "BATTERY",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, ox + 128.0, oy + 22.0),
                    &muted,
                );
                let pct = battery.percent.unwrap_or(100);
                let ring_cx = ox + 46.0;
                let ring_cy = oy + 64.0;
                if let Ok(halo) = self.brush(rgba(34, 197, 94, 0.14)) {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(ring_cx, ring_cy),
                            radiusX: 29.5,
                            radiusY: 29.5,
                        },
                        &halo,
                        3.5,
                        None,
                    );
                }
                self.draw_charging_ring(ring_cx, ring_cy, 22.5, 4.5, pct, battery.ac_connected, true);

                self.draw_text(
                    &format!("{pct}%"),
                    &self.formats.battery_big,
                    RectF::new(ox + 86.0, oy + 34.0, card.right - 8.0, oy + 66.0),
                    &white,
                );
                self.draw_text(
                    if battery.ac_connected {
                        style.lang.tr("Charging", "Cargando")
                    } else {
                        style.lang.tr("On Battery", "Con batería")
                    },
                    &self.formats.btn_label,
                    RectF::new(ox + 86.0, oy + 64.0, card.right - 8.0, oy + 82.0),
                    &green,
                );
                self.draw_text(
                    if battery.ac_connected {
                        style.lang.tr("Plugged in", "Conectado")
                    } else {
                        style.lang.tr("Discharging", "Descargando")
                    },
                    &self.formats.small_muted,
                    RectF::new(ox + 86.0, oy + 80.0, card.right - 8.0, oy + 98.0),
                    &muted,
                );
            }
            5 => {
                self.draw_text(
                    "MOON",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                let day_of_year = (clock.month.saturating_sub(1) as u32) * 30 + (clock.day as u32);
                let cycle = (day_of_year % 30) as f32 / 29.53;
                let illum = ((1.0 - (cycle * std::f32::consts::TAU).cos()) * 50.0).round() as u32;
                let phase_name = if cycle < 0.12 || cycle > 0.88 {
                    "New Moon"
                } else if cycle < 0.38 {
                    "Waxing Crescent"
                } else if cycle < 0.62 {
                    "Full Moon"
                } else {
                    "Waning Gibbous"
                };
                let cx = ox + 42.0;
                let cy = oy + 66.0;
                if let (Ok(moon_b), Ok(cut_b)) =
                    (self.brush(rgb(250, 204, 21)), self.brush(rgb(18, 20, 24)))
                {
                    self.target.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx, cy),
                            radiusX: 18.0,
                            radiusY: 18.0,
                        },
                        &moon_b,
                    );
                    if illum < 92 {
                        let shift = 6.0 + (illum as f32 / 100.0) * 14.0;
                        self.target.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(cx + shift, cy - 3.0),
                                radiusX: 16.0,
                                radiusY: 16.0,
                            },
                            &cut_b,
                        );
                    }
                }
                self.draw_text(
                    &format!("{illum}%"),
                    &self.formats.battery_big,
                    RectF::new(ox + 76.0, oy + 34.0, card.right - 8.0, oy + 66.0),
                    &white,
                );
                self.draw_text(
                    phase_name,
                    &self.formats.btn_label,
                    RectF::new(ox + 76.0, oy + 66.0, card.right - 8.0, oy + 86.0),
                    &muted,
                );
            }
            6 => {
                let (label, target_m, target_d) = COUNTDOWN_TARGETS
                    [(style.countdown_target as usize) % COUNTDOWN_TARGETS.len()];
                let today_ord = (clock.month as i32) * 30 + (clock.day as i32);
                let target_ord = (target_m as i32) * 30 + (target_d as i32);
                let days_left = if target_ord >= today_ord {
                    target_ord - today_ord
                } else {
                    365 - (today_ord - target_ord)
                };
                self.draw_text(
                    "COUNTDOWN",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                if let Ok(amber) = self.brush(rgb(245, 158, 11)) {
                    self.draw_text(
                        &format!("{days_left}d"),
                        &self.formats.battery_big,
                        RectF::new(ox + 12.0, oy + 28.0, card.right - 12.0, oy + 60.0),
                        &white,
                    );
                    self.draw_text(
                        label,
                        &self.formats.btn_label,
                        RectF::new(ox + 12.0, oy + 62.0, card.right - 12.0, oy + 80.0),
                        &amber,
                    );
                }
                self.draw_text(
                    &format!("Target {:02}/{:02}", target_m, target_d),
                    &self.formats.small_muted,
                    RectF::new(ox + 12.0, oy + 82.0, card.right - 12.0, oy + 102.0),
                    &muted,
                );
            }
            _ => {
                self.draw_text(
                    "WEATHER",
                    &self.formats.widget_header,
                    RectF::new(ox + 12.0, oy + 6.0, card.right - 12.0, oy + 22.0),
                    &muted,
                );
                let cx = ox + 42.0;
                let cy = oy + 64.0;
                if let (Ok(sun_b), Ok(cloud_b)) =
                    (self.brush(rgb(250, 204, 21)), self.brush(rgb(206, 214, 228)))
                {
                    self.target.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cx - 5.0, cy - 6.0),
                            radiusX: 10.0,
                            radiusY: 10.0,
                        },
                        &sun_b,
                    );
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: RectF::new(cx - 12.0, cy - 1.0, cx + 16.0, cy + 12.0).to_d2d(),
                            radiusX: 6.5,
                            radiusY: 6.5,
                        },
                        &cloud_b,
                    );
                }
                self.draw_text(
                    "Offline",
                    &self.formats.medium_bold,
                    RectF::new(ox + 72.0, oy + 42.0, card.right - 8.0, oy + 64.0),
                    &white,
                );
                self.draw_text(
                    "Local mode",
                    &self.formats.small_muted,
                    RectF::new(ox + 72.0, oy + 64.0, card.right - 8.0, oy + 84.0),
                    &muted,
                );
            }
        }
    }

    unsafe fn draw_shelf_page(
        &self,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        lang: AppLang,
    ) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(130, 134, 144)) else {
            return;
        };

        self.draw_text(
            lang.tr("Shelf", "Bandeja"),
            &self.formats.page_title,
            RectF::new(48.0, 14.0, 170.0, 38.0),
            &white,
        );

        for (tab, label) in [
            (ShelfTab::Files, lang.tr("Files", "Archivos")),
            (ShelfTab::Clipboard, lang.tr("Clipboard", "Portapapeles")),
        ] {
            if let Some(tab_rect) = region_for(regions, UiAction::ShelfSelectTab(tab)) {
                let active = modules.shelf.active_tab == tab;
                let is_hov = hovered == Some(UiAction::ShelfSelectTab(tab));
                let bg = if active {
                    rgb(44, 48, 58)
                } else if is_hov {
                    rgb(28, 30, 36)
                } else {
                    rgb(18, 19, 23)
                };
                if let Ok(bg_b) = self.brush(bg) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: tab_rect.to_d2d(),
                            radiusX: 9.0,
                            radiusY: 9.0,
                        },
                        &bg_b,
                    );
                }
                self.draw_text(
                    label,
                    &self.formats.small_center,
                    tab_rect,
                    if active { &white } else { &muted },
                );
            }
        }

        if let Some(clear_rect) = region_for(regions, UiAction::ShelfClear) {
            let bg = if hovered == Some(UiAction::ShelfClear) {
                rgb(56, 58, 68)
            } else {
                rgb(30, 32, 38)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: clear_rect.to_d2d(),
                        radiusX: 9.0,
                        radiusY: 9.0,
                    },
                    &bg_b,
                );
            }
            self.draw_text("Clear", &self.formats.small_center, clear_rect, &white);
        }

        let drop_rect = RectF::new(50.0, 70.0, 442.0, 160.0);
        if let Ok(dash_b) = self.brush(rgb(64, 68, 78)) {
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: drop_rect.to_d2d(),
                    radiusX: 16.0,
                    radiusY: 16.0,
                },
                &dash_b,
                1.4,
                &self.dashed_stroke,
            );
        }

        match modules.shelf.active_tab {
            ShelfTab::Files => {
                if modules.shelf.files.is_empty() {
                    self.draw_shelf_tray_icon(246.0, 100.0);
                    self.draw_text(
                        "Drop files here",
                        &self.formats.btn_center,
                        RectF::new(110.0, 120.0, 382.0, 140.0),
                        &white,
                    );
                    self.draw_text(
                        "Drag out anytime · click to open or copy",
                        &self.formats.small_center,
                        RectF::new(90.0, 139.0, 402.0, 156.0),
                        &muted,
                    );
                } else {
                    let count = modules.shelf.files.len().min(4);
                    for idx in 0..count {
                        let Some(chip) = region_for(regions, UiAction::ShelfOpenFile(idx)) else {
                            continue;
                        };
                        let is_hov = hovered == Some(UiAction::ShelfOpenFile(idx));
                        let bg = if is_hov {
                            rgb(38, 41, 50)
                        } else {
                            rgb(22, 23, 28)
                        };
                        if let (Ok(bg_b), Ok(border_b)) =
                            (self.brush(bg), self.brush(rgb(48, 52, 62)))
                        {
                            let rr = D2D1_ROUNDED_RECT {
                                rect: chip.to_d2d(),
                                radiusX: 10.0,
                                radiusY: 10.0,
                            };
                            self.target.FillRoundedRectangle(&rr, &bg_b);
                            self.target.DrawRoundedRectangle(&rr, &border_b, 1.0, None);
                        }
                        let name = modules.shelf.file_name(idx).unwrap_or_default();
                        self.draw_text(
                            &name,
                            &self.formats.btn_label,
                            RectF::new(chip.left + 12.0, chip.top, chip.right - 10.0, chip.bottom),
                            &white,
                        );
                    }
                }
            }
            ShelfTab::Clipboard => {
                if modules.shelf.clipboard_items.is_empty() {
                    self.draw_text(
                        "Clipboard history is empty",
                        &self.formats.btn_center,
                        RectF::new(90.0, 96.0, 402.0, 118.0),
                        &white,
                    );
                    self.draw_text(
                        "Copied snippets appear here · click any row to copy again",
                        &self.formats.small_center,
                        RectF::new(70.0, 118.0, 422.0, 138.0),
                        &muted,
                    );
                } else {
                    let count = modules.shelf.clipboard_items.len().min(3);
                    for idx in 0..count {
                        let Some(row) = region_for(regions, UiAction::ShelfCopyClipboard(idx)) else {
                            continue;
                        };
                        let is_hov = hovered == Some(UiAction::ShelfCopyClipboard(idx));
                        let bg = if is_hov {
                            rgb(38, 41, 50)
                        } else {
                            rgb(22, 24, 30)
                        };
                        if let (Ok(bg_b), Ok(border_b)) =
                            (self.brush(bg), self.brush(rgb(46, 50, 60)))
                        {
                            let rr = D2D1_ROUNDED_RECT {
                                rect: row.to_d2d(),
                                radiusX: 8.0,
                                radiusY: 8.0,
                            };
                            self.target.FillRoundedRectangle(&rr, &bg_b);
                            self.target.DrawRoundedRectangle(&rr, &border_b, 1.0, None);
                        }
                        let text = &modules.shelf.clipboard_items[idx];
                        self.draw_text(
                            text,
                            &self.formats.btn_label,
                            RectF::new(row.left + 10.0, row.top, row.right - 10.0, row.bottom),
                            &white,
                        );
                    }
                }
            }
        }
    }

    unsafe fn draw_todolist_page(
        &self,
        hovered: Option<UiAction>,
        regions: &[HitRegion],
        modules: &AppModules,
        todo_ordered: bool,
        lang: AppLang,
    ) {
        let todo = &modules.todo;
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        let Ok(green) = self.brush(rgb(34, 197, 94)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(154, 158, 168)) else {
            return;
        };

        match lang {
            AppLang::En => {
                self.draw_text(
                    "Todo",
                    &self.formats.page_title,
                    RectF::new(48.0, 14.0, 96.0, 38.0),
                    &white,
                );
                self.draw_text(
                    "List",
                    &self.formats.page_title,
                    RectF::new(86.5, 14.0, 142.0, 38.0),
                    &green,
                );
            }
            AppLang::Es => {
                self.draw_text(
                    "Tareas",
                    &self.formats.page_title,
                    RectF::new(48.0, 14.0, 142.0, 38.0),
                    &white,
                );
            }
        }

        self.draw_bell_badge(396.0, 26.0);

        let ratio_str = format!("{}/{}", todo.count_done(), todo.items.len());
        self.draw_text(
            &ratio_str,
            &self.formats.big_num,
            RectF::new(48.0, 50.0, 134.0, 96.0),
            &white,
        );

        self.draw_calendar_badge(152.0, 74.0);

        self.draw_text(
            lang.tr("Task Done Today", "Completadas hoy"),
            &self.formats.medium_muted,
            RectF::new(48.0, 100.0, 224.0, 120.0),
            &muted,
        );

        if let Some(add_rect) = region_for(regions, UiAction::TodoAddToggle) {
            let bg = if todo.adding {
                rgb(22, 68, 42)
            } else if hovered == Some(UiAction::TodoAddToggle) {
                rgb(40, 42, 50)
            } else {
                rgb(24, 25, 30)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: add_rect.to_d2d(),
                        radiusX: 15.0,
                        radiusY: 15.0,
                    },
                    &bg_b,
                );
            }
            self.draw_plus_circle(add_rect.left + 16.0, add_rect.center().1);
            self.draw_text(
                "Add Task",
                &self.formats.btn_label,
                RectF::new(add_rect.left + 29.0, add_rect.top, add_rect.right - 4.0, add_rect.bottom),
                &white,
            );
        }

        if let Some(edit_rect) = region_for(regions, UiAction::TodoEditToggle) {
            let bg = if todo.edit_mode {
                rgb(46, 52, 66)
            } else if hovered == Some(UiAction::TodoEditToggle) {
                rgb(34, 36, 44)
            } else {
                rgb(18, 19, 23)
            };
            if let Ok(bg_b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: edit_rect.to_d2d(),
                        radiusX: 15.0,
                        radiusY: 15.0,
                    },
                    &bg_b,
                );
            }
            let edit_color = if todo.edit_mode {
                rgb(255, 255, 255)
            } else {
                rgb(120, 124, 134)
            };
            self.draw_pencil_icon(edit_rect.left + 15.0, edit_rect.center().1, edit_color);
            if let Ok(text_b) = self.brush(edit_color) {
                self.draw_text(
                    "Edit Task",
                    &self.formats.btn_label,
                    RectF::new(edit_rect.left + 28.0, edit_rect.top, edit_rect.right - 4.0, edit_rect.bottom),
                    &text_b,
                );
            }
        }

        let card_rect = RectF::new(238.0, 50.0, 442.0, 160.0);
        if todo.items.is_empty() && !todo.adding {
            if let Ok(card_bg) = self.brush(rgb(18, 19, 22)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: card_rect.to_d2d(),
                        radiusX: 18.0,
                        radiusY: 18.0,
                    },
                    &card_bg,
                );
            }
            self.draw_checklist_badge(card_rect.center().0, 92.0);
            self.draw_text(
                "No tasks.",
                &self.formats.card_empty,
                RectF::new(card_rect.left, 118.0, card_rect.right, 144.0),
                &muted,
            );
        } else {
            if todo.adding {
                let input_rect = RectF::new(242.0, 52.0, 438.0, 78.0);
                if let Ok(in_bg) = self.brush(rgb(24, 28, 34)) {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: input_rect.to_d2d(),
                        radiusX: 9.0,
                        radiusY: 9.0,
                    };
                    self.target.FillRoundedRectangle(&rr, &in_bg);
                    self.target.DrawRoundedRectangle(&rr, &green, 1.2, None);
                }
                let display = if todo.draft_input.is_empty() {
                    "Type task, press Enter...".to_string()
                } else {
                    format!("{}|", todo.draft_input)
                };
                let txt_brush = if todo.draft_input.is_empty() {
                    &muted
                } else {
                    &white
                };
                self.draw_text(
                    &display,
                    &self.formats.btn_label,
                    RectF::new(input_rect.left + 8.0, input_rect.top, input_rect.right - 6.0, input_rect.bottom),
                    txt_brush,
                );
            }

            let max_rows = if todo.adding { 2 } else { 3 };
            let ordered_indices = todo_display_order(todo, todo_ordered);
            for idx in ordered_indices.into_iter().take(max_rows) {
                let Some(row_rect) = region_for(regions, UiAction::TodoToggleItem(idx)) else {
                    continue;
                };
                let item = &todo.items[idx];
                let (_, cy) = row_rect.center();
                let is_hov = hovered == Some(UiAction::TodoToggleItem(idx));
                let (bg_col, border_col) = if item.done {
                    if is_hov {
                        (rgb(20, 48, 28), rgb(34, 82, 48))
                    } else {
                        (rgb(15, 38, 22), rgb(26, 66, 38))
                    }
                } else if is_hov {
                    (rgb(32, 35, 42), rgb(52, 56, 68))
                } else {
                    (rgb(22, 24, 29), rgb(38, 41, 50))
                };
                if let (Ok(bg_b), Ok(border_b)) = (self.brush(bg_col), self.brush(border_col)) {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: row_rect.to_d2d(),
                        radiusX: 9.0,
                        radiusY: 9.0,
                    };
                    self.target.FillRoundedRectangle(&rr, &bg_b);
                    self.target.DrawRoundedRectangle(&rr, &border_b, 1.0, None);
                }

                let cb_x = row_rect.left + 15.0;
                if item.done {
                    self.target.FillEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cb_x, cy),
                            radiusX: 7.5,
                            radiusY: 7.5,
                        },
                        &green,
                    );
                    self.target.DrawLine(
                        pt(cb_x - 3.2, cy + 0.2),
                        pt(cb_x - 0.8, cy + 2.6),
                        &white,
                        1.7,
                        &self.round_stroke,
                    );
                    self.target.DrawLine(
                        pt(cb_x - 0.8, cy + 2.6),
                        pt(cb_x + 3.4, cy - 2.4),
                        &white,
                        1.7,
                        &self.round_stroke,
                    );
                } else {
                    self.target.DrawEllipse(
                        &D2D1_ELLIPSE {
                            point: pt(cb_x, cy),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &muted,
                        1.5,
                        None,
                    );
                }

                let text_left = row_rect.left + 30.0;
                let text_right = row_rect.right - 8.0;
                let text_b = if item.done { &muted } else { &white };
                self.draw_text(
                    &item.title,
                    &self.formats.btn_label,
                    RectF::new(text_left, row_rect.top, text_right, row_rect.bottom),
                    text_b,
                );
                if item.done {
                    let est_w = ((item.title.chars().count() as f32) * 5.25)
                        .min((text_right - text_left).max(10.0));
                    self.target.DrawLine(
                        pt(text_left, cy + 0.5),
                        pt(text_left + est_w, cy + 0.5),
                        &muted,
                        1.1,
                        None,
                    );
                }

                if let Some(del_rect) = region_for(regions, UiAction::TodoDeleteItem(idx)) {
                    let (dx, dy) = del_rect.center();
                    let col = if hovered == Some(UiAction::TodoDeleteItem(idx)) {
                        rgb(248, 113, 113)
                    } else {
                        rgb(185, 72, 72)
                    };
                    if let Ok(red) = self.brush(col) {
                        self.target.DrawLine(
                            pt(dx - 3.5, dy - 3.5),
                            pt(dx + 3.5, dy + 3.5),
                            &red,
                            1.5,
                            &self.round_stroke,
                        );
                        self.target.DrawLine(
                            pt(dx + 3.5, dy - 3.5),
                            pt(dx - 3.5, dy + 3.5),
                            &red,
                            1.5,
                            &self.round_stroke,
                        );
                    }
                }
            }

            if todo.items.len() > max_rows {
                if let Ok(bar_b) = self.brush(rgba(200, 206, 218, 0.48)) {
                    self.target.DrawLine(
                        pt(445.0, 56.0),
                        pt(445.0, 108.0),
                        &bar_b,
                        2.0,
                        &self.round_stroke,
                    );
                }
            }
        }
    }

    unsafe fn draw_charging_ring(
        &self,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_w: f32,
        percent: u8,
        connected: bool,
        show_track: bool,
    ) {
        let ring_color = if connected {
            rgb(30, 215, 96)
        } else {
            rgb(52, 211, 153)
        };
        if show_track {
            if let Ok(track) = self.brush(rgb(20, 52, 34)) {
                self.target.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: radius,
                        radiusY: radius,
                    },
                    &track,
                    stroke_w,
                    None,
                );
            }
            let ratio = (percent as f32 / 100.0).clamp(0.05, 0.995);
            if let Ok(green) = self.brush(ring_color) {
                self.draw_arc(cx, cy, radius, -90.0, 360.0 * ratio, stroke_w, &green);
            }
        } else if let Ok(green) = self.brush(ring_color) {
            self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: radius,
                    radiusY: radius,
                },
                &green,
                stroke_w,
                None,
            );
        }

        if let Ok(white) = self.brush(rgb(255, 255, 255)) {
            let s = radius * 0.45;
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(cx + s * 0.18, cy - s * 1.15), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(cx - s * 0.72, cy + s * 0.12));
                    sink.AddLine(pt(cx - s * 0.04, cy + s * 0.12));
                    sink.AddLine(pt(cx - s * 0.22, cy + s * 1.15));
                    sink.AddLine(pt(cx + s * 0.72, cy - s * 0.14));
                    sink.AddLine(pt(cx + s * 0.04, cy - s * 0.14));
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.FillGeometry(&geom, &white, None);
                }
            }
        }
    }

    unsafe fn draw_music_note_icon(&self, cx: f32, cy: f32) {
        let Ok(gray) = self.brush(rgb(122, 125, 134)) else {
            return;
        };
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx - 7.5, cy + 9.5),
                radiusX: 5.0,
                radiusY: 3.8,
            },
            &gray,
        );
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx + 8.5, cy + 6.5),
                radiusX: 5.0,
                radiusY: 3.8,
            },
            &gray,
        );
        self.target.DrawLine(
            pt(cx - 3.6, cy + 8.5),
            pt(cx - 3.6, cy - 10.5),
            &gray,
            2.6,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx + 12.4, cy + 5.5),
            pt(cx + 12.4, cy - 13.5),
            &gray,
            2.6,
            &self.round_stroke,
        );
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 4.8, cy - 11.2), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx + 13.6, cy - 14.8));
                sink.AddLine(pt(cx + 13.6, cy - 9.8));
                sink.AddLine(pt(cx - 4.8, cy - 6.2));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &gray, None);
            }
        }
    }

    unsafe fn draw_lyrics_icon(&self, cx: f32, cy: f32, active: bool) {
        let color = if active {
            rgb(255, 255, 255)
        } else {
            rgb(112, 116, 126)
        };
        let Ok(brush) = self.brush(color) else {
            return;
        };
        self.target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: RectF::new(cx - 8.5, cy - 6.5, cx + 8.5, cy + 5.5).to_d2d(),
                radiusX: 3.5,
                radiusY: 3.5,
            },
            &brush,
            1.6,
            None,
        );
        self.target.DrawLine(
            pt(cx - 4.0, cy + 5.5),
            pt(cx - 6.0, cy + 9.0),
            &brush,
            1.6,
            &self.round_stroke,
        );
        self.target.DrawLine(
            pt(cx - 6.0, cy + 9.0),
            pt(cx - 0.5, cy + 5.5),
            &brush,
            1.6,
            &self.round_stroke,
        );
        for dx in [-2.5f32, 2.5f32] {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx + dx, cy - 1.2),
                    radiusX: 1.3,
                    radiusY: 1.3,
                },
                &brush,
            );
            self.target.DrawLine(
                pt(cx + dx + 0.6, cy - 0.6),
                pt(cx + dx - 0.6, cy + 1.8),
                &brush,
                1.2,
                &self.round_stroke,
            );
        }
    }

    unsafe fn draw_skip_icon(&self, cx: f32, cy: f32, forward: bool, hovered: bool) {
        let color = if hovered {
            rgb(255, 255, 255)
        } else {
            rgb(112, 116, 126)
        };
        let Ok(brush) = self.brush(color) else {
            return;
        };
        let offsets = if forward { [-4.5f32, 4.5f32] } else { [4.5f32, -4.5f32] };
        let dir = if forward { 1.0 } else { -1.0 };
        for ox in offsets {
            if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(pt(cx + ox - 4.5 * dir, cy - 6.2), D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(pt(cx + ox + 4.5 * dir, cy));
                    sink.AddLine(pt(cx + ox - 4.5 * dir, cy + 6.2));
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    self.target.FillGeometry(&geom, &brush, None);
                }
            }
        }
    }

    unsafe fn draw_play_pause_icon(&self, cx: f32, cy: f32, playing: bool, hovered: bool) {
        let color = if hovered || playing {
            rgb(255, 255, 255)
        } else {
            rgb(138, 142, 152)
        };
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if playing {
            for ox in [-4.5f32, 4.5f32] {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(cx + ox - 2.2, cy - 7.5, cx + ox + 2.2, cy + 7.5).to_d2d(),
                        radiusX: 1.6,
                        radiusY: 1.6,
                    },
                    &brush,
                );
            }
        } else if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 5.2, cy - 8.2), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx + 7.8, cy));
                sink.AddLine(pt(cx - 5.2, cy + 8.2));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &brush, None);
            }
        }
    }

    unsafe fn draw_speaker_icon(&self, cx: f32, cy: f32, muted: bool, hovered: bool) {
        let color = if hovered {
            rgb(255, 255, 255)
        } else if muted {
            rgb(122, 126, 136)
        } else {
            rgb(240, 242, 246)
        };
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 8.5, cy - 3.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx - 4.5, cy - 3.0));
                sink.AddLine(pt(cx + 0.5, cy - 7.0));
                sink.AddLine(pt(cx + 0.5, cy + 7.0));
                sink.AddLine(pt(cx - 4.5, cy + 3.0));
                sink.AddLine(pt(cx - 8.5, cy + 3.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &brush, None);
            }
        }
        if muted {
            self.target.DrawLine(
                pt(cx + 3.5, cy - 3.5),
                pt(cx + 9.0, cy + 3.5),
                &brush,
                1.6,
                &self.round_stroke,
            );
            self.target.DrawLine(
                pt(cx + 9.0, cy - 3.5),
                pt(cx + 3.5, cy + 3.5),
                &brush,
                1.6,
                &self.round_stroke,
            );
        } else {
            self.draw_arc(cx + 1.0, cy, 4.5, -48.0, 96.0, 1.5, &brush);
            self.draw_arc(cx + 1.0, cy, 7.8, -50.0, 100.0, 1.5, &brush);
        }
    }

    unsafe fn draw_reset_icon(&self, cx: f32, cy: f32) {
        let Ok(white) = self.brush(rgb(232, 235, 242)) else {
            return;
        };
        self.draw_arc(cx, cy, 5.6, -120.0, 260.0, 1.8, &white);
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 5.6, cy - 2.6), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx - 1.2, cy - 6.6));
                sink.AddLine(pt(cx - 0.8, cy - 2.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &white, None);
            }
        }
    }

    unsafe fn draw_water_toggle(&self, rect: RectF, enabled: bool, hovered: bool) {
        let track_col = if enabled {
            if hovered {
                rgb(46, 174, 252)
            } else {
                rgb(29, 155, 240)
            }
        } else if hovered {
            rgb(62, 66, 78)
        } else {
            rgb(44, 46, 54)
        };
        if let (Ok(track_b), Ok(white), Ok(icon_b)) = (
            self.brush(track_col),
            self.brush(rgb(255, 255, 255)),
            self.brush(if enabled {
                rgb(29, 155, 240)
            } else {
                rgb(64, 68, 78)
            }),
        ) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect.to_d2d(),
                    radiusX: 12.0,
                    radiusY: 12.0,
                },
                &track_b,
            );
            let cy = rect.center().1;
            let knob_x = if enabled {
                rect.right - 12.0
            } else {
                rect.left + 12.0
            };
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(knob_x, cy),
                    radiusX: 9.5,
                    radiusY: 9.5,
                },
                &white,
            );
            self.draw_mini_bell(knob_x, cy, 4.4, &icon_b);
        }
    }

    unsafe fn draw_droplet_icon(&self, cx: f32, cy: f32, size: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                let r = size * 0.72;
                let top = pt(cx, cy - size * 1.1);
                let left = pt(cx - r, cy + size * 0.25);
                let right = pt(cx + r, cy + size * 0.25);
                sink.BeginFigure(top, D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(right);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: left,
                    size: D2D_SIZE_F {
                        width: r,
                        height: r,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &brush, None);
            }
        }
    }

    unsafe fn draw_sliders_icon(&self, cx: f32, cy: f32) {
        let Ok(white) = self.brush(rgb(236, 238, 244)) else {
            return;
        };
        self.target
            .DrawLine(pt(cx - 6.5, cy - 3.0), pt(cx + 6.5, cy - 3.0), &white, 1.4, &self.round_stroke);
        self.target
            .DrawLine(pt(cx - 6.5, cy + 3.0), pt(cx + 6.5, cy + 3.0), &white, 1.4, &self.round_stroke);
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx - 2.0, cy - 3.0),
                radiusX: 2.2,
                radiusY: 2.2,
            },
            &white,
        );
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx + 2.5, cy + 3.0),
                radiusX: 2.2,
                radiusY: 2.2,
            },
            &white,
        );
    }

    unsafe fn draw_water_gauge(&self, cx: f32, cy: f32, radius: f32, ratio: f32, pct: u32) {
        if let Ok(track) = self.brush(rgb(21, 44, 68)) {
            self.draw_arc(cx, cy, radius, 135.0, 270.0, 6.8, &track);
        }
        if let Ok(cyan) = self.brush(rgb(56, 189, 248)) {
            if ratio > 0.0 {
                let sweep = (270.0 * ratio).clamp(4.0, 270.0);
                self.draw_arc(cx, cy, radius, 135.0, sweep, 6.8, &cyan);
                let end_rad = (135.0 + sweep) * PI / 180.0;
                let ex = cx + radius * end_rad.cos();
                let ey = cy + radius * end_rad.sin();
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(ex, ey),
                        radiusX: 4.0,
                        radiusY: 4.0,
                    },
                    &cyan,
                );
            }
        }
        if let (Ok(white), Ok(muted)) = (
            self.brush(rgb(255, 255, 255)),
            self.brush(rgb(200, 206, 214)),
        ) {
            self.draw_text(
                &pct.to_string(),
                &self.formats.gauge_num,
                RectF::new(cx - 32.0, cy - 22.0, cx + 32.0, cy + 12.0),
                &white,
            );
            self.draw_droplet_icon(cx - 6.0, cy + 17.5, 4.5, rgb(86, 204, 242));
            self.draw_text(
                "%",
                &self.formats.small_muted,
                RectF::new(cx + 1.0, cy + 9.0, cx + 22.0, cy + 26.0),
                &muted,
            );
        }
    }

    unsafe fn draw_shelf_tray_icon(&self, cx: f32, cy: f32) {
        let Ok(arrow_b) = self.brush(rgb(122, 126, 136)) else {
            return;
        };
        let Ok(lid_b) = self.brush(rgb(82, 85, 94)) else {
            return;
        };
        let Ok(base_b) = self.brush(rgb(220, 223, 230)) else {
            return;
        };

        self.target
            .DrawLine(pt(cx, cy - 20.0), pt(cx, cy - 8.5), &arrow_b, 2.4, &self.round_stroke);
        self.target
            .DrawLine(pt(cx - 4.5, cy - 13.0), pt(cx, cy - 8.0), &arrow_b, 2.2, &self.round_stroke);
        self.target
            .DrawLine(pt(cx + 4.5, cy - 13.0), pt(cx, cy - 8.0), &arrow_b, 2.2, &self.round_stroke);

        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 13.0, cy - 5.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx + 13.0, cy - 5.0));
                sink.AddLine(pt(cx + 17.0, cy + 4.0));
                sink.AddLine(pt(cx - 17.0, cy + 4.0));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &lid_b, None);
            }
        }

        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 17.0, cy + 4.0), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx - 7.5, cy + 4.0));
                sink.AddLine(pt(cx - 4.5, cy + 8.5));
                sink.AddLine(pt(cx + 4.5, cy + 8.5));
                sink.AddLine(pt(cx + 7.5, cy + 4.0));
                sink.AddLine(pt(cx + 17.0, cy + 4.0));
                sink.AddLine(pt(cx + 17.0, cy + 14.5));
                sink.AddLine(pt(cx - 17.0, cy + 14.5));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, &base_b, None);
            }
        }
    }

    unsafe fn draw_bell_badge(&self, cx: f32, cy: f32) {
        if let (Ok(white), Ok(red)) = (self.brush(rgb(245, 247, 250)), self.brush(rgb(239, 68, 68))) {
            self.draw_mini_bell(cx, cy, 7.0, &white);
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx + 5.8, cy - 5.5),
                    radiusX: 2.3,
                    radiusY: 2.3,
                },
                &red,
            );
        }
    }

    unsafe fn draw_mini_bell(&self, cx: f32, cy: f32, s: f32, brush: &ID2D1SolidColorBrush) {
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - s * 0.85, cy + s * 0.55), D2D1_FIGURE_BEGIN_FILLED);
                sink.AddLine(pt(cx - s * 0.62, cy - s * 0.15));
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: pt(cx + s * 0.62, cy - s * 0.15),
                    size: D2D_SIZE_F {
                        width: s * 0.62,
                        height: s * 0.72,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: D2D1_ARC_SIZE_SMALL,
                });
                sink.AddLine(pt(cx + s * 0.85, cy + s * 0.55));
                sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                let _ = sink.Close();
                self.target.FillGeometry(&geom, brush, None);
            }
        }
        self.target.FillEllipse(
            &D2D1_ELLIPSE {
                point: pt(cx, cy + s * 0.82),
                radiusX: s * 0.24,
                radiusY: s * 0.24,
            },
            brush,
        );
    }

    unsafe fn draw_calendar_badge(&self, cx: f32, cy: f32) {
        if let (Ok(bg), Ok(fg), Ok(blue)) = (
            self.brush(rgb(30, 32, 38)),
            self.brush(rgb(148, 152, 162)),
            self.brush(rgb(59, 130, 246)),
        ) {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 15.5,
                    radiusY: 15.5,
                },
                &bg,
            );
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(cx - 6.5, cy - 5.0, cx + 6.5, cy + 6.5).to_d2d(),
                    radiusX: 2.0,
                    radiusY: 2.0,
                },
                &fg,
                1.4,
                None,
            );
            self.target
                .DrawLine(pt(cx - 6.5, cy - 1.0), pt(cx + 6.5, cy - 1.0), &fg, 1.3, None);
            self.target
                .DrawLine(pt(cx - 3.0, cy - 7.0), pt(cx - 3.0, cy - 4.0), &fg, 1.4, &self.round_stroke);
            self.target
                .DrawLine(pt(cx + 3.0, cy - 7.0), pt(cx + 3.0, cy - 4.0), &fg, 1.4, &self.round_stroke);
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx + 11.0, cy - 10.5),
                    radiusX: 4.0,
                    radiusY: 4.0,
                },
                &blue,
            );
        }
    }

    unsafe fn draw_plus_circle(&self, cx: f32, cy: f32) {
        if let (Ok(white), Ok(dark)) = (self.brush(rgb(255, 255, 255)), self.brush(rgb(20, 22, 26))) {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 6.5,
                    radiusY: 6.5,
                },
                &white,
            );
            self.target
                .DrawLine(pt(cx - 3.2, cy), pt(cx + 3.2, cy), &dark, 1.6, &self.round_stroke);
            self.target
                .DrawLine(pt(cx, cy - 3.2), pt(cx, cy + 3.2), &dark, 1.6, &self.round_stroke);
        }
    }

    unsafe fn draw_pencil_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        let Ok(brush) = self.brush(color) else {
            return;
        };
        self.target
            .DrawLine(pt(cx - 4.0, cy + 3.5), pt(cx + 3.5, cy - 4.0), &brush, 1.8, &self.round_stroke);
        self.target
            .DrawLine(pt(cx - 5.5, cy + 5.8), pt(cx + 4.5, cy + 5.8), &brush, 1.3, &self.round_stroke);
    }

    unsafe fn draw_checklist_badge(&self, cx: f32, cy: f32) {
        if let (Ok(bg), Ok(fg)) = (self.brush(rgb(48, 50, 56)), self.brush(rgb(18, 19, 22))) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: RectF::new(cx - 19.0, cy - 19.0, cx + 19.0, cy + 19.0).to_d2d(),
                    radiusX: 10.0,
                    radiusY: 10.0,
                },
                &bg,
            );
            for dy in [-5.5f32, 5.5f32] {
                self.target.DrawLine(
                    pt(cx - 10.0, cy + dy),
                    pt(cx - 7.5, cy + dy + 2.5),
                    &fg,
                    2.0,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx - 7.5, cy + dy + 2.5),
                    pt(cx - 3.5, cy + dy - 2.5),
                    &fg,
                    2.0,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx + 1.0, cy + dy),
                    pt(cx + 10.5, cy + dy),
                    &fg,
                    2.2,
                    &self.round_stroke,
                );
            }
        }
    }

    unsafe fn draw_bluetooth_rune(&self, cx: f32, cy: f32) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(pt(cx - 2.6, cy - 2.6), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(pt(cx + 2.8, cy + 2.4));
                sink.AddLine(pt(cx, cy + 5.2));
                sink.AddLine(pt(cx, cy - 5.2));
                sink.AddLine(pt(cx + 2.8, cy - 2.4));
                sink.AddLine(pt(cx - 2.6, cy + 2.6));
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                self.target
                    .DrawGeometry(&geom, &white, 1.45, &self.round_stroke);
            }
        }
    }

    unsafe fn draw_headphones_icon(&self, cx: f32, cy: f32) {
        let Ok(white) = self.brush(rgb(242, 245, 250)) else {
            return;
        };
        self.draw_arc(cx, cy + 0.5, 6.2, 180.0, 180.0, 1.7, &white);
        self.target.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: RectF::new(cx - 7.6, cy + 0.2, cx - 4.4, cy + 6.4).to_d2d(),
                radiusX: 1.5,
                radiusY: 1.5,
            },
            &white,
        );
        self.target.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: RectF::new(cx + 4.4, cy + 0.2, cx + 7.6, cy + 6.4).to_d2d(),
                radiusX: 1.5,
                radiusY: 1.5,
            },
            &white,
        );
    }

    unsafe fn draw_arc(
        &self,
        cx: f32,
        cy: f32,
        radius: f32,
        start_deg: f32,
        sweep_deg: f32,
        stroke_w: f32,
        brush: &ID2D1SolidColorBrush,
    ) {
        let start_rad = start_deg * PI / 180.0;
        let end_rad = (start_deg + sweep_deg) * PI / 180.0;
        let p0 = pt(cx + radius * start_rad.cos(), cy + radius * start_rad.sin());
        let p1 = pt(cx + radius * end_rad.cos(), cy + radius * end_rad.sin());

        if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
            if let Ok(sink) = geom.Open() {
                sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: p1,
                    size: D2D_SIZE_F {
                        width: radius,
                        height: radius,
                    },
                    rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: if sweep_deg.abs() > 180.0 {
                        D2D1_ARC_SIZE_LARGE
                    } else {
                        D2D1_ARC_SIZE_SMALL
                    },
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                self.target
                    .DrawGeometry(&geom, brush, stroke_w, &self.round_stroke);
            }
        }
    }

    unsafe fn draw_text(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        rect: RectF,
        brush: &ID2D1SolidColorBrush,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let d2d_rect = rect.to_d2d();
        self.target.DrawText(
            &wide,
            format,
            &d2d_rect,
            brush,
            D2D1_DRAW_TEXT_OPTIONS_CLIP,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }

    unsafe fn brush(&self, color: D2D1_COLOR_F) -> windows::core::Result<ID2D1SolidColorBrush> {
        self.target.CreateSolidColorBrush(&color, None)
    }
}

pub(crate) struct DibSurface {
    pub(crate) hdc: HDC,
    bitmap: HBITMAP,
    old_obj: HGDIOBJ,
    pub(crate) bits: *mut core::ffi::c_void,
}

impl DibSurface {
    pub(crate) fn create(width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        unsafe {
            let hdc = CreateCompatibleDC(HDC::default());
            if hdc.is_invalid() {
                return None;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width as i32,
                    // Negative height produces a top-down BGRA buffer matching Direct2D.
                    biHeight: -(height as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut bits = null_mut();
            let Ok(bitmap) = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
                let _ = DeleteDC(hdc);
                return None;
            };
            if bits.is_null() {
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                let _ = DeleteDC(hdc);
                return None;
            }
            let old_obj = SelectObject(hdc, HGDIOBJ(bitmap.0));
            Some(Self {
                hdc,
                bitmap,
                old_obj,
                bits,
            })
        }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        unsafe {
            let _ = SelectObject(self.hdc, self.old_obj);
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            let _ = DeleteDC(self.hdc);
        }
    }
}

fn build_floating_geometry(
    factory: &ID2D1Factory,
    w: f32,
    h: f32,
    radius: f32,
) -> windows::core::Result<ID2D1PathGeometry> {
    let inset = 1.0;
    let r = radius
        .min((w - inset * 2.0) * 0.48)
        .min((h - inset * 2.0) * 0.48)
        .max(2.0);
    let l = inset;
    let t = inset;
    let ri = w - inset;
    let b = h - inset;
    unsafe {
        let geom = factory.CreatePathGeometry()?;
        let sink = geom.Open()?;
        sink.BeginFigure(pt(l + r, t), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(pt(ri - r, t));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(ri, t + r),
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(ri, b - r));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(ri - r, b),
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(l + r, b));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(l, b - r),
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(l, t + r));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(l + r, t),
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        Ok(geom)
    }
}

fn build_notch_geometry(
    factory: &ID2D1Factory,
    w: f32,
    h: f32,
    ear_r: f32,
    bottom_r: f32,
) -> windows::core::Result<ID2D1PathGeometry> {
    let ear = ear_r.min(w * 0.25).min(h * 0.45);
    let br = bottom_r.min((w - 2.0 * ear) * 0.45).min((h - ear).max(1.0));
    unsafe {
        let geom = factory.CreatePathGeometry()?;
        let sink = geom.Open()?;
        sink.BeginFigure(pt(0.0, 0.0), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(pt(w, 0.0));
        // Concave top-right ear curving smoothly inward from the top edge.
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(w - ear, ear),
            size: D2D_SIZE_F {
                width: ear,
                height: ear,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(w - ear, h - br));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(w - ear - br, h),
            size: D2D_SIZE_F {
                width: br,
                height: br,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(ear + br, h));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(ear, h - br),
            size: D2D_SIZE_F {
                width: br,
                height: br,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(ear, ear));
        // Concave top-left ear merging flush back to (0, 0).
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(0.0, 0.0),
            size: D2D_SIZE_F {
                width: ear,
                height: ear,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        sink.Close()?;
        Ok(geom)
    }
}

fn create_formats(factory: &IDWriteFactory) -> windows::core::Result<TextFormats> {
    let make = |size: f32,
                weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
                h_align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
                v_center: bool|
     -> windows::core::Result<IDWriteTextFormat> {
        unsafe {
            let fmt = factory.CreateTextFormat(
                w!("Segoe UI"),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!("en-US"),
            )?;
            fmt.SetTextAlignment(h_align)?;
            fmt.SetParagraphAlignment(if v_center {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            })?;
            fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            Ok(fmt)
        }
    };

    Ok(TextFormats {
        page_title: make(17.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        header_date: make(13.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        header_time: make(13.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        collapsed_time: make(18.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        popup_title: make(14.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        popup_sub: make(11.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        popup_meta: make(10.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, true)?,
        popup_pct: make(21.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING, true)?,
        music_title: make(17.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        music_time_left: make(13.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        music_time_right: make(13.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING, true)?,
        lyric_active: make(16.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        lyric_dim: make(14.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        big_num: make(34.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        battery_big: make(24.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        gauge_num: make(26.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        medium_bold: make(14.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        medium_muted: make(13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        small_muted: make(11.8, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        small_center: make(11.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        micro_muted: make(9.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        micro_center: make(9.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        micro_center_bold: make(9.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        widget_header: make(10.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        btn_label: make(12.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING, true)?,
        btn_center: make(13.5, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        card_empty: make(13.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER, true)?,
        ask_body: {
            let fmt = make(12.2, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING, false)?;
            unsafe {
                fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            }
            fmt
        },
    })
}

const fn page_accent_color(page: NotchPage) -> D2D1_COLOR_F {
    match page {
        NotchPage::Music => rgb(255, 255, 255),
        NotchPage::Pomodoro => rgb(139, 92, 246),
        NotchPage::Water => rgb(56, 189, 248),
        NotchPage::Shelf => rgb(245, 158, 11),
        NotchPage::TodoList => rgb(34, 197, 94),
        NotchPage::Widgets => rgb(59, 130, 246),
    }
}

const fn scale_translate(scale: f32, dx: f32, dy: f32) -> Matrix3x2 {
    Matrix3x2 {
        M11: scale,
        M12: 0.0,
        M21: 0.0,
        M22: scale,
        M31: dx * scale,
        M32: dy * scale,
    }
}

const fn pt(x: f32, y: f32) -> D2D_POINT_2F {
    D2D_POINT_2F { x, y }
}

const fn rgb(r: u8, g: u8, b: u8) -> D2D1_COLOR_F {
    rgba(r, g, b, 1.0)
}

const fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (r as f32) / 255.0,
        g: (g as f32) / 255.0,
        b: (b as f32) / 255.0,
        a,
    }
}
