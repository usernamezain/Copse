use std::path::Path;

use image::{DynamicImage, ImageFormat};

pub fn save_thumbnail(img: &DynamicImage, thumb_path: &Path) -> Result<(), String> {
    let thumb = img.thumbnail(256, 256);
    thumb
        .save_with_format(thumb_path, ImageFormat::Png)
        .map_err(|e| format!("Failed to save thumbnail: {e}"))
}
