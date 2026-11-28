//! Embedded `new_ico_xiang` fragrant-stag app icon, Direct2D badge renderer, and `.ico` builder.

use crate::ui::preview::encode_png_rgba;
use crate::ui::renderer::DibSurface;
use std::ffi::c_void;
use std::fs;
use std::io;
use std::mem::{size_of, ManuallyDrop};
use std::path::Path;
use std::ptr::null_mut;
use std::sync::OnceLock;
use windows::Foundation::Numerics::Matrix3x2;
use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapInterpolationMode, BitmapPixelFormat, BitmapTransform,
    ColorManagementMode, ExifOrientationMode,
};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};
use windows::Win32::Foundation::{BOOL, RECT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1DCRenderTarget, ID2D1Factory, ID2D1Geometry,
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_LAYER_OPTIONS_NONE, D2D1_LAYER_PARAMETERS, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, HICON, ICONINFO};

const ICO_SIZES: [u32; 4] = [16, 32, 48, 256];
const NEW_ICON_JPEG: &[u8] = include_bytes!("../../assets/new_ico_xiang.jpg");
const DECODE_MAX_DIM: u32 = 512;

struct DecodedArt {
    width: u32,
    height: u32,
    bgra_premul: Vec<u8>,
}

static DECODED_ART: OnceLock<Option<DecodedArt>> = OnceLock::new();
static ICON_128_CACHE: OnceLock<Option<Vec<u8>>> = OnceLock::new();

fn decode_embedded_art() -> Option<DecodedArt> {
    // Unit tests run on worker threads without a message loop; ignore RPC_E_CHANGED_MODE.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };

    let stream = InMemoryRandomAccessStream::new().ok()?;
    let writer = DataWriter::CreateDataWriter(&stream).ok()?;
    writer.WriteBytes(NEW_ICON_JPEG).ok()?;
    writer.StoreAsync().ok()?.get().ok()?;
    writer.FlushAsync().ok()?.get().ok()?;
    let _ = writer.DetachStream();
    stream.Seek(0).ok()?;

    let decoder = BitmapDecoder::CreateAsync(&stream).ok()?.get().ok()?;
    let pw = decoder.PixelWidth().ok()?;
    let ph = decoder.PixelHeight().ok()?;
    if pw == 0 || ph == 0 {
        return None;
    }

    let (tw, th) = if pw > DECODE_MAX_DIM || ph > DECODE_MAX_DIM {
        let scale = (DECODE_MAX_DIM as f64) / (pw.max(ph) as f64);
        (
            ((pw as f64) * scale).round().max(1.0) as u32,
            ((ph as f64) * scale).round().max(1.0) as u32,
        )
    } else {
        (pw, ph)
    };

    let transform = BitmapTransform::new().ok()?;
    transform.SetScaledWidth(tw).ok()?;
    transform.SetScaledHeight(th).ok()?;
    transform
        .SetInterpolationMode(BitmapInterpolationMode::Fant)
        .ok()?;

    let provider = decoder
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
    let raw = provider.DetachPixelData().ok()?;
    let bgra = raw.to_vec();
    let expected_len = (tw as usize).checked_mul(th as usize)?.checked_mul(4)?;
    if bgra.len() < expected_len {
        return None;
    }
    Some(DecodedArt {
        width: tw,
        height: th,
        bgra_premul: bgra,
    })
}

fn cached_art() -> Option<&'static DecodedArt> {
    DECODED_ART.get_or_init(decode_embedded_art).as_ref()
}

fn resample_premul_bgra(art: &DecodedArt, dst_w: u32, dst_h: u32) -> Vec<u8> {
    let dst_w = dst_w.max(1);
    let dst_h = dst_h.max(1);
    let mut out = vec![0u8; (dst_w as usize) * (dst_h as usize) * 4];
    let sx_scale = (art.width as f32) / (dst_w as f32);
    let sy_scale = (art.height as f32) / (dst_h as f32);

    for dy in 0..dst_h {
        let y0f = (dy as f32) * sy_scale;
        let y1f = ((dy + 1) as f32) * sy_scale;
        let iy0 = (y0f.floor() as u32).min(art.height - 1);
        let iy1 = ((y1f.ceil() as u32).max(iy0 + 1)).min(art.height);

        for dx in 0..dst_w {
            let x0f = (dx as f32) * sx_scale;
            let x1f = ((dx + 1) as f32) * sx_scale;
            let ix0 = (x0f.floor() as u32).min(art.width - 1);
            let ix1 = ((x1f.ceil() as u32).max(ix0 + 1)).min(art.width);

            let mut sum_b = 0.0f32;
            let mut sum_g = 0.0f32;
            let mut sum_r = 0.0f32;
            let mut sum_a = 0.0f32;
            let mut total_w = 0.0f32;

            for sy in iy0..iy1 {
                let wy = ((sy as f32 + 1.0).min(y1f) - (sy as f32).max(y0f)).max(0.0);
                if wy <= 0.0 {
                    continue;
                }
                for sx in ix0..ix1 {
                    let wx = ((sx as f32 + 1.0).min(x1f) - (sx as f32).max(x0f)).max(0.0);
                    let w = wx * wy;
                    if w <= 0.0 {
                        continue;
                    }
                    let base = ((sy as usize) * (art.width as usize) + (sx as usize)) * 4;
                    sum_b += f32::from(art.bgra_premul[base]) * w;
                    sum_g += f32::from(art.bgra_premul[base + 1]) * w;
                    sum_r += f32::from(art.bgra_premul[base + 2]) * w;
                    sum_a += f32::from(art.bgra_premul[base + 3]) * w;
                    total_w += w;
                }
            }

            if total_w > 0.0 {
                let dst_base = ((dy as usize) * (dst_w as usize) + (dx as usize)) * 4;
                out[dst_base] = (sum_b / total_w).round().clamp(0.0, 255.0) as u8;
                out[dst_base + 1] = (sum_g / total_w).round().clamp(0.0, 255.0) as u8;
                out[dst_base + 2] = (sum_r / total_w).round().clamp(0.0, 255.0) as u8;
                out[dst_base + 3] = (sum_a / total_w).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    out
}

/// Returns a cached 128x128 premultiplied BGRA badge render for Direct2D UI surfaces.
pub fn icon_bitmap_128() -> Option<&'static [u8]> {
    ICON_128_CACHE
        .get_or_init(|| render_icon_bgra(128))
        .as_deref()
}

/// Renders the Luixiang stag badge icon into a premultiplied BGRA buffer.
pub fn render_icon_bgra(size: u32) -> Option<Vec<u8>> {
    if size == 0 {
        return None;
    }
    let surface = DibSurface::create(size, size)?;
    let factory: ID2D1Factory =
        unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }.ok()?;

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
    let target: ID2D1DCRenderTarget = unsafe {
        factory.CreateDCRenderTarget(&default_props).or_else(|_| {
            let sw_props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
                ..default_props
            };
            factory.CreateDCRenderTarget(&sw_props)
        })
    }
    .ok()?;

    let rc = RECT {
        left: 0,
        top: 0,
        right: size as i32,
        bottom: size as i32,
    };
    let sz = size as f32;
    let pad = sz * 0.04;
    let badge_side = sz - 2.0 * pad;
    let corner_r = badge_side * 0.22;
    let badge_rect = D2D1_ROUNDED_RECT {
        rect: D2D_RECT_F {
            left: pad,
            top: pad,
            right: sz - pad,
            bottom: sz - pad,
        },
        radiusX: corner_r,
        radiusY: corner_r,
    };

    unsafe {
        target.BindDC(surface.hdc, &rc).ok()?;
        target.BeginDraw();
        target.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        target.Clear(Some(&D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }));

        if let Some(art) = cached_art() {
            let max_fit = badge_side.max(1.0);
            let scale = max_fit / (art.width.max(art.height) as f32);
            let dst_w = ((art.width as f32) * scale).round().max(1.0) as u32;
            let dst_h = ((art.height as f32) * scale).round().max(1.0) as u32;
            let resampled = resample_premul_bgra(art, dst_w, dst_h);

            let bmp_props = D2D1_BITMAP_PROPERTIES {
                pixelFormat: pixel_format,
                dpiX: 96.0,
                dpiY: 96.0,
            };
            if let Ok(bmp) = target.CreateBitmap(
                D2D_SIZE_U {
                    width: dst_w,
                    height: dst_h,
                },
                Some(resampled.as_ptr() as *const c_void),
                dst_w * 4,
                &bmp_props,
            ) {
                let left = (sz - dst_w as f32) * 0.5;
                let top = (sz - dst_h as f32) * 0.5;
                let dst_rect = D2D_RECT_F {
                    left,
                    top,
                    right: left + dst_w as f32,
                    bottom: top + dst_h as f32,
                };
                if let Ok(clip_geom) = factory.CreateRoundedRectangleGeometry(&badge_rect) {
                    let mask_geom: ID2D1Geometry = clip_geom.into();
                    let mut params = D2D1_LAYER_PARAMETERS {
                        contentBounds: badge_rect.rect,
                        geometricMask: ManuallyDrop::new(Some(mask_geom)),
                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: Matrix3x2::identity(),
                        opacity: 1.0,
                        opacityBrush: ManuallyDrop::new(None),
                        layerOptions: D2D1_LAYER_OPTIONS_NONE,
                    };
                    if let Ok(layer) = target.CreateLayer(None) {
                        target.PushLayer(&params, &layer);
                        target.DrawBitmap(
                            &bmp,
                            Some(&dst_rect),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                        target.PopLayer();
                    } else {
                        target.DrawBitmap(
                            &bmp,
                            Some(&dst_rect),
                            1.0,
                            D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                            None,
                        );
                    }
                    ManuallyDrop::drop(&mut params.geometricMask);
                    ManuallyDrop::drop(&mut params.opacityBrush);
                }
            }
        }

        target.EndDraw(None, None).ok()?;
        let _ = GdiFlush();
    }

    let len = (size as usize) * (size as usize) * 4;
    let slice = unsafe { std::slice::from_raw_parts(surface.bits as *const u8, len) };
    Some(slice.to_vec())
}

/// Creates a Win32 `HICON` for the given square pixel dimension.
pub fn create_app_hicon(size: u32) -> Option<HICON> {
    let bgra = render_icon_bgra(size)?;

    unsafe {
        let hdc = CreateCompatibleDC(HDC::default());
        if hdc.is_invalid() {
            return None;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size as i32,
                biHeight: -(size as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits = null_mut();
        let Ok(hbm_color) = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(hdc);
            return None;
        };
        if bits.is_null() {
            let _ = DeleteObject(HGDIOBJ(hbm_color.0));
            let _ = DeleteDC(hdc);
            return None;
        }

        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
        let _ = DeleteDC(hdc);

        // 1bpp zeroed mask lets the 32bpp alpha channel drive per-pixel transparency.
        let stride_words = ((size as usize).div_ceil(16)) * 2;
        let mask_bytes = vec![0u8; stride_words * (size as usize)];
        let hbm_mask: HBITMAP = CreateBitmap(
            size as i32,
            size as i32,
            1,
            1,
            Some(mask_bytes.as_ptr().cast()),
        );
        if hbm_mask.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(hbm_color.0));
            return None;
        }

        let info = ICONINFO {
            fIcon: BOOL(1),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: hbm_mask,
            hbmColor: hbm_color,
        };
        let icon = CreateIconIndirect(&info).ok();

        let _ = DeleteObject(HGDIOBJ(hbm_color.0));
        let _ = DeleteObject(HGDIOBJ(hbm_mask.0));
        icon
    }
}

fn premultiplied_bgra_to_rgba(bgra: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(bgra.len());
    for px in bgra.chunks_exact(4) {
        let b = px[0];
        let g = px[1];
        let r = px[2];
        let a = px[3];
        if a == 0 {
            rgba.extend_from_slice(&[0, 0, 0, 0]);
        } else if a == 255 {
            rgba.extend_from_slice(&[r, g, b, 255]);
        } else {
            let af = f32::from(a) / 255.0;
            let ur = (f32::from(r) / af).round().clamp(0.0, 255.0) as u8;
            let ug = (f32::from(g) / af).round().clamp(0.0, 255.0) as u8;
            let ub = (f32::from(b) / af).round().clamp(0.0, 255.0) as u8;
            rgba.extend_from_slice(&[ur, ug, ub, a]);
        }
    }
    rgba
}

/// Builds a multi-size Windows `.ico` file containing PNG frames at 16, 32, 48, and 256 px.
pub fn build_ico_bytes() -> Vec<u8> {
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(ICO_SIZES.len());
    for size in ICO_SIZES {
        let bgra = render_icon_bgra(size)
            .unwrap_or_else(|| vec![0u8; (size as usize) * (size as usize) * 4]);
        let rgba = premultiplied_bgra_to_rgba(&bgra);
        let png = encode_png_rgba(size, size, &rgba);
        frames.push((size, png));
    }

    let count = frames.len() as u16;
    let header_len = 6 + frames.len() * 16;
    let total_len: usize = header_len + frames.iter().map(|(_, p)| p.len()).sum::<usize>();
    let mut out = Vec::with_capacity(total_len);

    // ICONDIR
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());

    // ICONDIRENTRY table
    let mut offset = header_len;
    for (size, png) in &frames {
        let dim = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim);
        out.push(dim);
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += png.len();
    }

    for (_, png) in frames {
        out.extend_from_slice(&png);
    }
    out
}

/// Writes the multi-size `luixiang.ico` file to disk.
pub fn write_ico_file(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let bytes = build_ico_bytes();
    fs::write(path, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_embedded_stag_art_preserves_white_background_and_clips_rounded_128() {
        let art = cached_art().expect("embedded new_ico_xiang.jpg should decode");
        assert!(art.width > 64 && art.height > 64);
        assert_eq!(art.width, art.height);

        // Top-left interior pixel of the decoded JPEG preserves the white studio background.
        let tl = (8 * (art.width as usize) + 8) * 4;
        assert!(art.bgra_premul[tl] >= 235);
        assert!(art.bgra_premul[tl + 1] >= 235);
        assert!(art.bgra_premul[tl + 2] >= 235);
        assert_eq!(art.bgra_premul[tl + 3], 255);

        let bmp = icon_bitmap_128().expect("128x128 icon bitmap should render");
        assert_eq!(bmp.len(), 128 * 128 * 4);
        // Outer corner outside the rounded square must be transparent.
        assert_eq!(bmp[3], 0);
        // Top-left interior pixel inside the rounded square stays white and opaque.
        let inner = (16 * 128 + 16) * 4;
        assert_eq!(bmp[inner + 3], 255);
        assert!(bmp[inner] >= 230 && bmp[inner + 1] >= 230 && bmp[inner + 2] >= 230);
        // Center pixel inside the stag icon must be opaque.
        let mid = (64 * 128 + 64) * 4;
        assert_eq!(bmp[mid + 3], 255);
    }

    #[test]
    fn build_ico_bytes_has_valid_header_entries_and_png_payloads() {
        let bytes = build_ico_bytes();
        assert!(bytes.len() > 6 + 4 * 16);
        assert_eq!(&bytes[0..6], &[0, 0, 1, 0, 4, 0]);

        let expected_dims = [16u8, 32u8, 48u8, 0u8];
        for (idx, expected_dim) in expected_dims.iter().enumerate() {
            let entry = &bytes[6 + idx * 16..6 + (idx + 1) * 16];
            assert_eq!(entry[0], *expected_dim);
            assert_eq!(entry[1], *expected_dim);
            let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
            assert!(size > 32);
            assert!(offset + size <= bytes.len());
            assert_eq!(&bytes[offset..offset + 8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        }
    }
}
