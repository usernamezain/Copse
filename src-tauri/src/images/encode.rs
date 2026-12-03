use std::fs;
use std::path::Path;

use image::{DynamicImage, ImageFormat, RgbaImage};

use super::SavedImage;
use super::paths::image_paths;
use super::thumbnails::save_thumbnail;

pub const MAX_IMAGE_BYTES: usize = 25 * 1024 * 1024;

pub fn save_dynamic_image(data_dir: &Path, img: &DynamicImage) -> Result<SavedImage, String> {
    let rgba = img.to_rgba8();
    let hash = blake3::hash(rgba.as_raw());
    let hash_hex = hash.to_hex().to_string();
    let (orig_path, thumb_path) = image_paths(data_dir, &hash_hex);

    if let Some(parent) = orig_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create image dir: {e}"))?;
    }

    if !orig_path.exists() {
        img.save_with_format(&orig_path, ImageFormat::Png)
            .map_err(|e| format!("Failed to save PNG: {e}"))?;
    }
    if !thumb_path.exists() {
        save_thumbnail(img, &thumb_path)?;
    }

    let byte_size = fs::metadata(&orig_path)
        .map(|m| m.len() as i64)
        .unwrap_or(0);

    Ok(SavedImage {
        hash: *hash.as_bytes(),
        image_path: orig_path.to_string_lossy().into_owned(),
        thumb_path: thumb_path.to_string_lossy().into_owned(),
        width: rgba.width() as i64,
        height: rgba.height() as i64,
        byte_size,
    })
}

pub fn save_raw_png(data_dir: &Path, png_bytes: &[u8]) -> Result<SavedImage, String> {
    if png_bytes.len() > MAX_IMAGE_BYTES {
        return Err("Image exceeds 25 MB limit".to_string());
    }
    let img = image::load_from_memory_with_format(png_bytes, ImageFormat::Png)
        .map_err(|e| format!("Failed to decode PNG: {e}"))?;
    let rgba = img.to_rgba8();
    let hash = blake3::hash(rgba.as_raw());
    let hash_hex = hash.to_hex().to_string();
    let (orig_path, thumb_path) = image_paths(data_dir, &hash_hex);

    if let Some(parent) = orig_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create image dir: {e}"))?;
    }

    if !orig_path.exists() {
        fs::write(&orig_path, png_bytes).map_err(|e| format!("Failed to write PNG: {e}"))?;
    }
    if !thumb_path.exists() {
        save_thumbnail(&img, &thumb_path)?;
    }

    Ok(SavedImage {
        hash: *hash.as_bytes(),
        image_path: orig_path.to_string_lossy().into_owned(),
        thumb_path: thumb_path.to_string_lossy().into_owned(),
        width: rgba.width() as i64,
        height: rgba.height() as i64,
        byte_size: png_bytes.len() as i64,
    })
}

pub fn dib_to_dynamic_image(dib: &[u8]) -> Result<DynamicImage, String> {
    if dib.len() < 40 {
        return Err("DIB too small".to_string());
    }
    let header_size = u32::from_le_bytes([dib[0], dib[1], dib[2], dib[3]]) as usize;
    if header_size < 40 || dib.len() < header_size {
        return Err("Invalid DIB header".to_string());
    }

    let width = i32::from_le_bytes([dib[4], dib[5], dib[6], dib[7]]);
    let height_raw = i32::from_le_bytes([dib[8], dib[9], dib[10], dib[11]]);
    let bit_count = u16::from_le_bytes([dib[14], dib[15]]);
    let compression = u32::from_le_bytes([dib[16], dib[17], dib[18], dib[19]]);

    if width <= 0 || height_raw == 0 {
        return Err("Invalid DIB dimensions".to_string());
    }
    let top_down = height_raw < 0;
    let height = height_raw.unsigned_abs();
    let width_u = width as u32;

    // BI_RGB = 0, BI_BITFIELDS = 3
    let mask_offset = if compression == 3 && header_size == 40 {
        12
    } else {
        0
    };
    let pixel_offset = header_size + mask_offset;
    if dib.len() <= pixel_offset {
        return Err("DIB missing pixel data".to_string());
    }
    let pixels = &dib[pixel_offset..];

    let mut rgba = RgbaImage::new(width_u, height);
    match bit_count {
        32 => {
            let stride = (width_u as usize) * 4;
            if pixels.len() < stride * (height as usize) {
                return Err("Truncated 32-bit DIB".to_string());
            }
            for y in 0..height {
                let src_y = if top_down { y } else { height - 1 - y };
                let row = &pixels[(src_y as usize) * stride..((src_y as usize) + 1) * stride];
                for x in 0..width_u {
                    let i = (x as usize) * 4;
                    let b = row[i];
                    let g = row[i + 1];
                    let r = row[i + 2];
                    let a = row[i + 3];
                    rgba.put_pixel(x, y, image::Rgba([r, g, b, if a == 0 { 255 } else { a }]));
                }
            }
        }
        24 => {
            let stride = ((width_u as usize) * 3).div_ceil(4) * 4;
            if pixels.len() < stride * (height as usize) {
                return Err("Truncated 24-bit DIB".to_string());
            }
            for y in 0..height {
                let src_y = if top_down { y } else { height - 1 - y };
                let row = &pixels[(src_y as usize) * stride..((src_y as usize) + 1) * stride];
                for x in 0..width_u {
                    let i = (x as usize) * 3;
                    rgba.put_pixel(x, y, image::Rgba([row[i + 2], row[i + 1], row[i], 255]));
                }
            }
        }
        other => return Err(format!("Unsupported DIB bit_count: {other}")),
    }

    Ok(DynamicImage::ImageRgba8(rgba))
}

pub fn dynamic_image_to_dib(img: &DynamicImage) -> Vec<u8> {
    let rgba = img.to_rgba8();
    let w = rgba.width();
    let h = rgba.height();
    let image_size = (w * h * 4) as u32;
    let mut out = Vec::with_capacity(40 + image_size as usize);

    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes()); // bottom-up
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bpp
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&image_size.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    for y in (0..h).rev() {
        for x in 0..w {
            let p = rgba.get_pixel(x, y);
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dib_roundtrip_and_thumbnail_save() {
        let img = DynamicImage::ImageRgba8(RgbaImage::from_pixel(
            400,
            300,
            image::Rgba([10, 20, 30, 255]),
        ));
        let dib = dynamic_image_to_dib(&img);
        let decoded = dib_to_dynamic_image(&dib).expect("decode dib");
        assert_eq!(decoded.width(), 400);
        assert_eq!(decoded.height(), 300);

        let dir = std::env::temp_dir().join("copse_img_test");
        let _ = fs::remove_dir_all(&dir);
        let saved = save_dynamic_image(&dir, &decoded).expect("save");
        assert!(Path::new(&saved.image_path).exists());
        assert!(Path::new(&saved.thumb_path).exists());

        let thumb = image::open(&saved.thumb_path).expect("open thumb");
        assert!(thumb.width() <= 256 && thumb.height() <= 256);
        let _ = fs::remove_dir_all(&dir);
    }
}
