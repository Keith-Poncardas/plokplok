//! Pure-Rust binary container encoders for Windows BMP, Windows ICO, and macOS ICNS assets.

use tiny_skia::Pixmap;

use super::BrandAssetError;

/// Encodes a `tiny_skia::Pixmap` as an uncompressed 24-bit `BI_RGB` bottom-up Windows BMP.
///
/// Alpha pixels are composited cleanly over solid black (`#000000`) when unpremultiplied.
/// NSIS wizard bitmaps strictly require 24-bit uncompressed bottom-up BMP format.
pub fn encode_bmp_24(pixmap: &Pixmap) -> Vec<u8> {
    let width = pixmap.width();
    let height = pixmap.height();
    let row_bytes = width * 3;
    let row_stride = (row_bytes + 3) & !3;
    let padding = (row_stride - row_bytes) as usize;
    let pixel_data_size = row_stride * height;
    let file_size = 14 + 40 + pixel_data_size;

    let mut out = Vec::with_capacity(file_size as usize);

    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());

    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB (uncompressed)
    out.extend_from_slice(&pixel_data_size.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes()); // 72 DPI horizontal
    out.extend_from_slice(&2835i32.to_le_bytes()); // 72 DPI vertical
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGR pixel rows with 4-byte alignment
    let pixels = pixmap.pixels();
    for y in (0..height).rev() {
        let row_start = (y * width) as usize;
        for x in 0..width as usize {
            let px = pixels[row_start + x];
            // Composite premultiplied pixel over solid black (#000000) for clean opaque 24-bit output.
            out.push(px.blue());
            out.push(px.green());
            out.push(px.red());
        }
        out.resize(out.len() + padding, 0);
    }

    out
}

/// Encodes a single square `Pixmap` as a 32-bit BGRA DIB payload (XOR + 1-bit AND mask) for ICO.
fn encode_ico_dib_32(pixmap: &Pixmap) -> Vec<u8> {
    let width = pixmap.width();
    let height = pixmap.height();
    let xor_size = width * height * 4;
    let and_row_stride = width.div_ceil(32) * 4;
    let and_size = and_row_stride * height;
    let image_size = xor_size + and_size;

    let mut out = Vec::with_capacity((40 + image_size) as usize);

    // BITMAPINFOHEADER (40 bytes) — biHeight is doubled for XOR + AND mask per ICO spec
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&((height * 2) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&image_size.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up unpremultiplied BGRA XOR mask
    let pixels = pixmap.pixels();
    for y in (0..height).rev() {
        let row_start = (y * width) as usize;
        for x in 0..width as usize {
            let c = pixels[row_start + x].demultiply();
            out.push(c.blue());
            out.push(c.green());
            out.push(c.red());
            out.push(c.alpha());
        }
    }

    // Bottom-up 1-bit AND transparency mask (1 = fully transparent, 0 = visible), padded to 4 bytes
    for y in (0..height).rev() {
        let row_start = (y * width) as usize;
        let mut row = vec![0u8; and_row_stride as usize];
        for x in 0..width {
            let alpha = pixels[row_start + x as usize].alpha();
            if alpha == 0 {
                let byte_idx = (x / 8) as usize;
                let bit_idx = 7 - (x % 8);
                row[byte_idx] |= 1u8 << bit_idx;
            }
        }
        out.extend_from_slice(&row);
    }

    out
}

/// Encodes a multi-resolution Windows `.ico` container.
///
/// Frames with `size <= 64` are encoded as 32-bit BGRA DIB + AND mask for maximum backward
/// compatibility (Windows 7/8.1 and NSIS). Frames with `size > 64` (`128`, `256`) are encoded as
/// PNG payloads.
pub fn encode_ico(frames: &[(u32, Pixmap)]) -> Result<Vec<u8>, BrandAssetError> {
    if frames.is_empty() {
        return Err(BrandAssetError::InvalidInput(
            "ICO requires at least one icon frame".to_owned(),
        ));
    }

    let mut payloads: Vec<(u32, Vec<u8>)> = Vec::with_capacity(frames.len());
    for (size, pixmap) in frames {
        if *size == 0 || *size > 256 {
            return Err(BrandAssetError::InvalidInput(format!(
                "ICO frame size {size} must be in 1..=256"
            )));
        }
        if pixmap.width() != *size || pixmap.height() != *size {
            return Err(BrandAssetError::InvalidInput(format!(
                "ICO frame expected {size}x{size}, got {}x{}",
                pixmap.width(),
                pixmap.height()
            )));
        }

        let payload = if *size <= 64 {
            encode_ico_dib_32(pixmap)
        } else {
            pixmap
                .encode_png()
                .map_err(|err| BrandAssetError::PngEncode(err.to_string()))?
        };
        payloads.push((*size, payload));
    }

    let count = u16::try_from(payloads.len())
        .map_err(|_| BrandAssetError::InvalidInput("too many ICO frames".to_owned()))?;
    let header_len = 6 + payloads.len() * 16;
    let total_payload: usize = payloads.iter().map(|(_, p)| p.len()).sum();

    let mut out = Vec::with_capacity(header_len + total_payload);

    // ICONDIR (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    out.extend_from_slice(&count.to_le_bytes());

    // ICONDIRENTRY table (16 bytes per frame)
    let mut offset = header_len as u32;
    for (size, payload) in &payloads {
        let dim_byte = if *size == 256 { 0u8 } else { *size as u8 };
        let payload_len = payload.len() as u32;
        out.push(dim_byte); // width
        out.push(dim_byte); // height
        out.push(0); // color palette count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // color planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        out.extend_from_slice(&payload_len.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += payload_len;
    }

    // Frame payloads
    for (_, payload) in payloads {
        out.extend_from_slice(&payload);
    }

    Ok(out)
}

/// Encodes a macOS `.icns` container from `(OSType, PNG bytes)` chunk records.
pub fn encode_icns(chunks: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let body_len: usize = chunks.iter().map(|(_, data)| 8 + data.len()).sum();
    let total_len = (8 + body_len) as u32;

    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(b"icns");
    out.extend_from_slice(&total_len.to_be_bytes());

    for (ostype, data) in chunks {
        let chunk_len = (8 + data.len()) as u32;
        out.extend_from_slice(ostype);
        out.extend_from_slice(&chunk_len.to_be_bytes());
        out.extend_from_slice(data);
    }

    out
}

#[cfg(test)]
mod tests {
    use tiny_skia::Color;

    use super::*;

    #[test]
    fn encode_bmp_24_produces_valid_bi_rgb_header_and_stride() {
        // 150px wide: 150 * 3 = 450 bytes -> padded to 452 bytes per row
        let mut pm = Pixmap::new(150, 57).expect("valid pixmap");
        pm.fill(Color::from_rgba8(0x14, 0x14, 0x16, 0xFF));

        let bytes = encode_bmp_24(&pm);
        assert_eq!(&bytes[0..2], b"BM");
        let file_size = u32::from_le_bytes([bytes[2], bytes[3], bytes[4], bytes[5]]);
        assert_eq!(file_size as usize, bytes.len());
        assert_eq!(bytes.len(), 54 + 452 * 57);
        let bit_count = u16::from_le_bytes([bytes[28], bytes[29]]);
        let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);
        assert_eq!(bit_count, 24);
        assert_eq!(compression, 0);
        // First pixel (bottom-left) is BGR = (0x16, 0x14, 0x14)
        assert_eq!(&bytes[54..57], &[0x16, 0x14, 0x14]);
    }

    #[test]
    fn encode_ico_encodes_dib_for_small_and_png_for_large() {
        let mut p16 = Pixmap::new(16, 16).expect("valid pixmap");
        p16.fill(Color::from_rgba8(0xF5, 0x9E, 0x0B, 0xFF));
        let mut p256 = Pixmap::new(256, 256).expect("valid pixmap");
        p256.fill(Color::from_rgba8(0x14, 0x14, 0x16, 0xFF));

        let ico = encode_ico(&[(16, p16), (256, p256)]).expect("valid ico");
        assert_eq!(u16::from_le_bytes([ico[0], ico[1]]), 0);
        assert_eq!(u16::from_le_bytes([ico[2], ico[3]]), 1);
        assert_eq!(u16::from_le_bytes([ico[4], ico[5]]), 2);

        // First entry: 16x16 DIB
        assert_eq!(ico[6], 16);
        assert_eq!(ico[7], 16);
        let off1 = u32::from_le_bytes([ico[18], ico[19], ico[20], ico[21]]) as usize;
        assert_eq!(
            u32::from_le_bytes([ico[off1], ico[off1 + 1], ico[off1 + 2], ico[off1 + 3]]),
            40
        );

        // Second entry: 256 encoded as 0, PNG payload
        assert_eq!(ico[22], 0);
        assert_eq!(ico[23], 0);
        let off2 = u32::from_le_bytes([ico[34], ico[35], ico[36], ico[37]]) as usize;
        assert_eq!(&ico[off2..off2 + 8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn encode_icns_writes_valid_magic_and_big_endian_lengths() {
        let fake_png = b"\x89PNG\r\n\x1a\nTEST".to_vec();
        let icns = encode_icns(&[(*b"icp4", fake_png.clone())]);
        assert_eq!(&icns[0..4], b"icns");
        let total = u32::from_be_bytes([icns[4], icns[5], icns[6], icns[7]]) as usize;
        assert_eq!(total, icns.len());
        assert_eq!(&icns[8..12], b"icp4");
        let chunk_len = u32::from_be_bytes([icns[12], icns[13], icns[14], icns[15]]) as usize;
        assert_eq!(chunk_len, 8 + fake_png.len());
        assert_eq!(&icns[16..], fake_png.as_slice());
    }
}
