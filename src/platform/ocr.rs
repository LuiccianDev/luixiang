use windows::Graphics::Imaging::BitmapDecoder;
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

const BITMAP_FILE_HEADER_LEN: usize = 14;
const BITMAP_INFO_HEADER_MIN: usize = 40;
const BI_BITFIELDS: u32 = 3;
const BI_ALPHABITFIELDS: u32 = 6;

pub fn build_bmp_from_dib(dib: &[u8]) -> Option<Vec<u8>> {
    if dib.len() < BITMAP_INFO_HEADER_MIN {
        return None;
    }

    let bi_size = u32::from_le_bytes(dib[0..4].try_into().ok()?) as usize;
    if bi_size < BITMAP_INFO_HEADER_MIN || bi_size > dib.len() {
        return None;
    }

    let bi_bit_count = u16::from_le_bytes(dib[14..16].try_into().ok()?);
    if bi_bit_count == 0 {
        return None;
    }

    let bi_compression = u32::from_le_bytes(dib[16..20].try_into().ok()?);
    let bi_clr_used = u32::from_le_bytes(dib[32..36].try_into().ok()?) as usize;

    let color_table_bytes = if bi_clr_used > 0 {
        bi_clr_used.checked_mul(4)?
    } else if bi_bit_count <= 8 {
        (1usize << bi_bit_count).checked_mul(4)?
    } else {
        0
    };

    // V4/V5 headers embed bitfield masks inside biSize; classic 40-byte headers append them after.
    let mask_bytes = if bi_size == BITMAP_INFO_HEADER_MIN {
        match bi_compression {
            BI_BITFIELDS => 12,
            BI_ALPHABITFIELDS => 16,
            _ => 0,
        }
    } else {
        0
    };

    let pixel_offset = BITMAP_FILE_HEADER_LEN
        .checked_add(bi_size)?
        .checked_add(color_table_bytes)?
        .checked_add(mask_bytes)?;
    let total_size = BITMAP_FILE_HEADER_LEN.checked_add(dib.len())?;

    if pixel_offset > total_size || total_size > u32::MAX as usize {
        return None;
    }

    let mut bmp = Vec::with_capacity(total_size);
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(total_size as u32).to_le_bytes());
    bmp.extend_from_slice(&0u16.to_le_bytes());
    bmp.extend_from_slice(&0u16.to_le_bytes());
    bmp.extend_from_slice(&(pixel_offset as u32).to_le_bytes());
    bmp.extend_from_slice(dib);
    Some(bmp)
}

pub fn ocr_available() -> bool {
    OcrEngine::TryCreateFromUserProfileLanguages().is_ok()
}

pub fn run_ocr_on_bmp_bytes(bmp_bytes: &[u8]) -> Result<String, String> {
    let stream = InMemoryRandomAccessStream::new()
        .map_err(|e| format!("failed to create OCR memory stream: {e}"))?;
    let writer = DataWriter::CreateDataWriter(&stream)
        .map_err(|e| format!("failed to create OCR stream writer: {e}"))?;
    writer
        .WriteBytes(bmp_bytes)
        .map_err(|e| format!("failed to write BMP bytes: {e}"))?;
    writer
        .StoreAsync()
        .map_err(|e| format!("failed to store BMP stream: {e}"))?
        .get()
        .map_err(|e| format!("failed to finish BMP store: {e}"))?;
    writer
        .FlushAsync()
        .map_err(|e| format!("failed to flush BMP stream: {e}"))?
        .get()
        .map_err(|e| format!("failed to finish BMP flush: {e}"))?;
    let _ = writer.DetachStream();

    stream
        .Seek(0)
        .map_err(|e| format!("failed to rewind OCR stream: {e}"))?;

    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| format!("failed to decode clipboard bitmap: {e}"))?
        .get()
        .map_err(|e| format!("failed to finish bitmap decode: {e}"))?;
    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("failed to extract software bitmap: {e}"))?
        .get()
        .map_err(|e| format!("failed to finish software bitmap: {e}"))?;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("Windows OCR language pack unavailable: {e}"))?;
    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OCR recognition failed to start: {e}"))?
        .get()
        .map_err(|e| format!("OCR recognition failed: {e}"))?;

    let text = result
        .Text()
        .map_err(|e| format!("failed to read OCR text: {e}"))?
        .to_string();
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        Err("No text detected in capture".to_string())
    } else {
        Ok(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_dib(bi_size: u32, bpp: u16, compression: u32, clr_used: u32, extra: usize) -> Vec<u8> {
        let mut dib = vec![0u8; (bi_size as usize) + extra];
        dib[0..4].copy_from_slice(&bi_size.to_le_bytes());
        dib[14..16].copy_from_slice(&bpp.to_le_bytes());
        dib[16..20].copy_from_slice(&compression.to_le_bytes());
        dib[32..36].copy_from_slice(&clr_used.to_le_bytes());
        dib
    }

    #[test]
    fn builds_valid_bmp_for_32bit_and_24bit_dibs() {
        let dib32 = make_dib(40, 32, 0, 0, 16);
        let bmp32 = build_bmp_from_dib(&dib32).expect("32-bit DIB should build");
        assert_eq!(&bmp32[0..2], b"BM");
        assert_eq!(u32::from_le_bytes(bmp32[2..6].try_into().unwrap()), 70);
        assert_eq!(u32::from_le_bytes(bmp32[10..14].try_into().unwrap()), 54);
        assert_eq!(&bmp32[14..], &dib32[..]);

        let dib32_bf = make_dib(40, 32, BI_BITFIELDS, 0, 12 + 16);
        let bmp32_bf = build_bmp_from_dib(&dib32_bf).expect("32-bit bitfields DIB should build");
        assert_eq!(u32::from_le_bytes(bmp32_bf[10..14].try_into().unwrap()), 66);

        let dib24 = make_dib(40, 24, 0, 0, 12);
        let bmp24 = build_bmp_from_dib(&dib24).expect("24-bit DIB should build");
        assert_eq!(u32::from_le_bytes(bmp24[2..6].try_into().unwrap()), 66);
        assert_eq!(u32::from_le_bytes(bmp24[10..14].try_into().unwrap()), 54);
    }

    #[test]
    fn rejects_malformed_or_truncated_dibs() {
        assert!(build_bmp_from_dib(&[]).is_none());
        assert!(build_bmp_from_dib(&[0u8; 39]).is_none());
        assert!(build_bmp_from_dib(&make_dib(40, 0, 0, 0, 16)).is_none());
        assert!(build_bmp_from_dib(&make_dib(40, 32, BI_BITFIELDS, 0, 4)).is_none());

        let mut bad_size = make_dib(40, 32, 0, 0, 16);
        bad_size[0..4].copy_from_slice(&128u32.to_le_bytes());
        assert!(build_bmp_from_dib(&bad_size).is_none());
    }
}
