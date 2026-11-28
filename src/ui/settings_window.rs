use crate::config::{AppLang, Settings};
use crate::modules::{ServiceRegistry, WaterTracker};
use crate::platform::clipboard::read_clipboard_text;
use crate::platform::{
    clear_gemini_api_key, create_app_hicon, enumerate_monitors, icon_bitmap_128,
    resolve_target_monitor, save_gemini_api_key, MonitorInfo,
};
use crate::ui::layout::RectF;
use crate::ui::renderer::DibSurface;
use crate::ui::settings_state::{
    apply_settings_action, compute_settings_layout, hit_test_settings, BadgeTone, ControlVisual,
    MonitorCard, SettingsAction, SettingsLayout, SettingsSection, SettingsWindowState,
    SETTINGS_HEIGHT, SETTINGS_WIDTH, SIDEBAR_WIDTH,
};

use std::f32::consts::PI;
use std::ffi::c_void;
use std::mem::{size_of, ManuallyDrop};
use std::path::PathBuf;
use std::ptr::copy_nonoverlapping;

use windows::core::w;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_END_CLOSED, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Geometry, ID2D1PathGeometry,
    ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES,
    D2D1_CAP_STYLE_ROUND, D2D1_DASH_STYLE_SOLID, D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT, D2D1_LAYER_OPTIONS_NONE,
    D2D1_LAYER_PARAMETERS, D2D1_LINE_JOIN_ROUND, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, DWRITE_FACTORY_TYPE_SHARED,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL,
    DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_WORD_WRAPPING_NO_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow, GetWindowLongPtrW, IsWindow,
    LoadCursorW, PostMessageW, RegisterClassExW, SendMessageW, SetForegroundWindow,
    SetWindowLongPtrW, ShowWindow, UpdateLayeredWindow, CREATESTRUCTW, GWLP_USERDATA, HICON,
    HTCAPTION, ICON_BIG, ICON_SMALL, IDC_ARROW, SW_SHOWNORMAL, ULW_ALPHA, WM_APP, WM_DESTROY,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_NCCREATE, WM_NCLBUTTONDOWN, WM_SETICON,
    WNDCLASSEXW, WS_EX_LAYERED, WS_POPUP,
};

pub const WM_APP_SETTINGS_CHANGED: u32 = WM_APP + 1;
pub const WM_APP_SETTINGS_CLOSED: u32 = WM_APP + 2;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WINDOW_CORNER_R: f32 = 12.0;

struct SettingsTextFormats {
    heading: IDWriteTextFormat,
    hero_title: IDWriteTextFormat,
    hero_sub: IDWriteTextFormat,
    sidebar: IDWriteTextFormat,
    group_header: IDWriteTextFormat,
    row_title: IDWriteTextFormat,
    row_sub: IDWriteTextFormat,
    segment: IDWriteTextFormat,
    value_right: IDWriteTextFormat,
    badge: IDWriteTextFormat,
    micro: IDWriteTextFormat,
    micro_center: IDWriteTextFormat,
    micro_center_bold: IDWriteTextFormat,
}

pub struct SettingsRenderer {
    d2d_factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    formats: SettingsTextFormats,
    round_stroke: ID2D1StrokeStyle,
}

impl SettingsRenderer {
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
        let formats = create_settings_formats(&dwrite_factory)?;

        Ok(Self {
            d2d_factory,
            target,
            formats,
            round_stroke,
        })
    }

    pub fn render_to_bgra(
        &mut self,
        section: SettingsSection,
        hovered: Option<SettingsAction>,
        settings: &Settings,
        water: &WaterTracker,
        services: &ServiceRegistry,
        monitors: &[MonitorInfo],
    ) -> Option<(u32, u32, Vec<u8>)> {
        let surface = DibSurface::create(SETTINGS_WIDTH, SETTINGS_HEIGHT)?;
        let ui = SettingsWindowState {
            section,
            hovered,
            ..Default::default()
        };
        let layout = compute_settings_layout(&ui, settings, water, services, monitors);
        self.render_into_hdc(surface.hdc, section, hovered, &layout)?;

        let len = (SETTINGS_WIDTH as usize) * (SETTINGS_HEIGHT as usize) * 4;
        let mut pixels = vec![0u8; len];
        unsafe {
            copy_nonoverlapping(surface.bits as *const u8, pixels.as_mut_ptr(), len);
        }
        Some((SETTINGS_WIDTH, SETTINGS_HEIGHT, pixels))
    }

    pub fn present_layered(
        &mut self,
        hwnd: HWND,
        section: SettingsSection,
        hovered: Option<SettingsAction>,
        layout: &SettingsLayout,
    ) {
        let Some(surface) = DibSurface::create(SETTINGS_WIDTH, SETTINGS_HEIGHT) else {
            return;
        };
        if self
            .render_into_hdc(surface.hdc, section, hovered, layout)
            .is_none()
        {
            return;
        }

        let size = SIZE {
            cx: SETTINGS_WIDTH as i32,
            cy: SETTINGS_HEIGHT as i32,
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
                None,
                Some(&size),
                surface.hdc,
                Some(&src_pos),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
    }

    fn render_into_hdc(
        &mut self,
        hdc: HDC,
        section: SettingsSection,
        hovered: Option<SettingsAction>,
        layout: &SettingsLayout,
    ) -> Option<()> {
        let rect = RECT {
            left: 0,
            top: 0,
            right: SETTINGS_WIDTH as i32,
            bottom: SETTINGS_HEIGHT as i32,
        };
        let w = SETTINGS_WIDTH as f32;
        let h = SETTINGS_HEIGHT as f32;

        unsafe {
            self.target.BindDC(hdc, &rect).ok()?;
            self.target.BeginDraw();
            self.target.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&rgba(0, 0, 0, 0.0)));

            let window_rr = D2D1_ROUNDED_RECT {
                rect: RectF::new(0.5, 0.5, w - 0.5, h - 0.5).to_d2d(),
                radiusX: WINDOW_CORNER_R,
                radiusY: WINDOW_CORNER_R,
            };
            if let Ok(bg_b) = self.brush(rgb(30, 31, 35)) {
                self.target.FillRoundedRectangle(&window_rr, &bg_b);
            }

            if let Ok(sidebar_geom) =
                build_left_rounded_rect(&self.d2d_factory, SIDEBAR_WIDTH, h, WINDOW_CORNER_R)
            {
                if let Ok(sidebar_b) = self.brush(rgb(23, 24, 27)) {
                    self.target.FillGeometry(&sidebar_geom, &sidebar_b, None);
                }
            }

            if let Ok(sep_b) = self.brush(rgb(40, 42, 48)) {
                self.target.DrawLine(
                    pt(SIDEBAR_WIDTH, 1.0),
                    pt(SIDEBAR_WIDTH, h - 1.0),
                    &sep_b,
                    1.0,
                    None,
                );
            }

            self.draw_close_button(layout.close_rect, hovered == Some(SettingsAction::CloseWindow));
            self.draw_sidebar(section, hovered, layout);
            self.draw_content(hovered, layout);

            if let Ok(border_b) = self.brush(rgb(48, 51, 58)) {
                self.target
                    .DrawRoundedRectangle(&window_rr, &border_b, 1.0, None);
            }

            self.target.EndDraw(None, None).ok()?;
        }
        Some(())
    }

    unsafe fn draw_close_button(&self, rect: RectF, hovered: bool) {
        let (cx, cy) = rect.center();
        let fill = if hovered {
            rgb(248, 113, 113)
        } else {
            rgb(239, 68, 68)
        };
        if let Ok(red) = self.brush(fill) {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 6.0,
                    radiusY: 6.0,
                },
                &red,
            );
        }
        if hovered {
            if let Ok(dark) = self.brush(rgb(76, 16, 16)) {
                self.target.DrawLine(
                    pt(cx - 2.4, cy - 2.4),
                    pt(cx + 2.4, cy + 2.4),
                    &dark,
                    1.3,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx + 2.4, cy - 2.4),
                    pt(cx - 2.4, cy + 2.4),
                    &dark,
                    1.3,
                    &self.round_stroke,
                );
            }
        }
    }

    unsafe fn draw_sidebar(
        &self,
        active: SettingsSection,
        hovered: Option<SettingsAction>,
        layout: &SettingsLayout,
    ) {
        let Ok(active_text) = self.brush(rgb(245, 247, 250)) else {
            return;
        };
        let Ok(normal_text) = self.brush(rgb(212, 215, 222)) else {
            return;
        };

        for &(item, rect) in &layout.sidebar_items {
            let is_selected = item == active;
            let is_hovered = hovered == Some(SettingsAction::SelectSection(item));
            if is_selected || is_hovered {
                let bg = if is_selected {
                    rgb(42, 44, 50)
                } else {
                    rgb(32, 34, 40)
                };
                if let Ok(bg_b) = self.brush(bg) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect.to_d2d(),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &bg_b,
                    );
                }
            }

            let cy = rect.center().1;
            let badge = RectF::new(rect.left + 8.0, cy - 10.0, rect.left + 28.0, cy + 10.0);
            let (r, g, b) = item.badge_rgb();
            if let Ok(badge_b) = self.brush(rgb(r, g, b)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: badge.to_d2d(),
                        radiusX: 5.0,
                        radiusY: 5.0,
                    },
                    &badge_b,
                );
            }
            let (icx, icy) = badge.center();
            self.draw_sidebar_glyph(item, icx, icy);

            let label_rect = RectF::new(rect.left + 36.0, rect.top, rect.right - 8.0, rect.bottom);
            let txt_brush = if is_selected {
                &active_text
            } else {
                &normal_text
            };
            self.draw_text(item.label_for(layout.lang), &self.formats.sidebar, label_rect, txt_brush);
        }
    }

    unsafe fn draw_content(&self, hovered: Option<SettingsAction>, layout: &SettingsLayout) {
        let Ok(white) = self.brush(rgb(248, 250, 252)) else {
            return;
        };
        let Ok(muted) = self.brush(rgb(142, 146, 156)) else {
            return;
        };
        let Ok(card_bg) = self.brush(rgb(37, 39, 44)) else {
            return;
        };
        let Ok(card_border) = self.brush(rgb(48, 51, 58)) else {
            return;
        };
        let Ok(divider) = self.brush(rgb(50, 53, 61)) else {
            return;
        };

        if !layout.heading.is_empty() {
            self.draw_text(layout.heading, &self.formats.heading, layout.heading_rect, &white);
        }

        for group in &layout.groups {
            if !group.header.is_empty() {
                self.draw_text(
                    &group.header,
                    &self.formats.group_header,
                    group.header_rect,
                    &muted,
                );
            }

            if !group.borderless {
                let card_rr = D2D1_ROUNDED_RECT {
                    rect: group.card_rect.to_d2d(),
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                self.target.FillRoundedRectangle(&card_rr, &card_bg);
                self.target
                    .DrawRoundedRectangle(&card_rr, &card_border, 1.0, None);
            }

            for (idx, row) in group.rows.iter().enumerate() {
                if idx > 0 && !group.borderless {
                    self.target.DrawLine(
                        pt(row.rect.left + 14.0, row.rect.top),
                        pt(row.rect.right - 14.0, row.rect.top),
                        &divider,
                        1.0,
                        None,
                    );
                }

                let text_right = match &row.control {
                    ControlVisual::Segmented { .. } => row.rect.right - 14.0,
                    ControlVisual::InlineSegmented { container, .. } => container.left - 12.0,
                    ControlVisual::Toggle { rect, .. } => rect.left - 12.0,
                    ControlVisual::Stepper { dec_rect, .. } => dec_rect.left - 10.0,
                    ControlVisual::Badge { rect, .. } => rect.left - 10.0,
                    ControlVisual::InfoValue { rect, .. } => rect.left - 10.0,
                    ControlVisual::GeminiKeyActions { paste_rect, .. } => paste_rect.left - 12.0,
                    ControlVisual::RingGallery { .. }
                    | ControlVisual::MonitorCanvas { .. }
                    | ControlVisual::StyleGallery { .. }
                    | ControlVisual::TodayPreview { .. }
                    | ControlVisual::WidgetPicker { .. }
                    | ControlVisual::AboutHero { .. } => row.rect.right - 14.0,
                };

                let text_left = row.rect.left + 14.0;
                if !row.title.is_empty() {
                    match (&row.control, &row.subtitle) {
                        (ControlVisual::Segmented { .. }, Some(sub)) => {
                            self.draw_text(
                                &row.title,
                                &self.formats.row_title,
                                RectF::new(text_left, row.rect.top + 6.0, text_right, row.rect.top + 22.0),
                                &white,
                            );
                            self.draw_text(
                                sub,
                                &self.formats.row_sub,
                                RectF::new(text_left, row.rect.top + 22.0, text_right, row.rect.top + 36.0),
                                &muted,
                            );
                        }
                        (ControlVisual::GeminiKeyActions { status_text, status_is_error, configured, .. }, Some(sub)) => {
                            self.draw_text(
                                &row.title,
                                &self.formats.row_title,
                                RectF::new(text_left, row.rect.top + 6.0, text_right, row.rect.top + 22.0),
                                &white,
                            );
                            let status_col = if *status_is_error {
                                rgb(248, 113, 113)
                            } else if *configured {
                                rgb(74, 222, 128)
                            } else {
                                rgb(156, 160, 172)
                            };
                            if let Ok(sb) = self.brush(status_col) {
                                self.draw_text(
                                    status_text,
                                    &self.formats.row_sub,
                                    RectF::new(text_left, row.rect.top + 22.0, text_right, row.rect.top + 38.0),
                                    &sb,
                                );
                            }
                            self.draw_text(
                                sub,
                                &self.formats.micro,
                                RectF::new(text_left, row.rect.top + 39.0, row.rect.right - 14.0, row.rect.bottom - 4.0),
                                &muted,
                            );
                        }
                        (_, Some(sub)) => {
                            self.draw_text(
                                &row.title,
                                &self.formats.row_title,
                                RectF::new(text_left, row.rect.top + 5.0, text_right, row.rect.top + 22.0),
                                &white,
                            );
                            self.draw_text(
                                sub,
                                &self.formats.row_sub,
                                RectF::new(text_left, row.rect.top + 21.0, text_right, row.rect.bottom - 4.0),
                                &muted,
                            );
                        }
                        (_, None) => {
                            self.draw_text(
                                &row.title,
                                &self.formats.row_title,
                                RectF::new(text_left, row.rect.top, text_right, row.rect.bottom),
                                &white,
                            );
                        }
                    }
                }

                self.draw_control(&row.control, layout.lang, hovered, &white, &muted);
            }
        }
    }

    unsafe fn draw_control(
        &self,
        control: &ControlVisual,
        lang: AppLang,
        hovered: Option<SettingsAction>,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        match control {
            ControlVisual::Toggle {
                checked,
                rect,
                action,
            } => {
                let is_hov = hovered == Some(*action);
                let track_col = if *checked {
                    if is_hov {
                        rgb(46, 214, 108)
                    } else {
                        rgb(34, 197, 94)
                    }
                } else if is_hov {
                    rgb(84, 88, 98)
                } else {
                    rgb(69, 72, 82)
                };
                if let Ok(track_b) = self.brush(track_col) {
                    let r = rect.height() * 0.5;
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect.to_d2d(),
                            radiusX: r,
                            radiusY: r,
                        },
                        &track_b,
                    );
                }
                let cy = rect.center().1;
                let knob_x = if *checked {
                    rect.right - 10.5
                } else {
                    rect.left + 10.5
                };
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(knob_x, cy),
                        radiusX: 8.2,
                        radiusY: 8.2,
                    },
                    white,
                );
            }
            ControlVisual::Segmented {
                options,
                selected,
                container,
                segments,
            }
            | ControlVisual::InlineSegmented {
                options,
                selected,
                container,
                segments,
            } => {
                if let Ok(track_b) = self.brush(rgb(50, 53, 61)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: container.to_d2d(),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &track_b,
                    );
                }
                for (idx, (seg_rect, action)) in segments.iter().enumerate() {
                    let is_sel = idx == *selected;
                    let is_hov = hovered == Some(*action);
                    if is_sel || is_hov {
                        let col = if is_sel {
                            rgb(90, 93, 102)
                        } else {
                            rgb(64, 67, 76)
                        };
                        if let Ok(seg_b) = self.brush(col) {
                            self.target.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: seg_rect.to_d2d(),
                                    radiusX: 5.5,
                                    radiusY: 5.5,
                                },
                                &seg_b,
                            );
                        }
                    }
                    if let Some(label) = options.get(idx) {
                        let txt_b = if is_sel { white } else { muted };
                        self.draw_text(label, &self.formats.segment, *seg_rect, txt_b);
                    }
                }
            }
            ControlVisual::Stepper {
                value_label,
                dec_rect,
                dec_action,
                inc_rect,
                inc_action,
                value_rect,
            } => {
                for (rect, action, sym) in [
                    (*dec_rect, *dec_action, "-"),
                    (*inc_rect, *inc_action, "+"),
                ] {
                    let bg = if hovered == Some(action) {
                        rgb(72, 76, 86)
                    } else {
                        rgb(52, 55, 64)
                    };
                    if let Ok(b) = self.brush(bg) {
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: rect.to_d2d(),
                                radiusX: 6.0,
                                radiusY: 6.0,
                            },
                            &b,
                        );
                    }
                    self.draw_text(sym, &self.formats.segment, rect, white);
                }
                self.draw_text(value_label, &self.formats.segment, *value_rect, white);
            }
            ControlVisual::Badge { label, tone, rect } => {
                let (bg, fg) = match tone {
                    BadgeTone::Neutral => (rgb(48, 51, 59), rgb(186, 190, 200)),
                    BadgeTone::Info => (rgb(20, 62, 92), rgb(96, 200, 255)),
                    BadgeTone::Success => (rgb(20, 72, 44), rgb(74, 222, 128)),
                    BadgeTone::Error => (rgb(84, 28, 34), rgb(248, 113, 113)),
                };
                if let (Ok(bg_b), Ok(fg_b)) = (self.brush(bg), self.brush(fg)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect.to_d2d(),
                            radiusX: 9.5,
                            radiusY: 9.5,
                        },
                        &bg_b,
                    );
                    self.draw_text(label, &self.formats.badge, *rect, &fg_b);
                }
            }
            ControlVisual::InfoValue { text, rect } => {
                self.draw_text(text, &self.formats.value_right, *rect, muted);
            }
            ControlVisual::RingGallery { selected, cards } => {
                self.draw_ring_gallery(*selected, cards, hovered, white, muted);
            }
            ControlVisual::MonitorCanvas {
                canvas_rect,
                monitors,
                reset_pill,
                active_label,
            } => {
                self.draw_monitor_canvas(*canvas_rect, monitors, *reset_pill, active_label, lang, hovered, white, muted);
            }
            ControlVisual::StyleGallery { selected, cards } => {
                self.draw_style_gallery(*selected, cards, hovered, white, muted);
            }
            ControlVisual::TodayPreview { rect } => {
                self.draw_today_preview(*rect, white, muted);
            }
            ControlVisual::WidgetPicker {
                editing_right,
                left_tab,
                right_tab,
                left_widget,
                right_widget,
                tiles,
            } => {
                self.draw_widget_picker(
                    *editing_right,
                    *left_tab,
                    *right_tab,
                    *left_widget,
                    *right_widget,
                    tiles,
                    lang,
                    hovered,
                    white,
                    muted,
                );
            }
            ControlVisual::GeminiKeyActions {
                paste_rect,
                clear_rect,
                ..
            } => {
                let paste_bg = if hovered == Some(SettingsAction::PasteGeminiKey) {
                    rgb(118, 122, 248)
                } else {
                    rgb(99, 102, 241)
                };
                if let Ok(b) = self.brush(paste_bg) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: paste_rect.to_d2d(),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &b,
                    );
                }
                self.draw_text(
                    lang.tr("Paste key", "Pegar clave"),
                    &self.formats.segment,
                    *paste_rect,
                    white,
                );

                if let Some(cr) = clear_rect {
                    let clr_bg = if hovered == Some(SettingsAction::ClearGeminiKey) {
                        rgb(76, 42, 48)
                    } else {
                        rgb(56, 36, 42)
                    };
                    if let (Ok(b), Ok(fg)) = (self.brush(clr_bg), self.brush(rgb(248, 160, 160))) {
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: cr.to_d2d(),
                                radiusX: 7.0,
                                radiusY: 7.0,
                            },
                            &b,
                        );
                        self.draw_text(lang.tr("Clear", "Borrar"), &self.formats.segment, *cr, &fg);
                    }
                }
            }
            ControlVisual::AboutHero {
                version,
                subtitle,
                logo_rect,
                bounds,
            } => {
                if let Some(bgra) = icon_bitmap_128() {
                    let props = D2D1_BITMAP_PROPERTIES {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                    };
                    if let Ok(bitmap) = self.target.CreateBitmap(
                        D2D_SIZE_U {
                            width: 128,
                            height: 128,
                        },
                        Some(bgra.as_ptr() as *const c_void),
                        128 * 4,
                        &props,
                    ) {
                        let rr = D2D1_ROUNDED_RECT {
                            rect: logo_rect.to_d2d(),
                            radiusX: 16.0,
                            radiusY: 16.0,
                        };
                        if let (Ok(geom), Ok(layer)) = (
                            self.d2d_factory.CreateRoundedRectangleGeometry(&rr),
                            self.target.CreateLayer(None),
                        ) {
                            let mask: ID2D1Geometry = geom.into();
                            let mut params = D2D1_LAYER_PARAMETERS {
                                contentBounds: D2D_RECT_F {
                                    left: logo_rect.left,
                                    top: logo_rect.top,
                                    right: logo_rect.right,
                                    bottom: logo_rect.bottom,
                                },
                                geometricMask: ManuallyDrop::new(Some(mask)),
                                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                maskTransform: Matrix3x2::identity(),
                                opacity: 1.0,
                                opacityBrush: ManuallyDrop::new(None),
                                layerOptions: D2D1_LAYER_OPTIONS_NONE,
                            };
                            self.target.PushLayer(&params, &layer);
                            self.target.DrawBitmap(
                                &bitmap,
                                Some(&logo_rect.to_d2d()),
                                1.0,
                                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                                None,
                            );
                            self.target.PopLayer();
                            ManuallyDrop::drop(&mut params.geometricMask);
                            ManuallyDrop::drop(&mut params.opacityBrush);
                        } else {
                            self.target.DrawBitmap(
                                &bitmap,
                                Some(&logo_rect.to_d2d()),
                                1.0,
                                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                                None,
                            );
                        }
                    }
                }

                self.draw_text(
                    "Luixiang",
                    &self.formats.hero_title,
                    RectF::new(
                        bounds.left,
                        logo_rect.bottom + 10.0,
                        bounds.right,
                        logo_rect.bottom + 38.0,
                    ),
                    white,
                );
                self.draw_text(
                    version,
                    &self.formats.hero_sub,
                    RectF::new(
                        bounds.left,
                        logo_rect.bottom + 40.0,
                        bounds.right,
                        logo_rect.bottom + 58.0,
                    ),
                    muted,
                );
                self.draw_text(
                    subtitle,
                    &self.formats.hero_sub,
                    RectF::new(
                        bounds.left,
                        logo_rect.bottom + 58.0,
                        bounds.right,
                        logo_rect.bottom + 76.0,
                    ),
                    muted,
                );
            }
        }
    }

    unsafe fn draw_check_badge(&self, cx: f32, cy: f32) {
        if let (Ok(blue), Ok(white)) = (self.brush(rgb(59, 130, 246)), self.brush(rgb(255, 255, 255))) {
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(cx, cy),
                    radiusX: 6.5,
                    radiusY: 6.5,
                },
                &blue,
            );
            self.target.DrawLine(
                pt(cx - 2.6, cy + 0.2),
                pt(cx - 0.6, cy + 2.2),
                &white,
                1.4,
                &self.round_stroke,
            );
            self.target.DrawLine(
                pt(cx - 0.6, cy + 2.2),
                pt(cx + 2.8, cy - 2.0),
                &white,
                1.4,
                &self.round_stroke,
            );
        }
    }

    unsafe fn draw_ring_gallery(
        &self,
        selected: u32,
        cards: &[(u32, &'static str, RectF); 4],
        hovered: Option<SettingsAction>,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        for &(mode, label, rect) in cards {
            let is_sel = mode == selected;
            let is_hov = hovered == Some(SettingsAction::SetRingMode(mode));
            let bg = if is_sel {
                rgb(32, 38, 52)
            } else if is_hov {
                rgb(46, 49, 57)
            } else {
                rgb(31, 33, 38)
            };
            let border = if is_sel {
                rgb(59, 130, 246)
            } else {
                rgb(54, 57, 66)
            };
            if let (Ok(bg_b), Ok(border_b)) = (self.brush(bg), self.brush(border)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: rect.to_d2d(),
                    radiusX: 9.0,
                    radiusY: 9.0,
                };
                self.target.FillRoundedRectangle(&rr, &bg_b);
                self.target
                    .DrawRoundedRectangle(&rr, &border_b, if is_sel { 1.6 } else { 1.0 }, None);
            }

            let pill = RectF::new(
                rect.left + 12.0,
                rect.top + 16.0,
                rect.right - 12.0,
                rect.top + 38.0,
            );
            if let Ok(black) = self.brush(rgb(8, 9, 11)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: pill.to_d2d(),
                        radiusX: 11.0,
                        radiusY: 11.0,
                    },
                    &black,
                );
            }

            let pcy = pill.center().1;
            let ring_x = pill.left + 14.0;
            match mode {
                0 => {
                    if let Ok(green) = self.brush(rgb(34, 197, 94)) {
                        self.target.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(ring_x, pcy),
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &green,
                            1.8,
                            None,
                        );
                    }
                }
                1 => {
                    if let Ok(cyan) = self.brush(rgb(56, 189, 248)) {
                        self.target.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(ring_x, pcy),
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &cyan,
                            1.8,
                            None,
                        );
                    }
                }
                2 => {
                    if let Ok(green) = self.brush(rgb(74, 222, 128)) {
                        self.target.DrawEllipse(
                            &D2D1_ELLIPSE {
                                point: pt(ring_x, pcy),
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &green,
                            1.8,
                            None,
                        );
                        self.target.DrawLine(
                            pt(ring_x - 2.0, pcy),
                            pt(ring_x - 0.4, pcy + 1.8),
                            &green,
                            1.2,
                            &self.round_stroke,
                        );
                        self.target.DrawLine(
                            pt(ring_x - 0.4, pcy + 1.8),
                            pt(ring_x + 2.2, pcy - 1.5),
                            &green,
                            1.2,
                            &self.round_stroke,
                        );
                    }
                }
                _ => {}
            }
            let clock_rect = if mode == 3 {
                pill
            } else {
                RectF::new(pill.left + 20.0, pill.top, pill.right - 4.0, pill.bottom)
            };
            self.draw_text("09:41", &self.formats.micro_center_bold, clock_rect, white);

            self.draw_text(
                label,
                &self.formats.segment,
                RectF::new(rect.left + 4.0, rect.bottom - 24.0, rect.right - 4.0, rect.bottom - 4.0),
                if is_sel { white } else { muted },
            );

            if is_sel {
                self.draw_check_badge(rect.right - 10.0, rect.top + 10.0);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_monitor_canvas(
        &self,
        canvas_rect: RectF,
        monitors: &[MonitorCard],
        reset_pill: Option<RectF>,
        active_label: &str,
        lang: AppLang,
        hovered: Option<SettingsAction>,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        if let (Ok(bg), Ok(border)) = (self.brush(rgb(24, 26, 31)), self.brush(rgb(46, 49, 57))) {
            let rr = D2D1_ROUNDED_RECT {
                rect: canvas_rect.to_d2d(),
                radiusX: 9.0,
                radiusY: 9.0,
            };
            self.target.FillRoundedRectangle(&rr, &bg);
            self.target.DrawRoundedRectangle(&rr, &border, 1.0, None);
        }

        for mon in monitors {
            let action = SettingsAction::SetDisplayIndex(mon.index as i32);
            let is_hov = hovered == Some(action);
            let fill = if mon.is_active {
                rgb(22, 44, 34)
            } else if is_hov {
                rgb(44, 48, 58)
            } else {
                rgb(34, 37, 45)
            };
            let stroke = if mon.is_active {
                rgb(34, 197, 94)
            } else if is_hov {
                rgb(100, 110, 128)
            } else {
                rgb(64, 68, 78)
            };
            if let (Ok(fb), Ok(sb)) = (self.brush(fill), self.brush(stroke)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: mon.rect.to_d2d(),
                    radiusX: 7.0,
                    radiusY: 7.0,
                };
                self.target.FillRoundedRectangle(&rr, &fb);
                self.target
                    .DrawRoundedRectangle(&rr, &sb, if mon.is_active { 1.8 } else { 1.1 }, None);
            }

            if mon.is_active {
                let notch_w = (mon.rect.width() * 0.34).clamp(18.0, 44.0);
                let nl = mon.rect.center().0 - notch_w * 0.5;
                let notch_r = RectF::new(nl, mon.rect.top + 1.0, nl + notch_w, mon.rect.top + 8.0);
                if let Ok(black) = self.brush(rgb(8, 9, 11)) {
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: notch_r.to_d2d(),
                            radiusX: 3.5,
                            radiusY: 3.5,
                        },
                        &black,
                    );
                }
            }

            let cy = mon.rect.center().1;
            self.draw_text(
                &(mon.index + 1).to_string(),
                &self.formats.segment,
                RectF::new(mon.rect.left, cy - 16.0, mon.rect.right, cy + 2.0),
                if mon.is_active { white } else { muted },
            );
            let sub = if mon.is_primary {
                format!("{} · Main", mon.resolution)
            } else {
                mon.resolution.clone()
            };
            self.draw_text(
                &sub,
                &self.formats.micro_center,
                RectF::new(mon.rect.left + 3.0, cy + 2.0, mon.rect.right - 3.0, cy + 18.0),
                muted,
            );
        }

        self.draw_text(
            active_label,
            &self.formats.row_sub,
            RectF::new(
                canvas_rect.left + 2.0,
                canvas_rect.bottom + 8.0,
                canvas_rect.right - 150.0,
                canvas_rect.bottom + 30.0,
            ),
            muted,
        );

        if let Some(pill) = reset_pill {
            let bg = if hovered == Some(SettingsAction::SetDisplayIndex(-1)) {
                rgb(66, 70, 82)
            } else {
                rgb(50, 53, 62)
            };
            if let Ok(b) = self.brush(bg) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: pill.to_d2d(),
                        radiusX: 6.0,
                        radiusY: 6.0,
                    },
                    &b,
                );
            }
            self.draw_text(
                lang.tr("Main display (Auto)", "Pantalla principal (Auto)"),
                &self.formats.micro_center_bold,
                pill,
                white,
            );
        }
    }

    unsafe fn draw_style_gallery(
        &self,
        selected: u32,
        cards: &[(u32, &'static str, &'static str, RectF); 2],
        hovered: Option<SettingsAction>,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        for &(style_id, title, sub, rect) in cards {
            let is_sel = style_id == selected;
            let is_hov = hovered == Some(SettingsAction::SetNotchStyle(style_id));
            let bg = if is_sel {
                rgb(32, 38, 52)
            } else if is_hov {
                rgb(46, 49, 57)
            } else {
                rgb(31, 33, 38)
            };
            let border = if is_sel {
                rgb(59, 130, 246)
            } else {
                rgb(54, 57, 66)
            };
            if let (Ok(bg_b), Ok(border_b)) = (self.brush(bg), self.brush(border)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: rect.to_d2d(),
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                self.target.FillRoundedRectangle(&rr, &bg_b);
                self.target
                    .DrawRoundedRectangle(&rr, &border_b, if is_sel { 1.6 } else { 1.0 }, None);
            }

            let preview_box = RectF::new(
                rect.left + 14.0,
                rect.top + 10.0,
                rect.right - 14.0,
                rect.top + 48.0,
            );
            if let Ok(wall) = self.brush(rgb(44, 50, 64)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: preview_box.to_d2d(),
                        radiusX: 6.0,
                        radiusY: 6.0,
                    },
                    &wall,
                );
            }
            let cx = preview_box.center().0;
            let pill_y = if style_id == 0 {
                preview_box.top
            } else {
                preview_box.top + 7.0
            };
            let pill_r = RectF::new(cx - 34.0, pill_y, cx + 34.0, pill_y + 15.0);
            if let Ok(black) = self.brush(rgb(8, 9, 11)) {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: pill_r.to_d2d(),
                        radiusX: if style_id == 0 { 6.0 } else { 7.5 },
                        radiusY: if style_id == 0 { 6.0 } else { 7.5 },
                    },
                    &black,
                );
            }

            self.draw_text(
                title,
                &self.formats.segment,
                RectF::new(rect.left + 8.0, rect.top + 52.0, rect.right - 8.0, rect.top + 69.0),
                if is_sel { white } else { muted },
            );
            self.draw_text(
                sub,
                &self.formats.micro_center,
                RectF::new(rect.left + 8.0, rect.top + 68.0, rect.right - 8.0, rect.bottom - 4.0),
                muted,
            );
            if is_sel {
                self.draw_check_badge(rect.right - 11.0, rect.top + 11.0);
            }
        }
    }

    unsafe fn draw_today_preview(
        &self,
        rect: RectF,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        if let (Ok(bg), Ok(border)) = (self.brush(rgb(24, 26, 31)), self.brush(rgb(46, 49, 57))) {
            let rr = D2D1_ROUNDED_RECT {
                rect: rect.to_d2d(),
                radiusX: 10.0,
                radiusY: 10.0,
            };
            self.target.FillRoundedRectangle(&rr, &bg);
            self.target.DrawRoundedRectangle(&rr, &border, 1.0, None);
        }
        let cx = rect.center().0;
        let mini = RectF::new(cx - 108.0, rect.top + 6.0, cx + 108.0, rect.bottom - 6.0);
        if let Ok(black) = self.brush(rgb(8, 9, 11)) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: mini.to_d2d(),
                    radiusX: 12.0,
                    radiusY: 12.0,
                },
                &black,
            );
        }
        self.draw_text(
            "Today · 09:41",
            &self.formats.micro_center_bold,
            RectF::new(mini.left + 10.0, mini.top + 5.0, mini.right - 10.0, mini.top + 19.0),
            white,
        );
        if let (Ok(card_b), Ok(accent)) =
            (self.brush(rgb(26, 29, 36)), self.brush(rgb(59, 130, 246)))
        {
            let row1 = RectF::new(mini.left + 14.0, mini.top + 23.0, mini.right - 14.0, mini.top + 41.0);
            let row2 = RectF::new(mini.left + 14.0, mini.top + 45.0, mini.right - 14.0, mini.bottom - 7.0);
            for r in [row1, row2] {
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: r.to_d2d(),
                        radiusX: 5.0,
                        radiusY: 5.0,
                    },
                    &card_b,
                );
            }
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: pt(row1.left + 9.0, row1.center().1),
                    radiusX: 3.0,
                    radiusY: 3.0,
                },
                &accent,
            );
            self.draw_text(
                "Messages · Standup in 10 min",
                &self.formats.micro,
                RectF::new(row1.left + 17.0, row1.top, row1.right - 6.0, row1.bottom),
                white,
            );
            self.draw_text(
                "Calendar · Design review 14:00",
                &self.formats.micro,
                RectF::new(row2.left + 10.0, row2.top, row2.right - 6.0, row2.bottom),
                muted,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_widget_picker(
        &self,
        editing_right: bool,
        left_tab: RectF,
        right_tab: RectF,
        left_widget: u32,
        right_widget: u32,
        tiles: &[(u32, &'static str, RectF)],
        lang: AppLang,
        hovered: Option<SettingsAction>,
        white: &ID2D1SolidColorBrush,
        muted: &ID2D1SolidColorBrush,
    ) {
        for (is_right, tab_rect, label) in [
            (false, left_tab, lang.tr("Left slot (L)", "Ranura izq. (L)")),
            (true, right_tab, lang.tr("Right slot (R)", "Ranura der. (R)")),
        ] {
            let active = editing_right == is_right;
            let hov = hovered == Some(SettingsAction::SelectWidgetSlot(is_right));
            let bg = if active {
                rgb(46, 62, 98)
            } else if hov {
                rgb(52, 55, 64)
            } else {
                rgb(31, 33, 38)
            };
            let border = if active {
                rgb(59, 130, 246)
            } else {
                rgb(52, 55, 64)
            };
            if let (Ok(bg_b), Ok(bd_b)) = (self.brush(bg), self.brush(border)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: tab_rect.to_d2d(),
                    radiusX: 7.0,
                    radiusY: 7.0,
                };
                self.target.FillRoundedRectangle(&rr, &bg_b);
                self.target.DrawRoundedRectangle(&rr, &bd_b, 1.1, None);
            }
            self.draw_text(label, &self.formats.segment, tab_rect, if active { white } else { muted });
        }

        for &(id, name, rect) in tiles {
            let is_left = id == left_widget;
            let is_right = id == right_widget;
            let is_selected_for_active = if editing_right { is_right } else { is_left };
            let is_hov = hovered == Some(SettingsAction::PickWidget(id));
            let bg = if is_selected_for_active {
                rgb(32, 42, 60)
            } else if is_left || is_right {
                rgb(34, 38, 46)
            } else if is_hov {
                rgb(46, 49, 58)
            } else {
                rgb(30, 32, 37)
            };
            let border = if is_selected_for_active {
                rgb(59, 130, 246)
            } else if is_left || is_right {
                rgb(86, 102, 136)
            } else {
                rgb(50, 53, 62)
            };
            if let (Ok(bg_b), Ok(bd_b)) = (self.brush(bg), self.brush(border)) {
                let rr = D2D1_ROUNDED_RECT {
                    rect: rect.to_d2d(),
                    radiusX: 8.0,
                    radiusY: 8.0,
                };
                self.target.FillRoundedRectangle(&rr, &bg_b);
                self.target
                    .DrawRoundedRectangle(&rr, &bd_b, if is_selected_for_active { 1.5 } else { 1.0 }, None);
            }

            self.draw_text(
                name,
                &self.formats.segment,
                RectF::new(rect.left + 6.0, rect.top + 14.0, rect.right - 6.0, rect.bottom - 6.0),
                if is_left || is_right { white } else { muted },
            );

            let mut badge_x = rect.right - 18.0;
            if is_right {
                self.draw_slot_pill(RectF::new(badge_x, rect.top + 5.0, badge_x + 13.0, rect.top + 17.0), "R", rgb(139, 92, 246));
                badge_x -= 16.0;
            }
            if is_left {
                self.draw_slot_pill(RectF::new(badge_x, rect.top + 5.0, badge_x + 13.0, rect.top + 17.0), "L", rgb(59, 130, 246));
            }
        }
    }

    unsafe fn draw_slot_pill(&self, rect: RectF, letter: &str, color: D2D1_COLOR_F) {
        if let (Ok(bg), Ok(white)) = (self.brush(color), self.brush(rgb(255, 255, 255))) {
            self.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect.to_d2d(),
                    radiusX: 4.0,
                    radiusY: 4.0,
                },
                &bg,
            );
            self.draw_text(letter, &self.formats.micro_center_bold, rect, &white);
        }
    }

    unsafe fn draw_sidebar_glyph(&self, section: SettingsSection, cx: f32, cy: f32) {
        let Ok(white) = self.brush(rgb(255, 255, 255)) else {
            return;
        };
        match section {
            SettingsSection::General => {
                self.target.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 3.4,
                        radiusY: 3.4,
                    },
                    &white,
                    1.5,
                    None,
                );
                for i in 0..8 {
                    let a = (i as f32) * (PI / 4.0);
                    self.target.DrawLine(
                        pt(cx + 3.5 * a.cos(), cy + 3.5 * a.sin()),
                        pt(cx + 5.2 * a.cos(), cy + 5.2 * a.sin()),
                        &white,
                        1.4,
                        &self.round_stroke,
                    );
                }
            }
            SettingsSection::Display => {
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(cx - 5.2, cy - 4.4, cx + 5.2, cy + 2.4).to_d2d(),
                        radiusX: 1.5,
                        radiusY: 1.5,
                    },
                    &white,
                    1.4,
                    None,
                );
                self.target.DrawLine(
                    pt(cx - 2.8, cy + 5.0),
                    pt(cx + 2.8, cy + 5.0),
                    &white,
                    1.4,
                    &self.round_stroke,
                );
            }
            SettingsSection::Pages => {
                for dy in [-3.4f32, 0.0, 3.4] {
                    self.target.DrawLine(
                        pt(cx - 4.6, cy + dy),
                        pt(cx + 4.6, cy + dy),
                        &white,
                        1.5,
                        &self.round_stroke,
                    );
                }
            }
            SettingsSection::Appearance => {
                self.target.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy),
                        radiusX: 5.0,
                        radiusY: 5.0,
                    },
                    &white,
                    1.4,
                    None,
                );
                if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(pt(cx, cy - 4.8), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: pt(cx, cy + 4.8),
                            size: D2D_SIZE_F {
                                width: 4.8,
                                height: 4.8,
                            },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: D2D1_ARC_SIZE_SMALL,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                        self.target.FillGeometry(&geom, &white, None);
                    }
                }
            }
            SettingsSection::MusicAndLyrics => {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx - 1.8, cy + 3.2),
                        radiusX: 2.2,
                        radiusY: 1.8,
                    },
                    &white,
                );
                self.target.DrawLine(
                    pt(cx, cy + 3.0),
                    pt(cx, cy - 4.6),
                    &white,
                    1.5,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx, cy - 4.6),
                    pt(cx + 3.8, cy - 3.0),
                    &white,
                    1.6,
                    &self.round_stroke,
                );
            }
            SettingsSection::Notifications | SettingsSection::HudAndPopups => {
                if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(pt(cx - 4.5, cy + 3.0), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(pt(cx - 3.2, cy - 1.0));
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: pt(cx + 3.2, cy - 1.0),
                            size: D2D_SIZE_F {
                                width: 3.2,
                                height: 3.6,
                            },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: D2D1_ARC_SIZE_SMALL,
                        });
                        sink.AddLine(pt(cx + 4.5, cy + 3.0));
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                        self.target.FillGeometry(&geom, &white, None);
                    }
                }
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy + 4.6),
                        radiusX: 1.3,
                        radiusY: 1.3,
                    },
                    &white,
                );
            }
            SettingsSection::Widgets => {
                for dx in [-3.4f32, 1.0] {
                    for dy in [-3.4f32, 1.0] {
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: RectF::new(cx + dx, cy + dy, cx + dx + 3.0, cy + dy + 3.0)
                                    .to_d2d(),
                                radiusX: 0.9,
                                radiusY: 0.9,
                            },
                            &white,
                        );
                    }
                }
            }
            SettingsSection::AskLuixiang => {
                for dx in [-2.2f32, 2.2] {
                    self.target.DrawLine(
                        pt(cx + dx, cy - 3.4),
                        pt(cx + dx, cy + 3.4),
                        &white,
                        2.1,
                        &self.round_stroke,
                    );
                }
            }
            SettingsSection::Todo => {
                self.target.DrawLine(
                    pt(cx - 4.2, cy + 0.2),
                    pt(cx - 1.2, cy + 3.2),
                    &white,
                    1.8,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx - 1.2, cy + 3.2),
                    pt(cx + 4.4, cy - 3.0),
                    &white,
                    1.8,
                    &self.round_stroke,
                );
            }
            SettingsSection::Pomodoro => {
                self.target.DrawEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy + 0.8),
                        radiusX: 4.4,
                        radiusY: 4.4,
                    },
                    &white,
                    1.4,
                    None,
                );
                self.target.DrawLine(
                    pt(cx - 1.8, cy - 5.2),
                    pt(cx + 1.8, cy - 5.2),
                    &white,
                    1.4,
                    &self.round_stroke,
                );
                self.target.DrawLine(
                    pt(cx, cy + 0.8),
                    pt(cx, cy - 1.6),
                    &white,
                    1.4,
                    &self.round_stroke,
                );
            }
            SettingsSection::Water => {
                if let Ok(geom) = self.d2d_factory.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        let r = 3.8;
                        sink.BeginFigure(pt(cx, cy - 5.2), D2D1_FIGURE_BEGIN_FILLED);
                        sink.AddLine(pt(cx + r, cy + 1.2));
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: pt(cx - r, cy + 1.2),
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
                        self.target.FillGeometry(&geom, &white, None);
                    }
                }
            }
            SettingsSection::Shelf => {
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: RectF::new(cx - 5.0, cy - 3.6, cx + 5.0, cy + 4.2).to_d2d(),
                        radiusX: 1.6,
                        radiusY: 1.6,
                    },
                    &white,
                    1.4,
                    None,
                );
                self.target.DrawLine(
                    pt(cx - 4.8, cy + 0.6),
                    pt(cx + 4.8, cy + 0.6),
                    &white,
                    1.3,
                    None,
                );
            }
            SettingsSection::About => {
                self.target.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: pt(cx, cy - 3.4),
                        radiusX: 1.2,
                        radiusY: 1.2,
                    },
                    &white,
                );
                self.target.DrawLine(
                    pt(cx, cy - 0.8),
                    pt(cx, cy + 4.4),
                    &white,
                    1.8,
                    &self.round_stroke,
                );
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

struct SettingsWindowRuntime {
    owner_hwnd: HWND,
    data_path: Option<PathBuf>,
    settings: Settings,
    water: WaterTracker,
    services: ServiceRegistry,
    monitors: Vec<MonitorInfo>,
    ui: SettingsWindowState,
    renderer: SettingsRenderer,
    mouse_inside: bool,
    small_icon: Option<HICON>,
    big_icon: Option<HICON>,
}

#[derive(Default)]
pub struct SettingsWindowHandle {
    hwnd: Option<HWND>,
}

impl SettingsWindowHandle {
    pub fn open_or_focus(
        &mut self,
        owner_hwnd: HWND,
        section: SettingsSection,
        settings: &Settings,
        water: &WaterTracker,
        services: &ServiceRegistry,
        data_path: Option<PathBuf>,
    ) {
        let monitors = enumerate_monitors();
        if let Some(existing) = self.hwnd {
            if unsafe { IsWindow(existing) }.as_bool() {
                unsafe {
                    let ptr = GetWindowLongPtrW(existing, GWLP_USERDATA) as *mut SettingsWindowRuntime;
                    if !ptr.is_null() {
                        let rt = &mut *ptr;
                        rt.settings = settings.clone();
                        rt.water = water.clone();
                        rt.services = services.clone();
                        rt.monitors = monitors;
                        rt.ui.section = section;
                        rt.ui.hovered = None;
                        present_settings(existing, rt);
                    }
                    let _ = ShowWindow(existing, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(existing);
                }
                return;
            }
            self.hwnd = None;
        }

        let Ok(renderer) = SettingsRenderer::new() else {
            return;
        };
        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };
        let class_name = w!("LuixiangSettingsWindow");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(settings_wnd_proc),
            hInstance: hinstance.into(),
            hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
            lpszClassName: class_name,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&wc) };

        let mon = resolve_target_monitor(&monitors, settings.display_index);
        let x = mon.left + ((mon.width() - SETTINGS_WIDTH as i32) / 2).max(20);
        let y = mon.top + ((mon.height() - SETTINGS_HEIGHT as i32) / 2).max(48);

        let runtime = Box::new(SettingsWindowRuntime {
            owner_hwnd,
            data_path,
            settings: settings.clone(),
            water: water.clone(),
            services: services.clone(),
            monitors,
            ui: SettingsWindowState {
                section,
                hovered: None,
                widget_slot_right: false,
                gemini_feedback: None,
            },
            renderer,
            mouse_inside: false,
            small_icon: create_app_hicon(16),
            big_icon: create_app_hicon(32),
        });
        let raw_ptr = Box::into_raw(runtime);

        let created = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED,
                class_name,
                w!("Luixiang Settings"),
                WS_POPUP,
                x,
                y,
                SETTINGS_WIDTH as i32,
                SETTINGS_HEIGHT as i32,
                None,
                None,
                HINSTANCE(hinstance.0),
                Some(raw_ptr as *const _),
            )
        };

        match created {
            Ok(hwnd) => {
                self.hwnd = Some(hwnd);
                unsafe {
                    let rt_ref = &*raw_ptr;
                    if let Some(icon) = rt_ref.small_icon {
                        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_SMALL as usize), LPARAM(icon.0 as isize));
                    }
                    if let Some(icon) = rt_ref.big_icon {
                        let _ = SendMessageW(hwnd, WM_SETICON, WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
                    }
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
            Err(_) => unsafe {
                let mut rt = Box::from_raw(raw_ptr);
                if let Some(icon) = rt.small_icon.take() {
                    let _ = DestroyIcon(icon);
                }
                if let Some(icon) = rt.big_icon.take() {
                    let _ = DestroyIcon(icon);
                }
            },
        }
    }

    pub fn sync_external(&mut self, settings: &Settings, water: &WaterTracker) {
        let Some(hwnd) = self.hwnd else {
            return;
        };
        if !unsafe { IsWindow(hwnd) }.as_bool() {
            self.hwnd = None;
            return;
        }
        unsafe {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindowRuntime;
            if !ptr.is_null() {
                let rt = &mut *ptr;
                rt.settings = settings.clone();
                rt.water = water.clone();
                present_settings(hwnd, rt);
            }
        }
    }

    pub fn sync_services(&mut self, services: &ServiceRegistry) {
        let Some(hwnd) = self.hwnd else {
            return;
        };
        if !unsafe { IsWindow(hwnd) }.as_bool() {
            self.hwnd = None;
            return;
        }
        unsafe {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindowRuntime;
            if !ptr.is_null() {
                let rt = &mut *ptr;
                rt.services = services.clone();
                present_settings(hwnd, rt);
            }
        }
    }

    pub fn mark_closed(&mut self) {
        self.hwnd = None;
    }

    pub fn close(&mut self) {
        if let Some(hwnd) = self.hwnd.take() {
            if unsafe { IsWindow(hwnd) }.as_bool() {
                let _ = unsafe { DestroyWindow(hwnd) };
            }
        }
    }
}

fn present_settings(hwnd: HWND, rt: &mut SettingsWindowRuntime) {
    let layout = compute_settings_layout(
        &rt.ui,
        &rt.settings,
        &rt.water,
        &rt.services,
        &rt.monitors,
    );
    rt.renderer
        .present_layered(hwnd, rt.ui.section, rt.ui.hovered, &layout);
}

fn persist_and_notify(rt: &SettingsWindowRuntime, settings_changed: bool, water_changed: bool) {
    if let Some(dir) = &rt.data_path {
        if settings_changed {
            let _ = rt.settings.save_to(&dir.join("settings.txt"));
        }
        if water_changed {
            let _ = rt.water.save_to(&dir.join("water.txt"));
        }
    }
    if settings_changed || water_changed {
        let _ = unsafe { PostMessageW(rt.owner_hwnd, WM_APP_SETTINGS_CHANGED, WPARAM(0), LPARAM(0)) };
    }
}

fn handle_paste_gemini_key(hwnd: HWND, rt: &mut SettingsWindowRuntime) {
    let Some(dir) = rt.data_path.clone() else {
        rt.ui.gemini_feedback = Some(("App data folder unavailable".to_string(), true));
        return;
    };
    let Some(text) = read_clipboard_text(hwnd) else {
        rt.ui.gemini_feedback = Some(("Clipboard has no text".to_string(), true));
        return;
    };
    match save_gemini_api_key(&dir, &text) {
        Ok(()) => {
            rt.services.refresh_from_data_dir(Some(&dir));
            rt.ui.gemini_feedback = Some(("Saved (DPAPI encrypted)".to_string(), false));
            let _ = unsafe { PostMessageW(rt.owner_hwnd, WM_APP_SETTINGS_CHANGED, WPARAM(0), LPARAM(0)) };
        }
        Err(err) => {
            rt.ui.gemini_feedback = Some((err, true));
        }
    }
}

fn handle_clear_gemini_key(rt: &mut SettingsWindowRuntime) {
    let Some(dir) = rt.data_path.clone() else {
        return;
    };
    match clear_gemini_api_key(&dir) {
        Ok(()) => {
            rt.services.refresh_from_data_dir(Some(&dir));
            rt.ui.gemini_feedback = Some(("Key removed".to_string(), false));
            let _ = unsafe { PostMessageW(rt.owner_hwnd, WM_APP_SETTINGS_CHANGED, WPARAM(0), LPARAM(0)) };
        }
        Err(err) => {
            rt.ui.gemini_feedback = Some((err, true));
        }
    }
}

fn loword_i16(lparam: LPARAM) -> f32 {
    (lparam.0 as i16) as f32
}

fn hiword_i16(lparam: LPARAM) -> f32 {
    ((lparam.0 >> 16) as i16) as f32
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = &*(lparam.0 as *const CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        let rt = &mut *(cs.lpCreateParams as *mut SettingsWindowRuntime);
        present_settings(hwnd, rt);
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindowRuntime;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let rt = &mut *ptr;

    match msg {
        WM_MOUSEMOVE => {
            if !rt.mouse_inside {
                rt.mouse_inside = true;
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
            }
            let x = loword_i16(lparam);
            let y = hiword_i16(lparam);
            let layout = compute_settings_layout(
                &rt.ui,
                &rt.settings,
                &rt.water,
                &rt.services,
                &rt.monitors,
            );
            let next_hover = hit_test_settings(&layout, x, y);
            if next_hover != rt.ui.hovered {
                rt.ui.hovered = next_hover;
                rt.renderer
                    .present_layered(hwnd, rt.ui.section, rt.ui.hovered, &layout);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            rt.mouse_inside = false;
            if rt.ui.hovered.is_some() {
                rt.ui.hovered = None;
                present_settings(hwnd, rt);
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = loword_i16(lparam);
            let y = hiword_i16(lparam);
            let layout = compute_settings_layout(
                &rt.ui,
                &rt.settings,
                &rt.water,
                &rt.services,
                &rt.monitors,
            );
            if let Some(action) = hit_test_settings(&layout, x, y) {
                let mutation = apply_settings_action(
                    &mut rt.ui,
                    &mut rt.settings,
                    &mut rt.water,
                    action,
                );
                if mutation.close_requested {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if let Some(next_sec) = mutation.selected_section {
                    rt.ui.section = next_sec;
                    rt.ui.hovered = None;
                    if next_sec == SettingsSection::Display {
                        rt.monitors = enumerate_monitors();
                    }
                }
                if mutation.paste_gemini_key {
                    handle_paste_gemini_key(hwnd, rt);
                } else if mutation.clear_gemini_key {
                    handle_clear_gemini_key(rt);
                }
                persist_and_notify(rt, mutation.settings_changed, mutation.water_changed);
                present_settings(hwnd, rt);
            } else if layout.drag_strip.contains(x, y) {
                let _ = ReleaseCapture();
                let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, WPARAM(HTCAPTION as usize), LPARAM(0));
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if (wparam.0 as u16) == VK_ESCAPE.0 {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let owner = rt.owner_hwnd;
            if let Some(icon) = rt.small_icon.take() {
                let _ = DestroyIcon(icon);
            }
            if let Some(icon) = rt.big_icon.take() {
                let _ = DestroyIcon(icon);
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            let _ = PostMessageW(owner, WM_APP_SETTINGS_CLOSED, WPARAM(0), LPARAM(0));
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn build_left_rounded_rect(
    factory: &ID2D1Factory,
    w: f32,
    h: f32,
    r: f32,
) -> windows::core::Result<ID2D1PathGeometry> {
    unsafe {
        let geom = factory.CreatePathGeometry()?;
        let sink = geom.Open()?;
        sink.BeginFigure(pt(r, 0.5), D2D1_FIGURE_BEGIN_FILLED);
        sink.AddLine(pt(w, 0.5));
        sink.AddLine(pt(w, h - 0.5));
        sink.AddLine(pt(r, h - 0.5));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(0.5, h - r),
            size: D2D_SIZE_F {
                width: r,
                height: r,
            },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: D2D1_ARC_SIZE_SMALL,
        });
        sink.AddLine(pt(0.5, r));
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: pt(r, 0.5),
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

fn create_settings_formats(factory: &IDWriteFactory) -> windows::core::Result<SettingsTextFormats> {
    let make = |size: f32,
                weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
                h_align: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT|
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
            fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
            Ok(fmt)
        }
    };

    Ok(SettingsTextFormats {
        heading: make(21.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        hero_title: make(22.0, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        hero_sub: make(11.6, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        sidebar: make(12.3, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        group_header: make(11.3, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        row_title: make(12.8, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        row_sub: make(10.8, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        segment: make(11.2, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        value_right: make(11.6, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_TRAILING)?,
        badge: make(10.4, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        micro: make(9.8, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
        micro_center: make(9.8, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_CENTER)?,
        micro_center_bold: make(9.8, DWRITE_FONT_WEIGHT_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
    })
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
