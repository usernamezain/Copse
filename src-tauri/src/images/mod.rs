pub mod encode;
pub mod paths;
pub mod thumbnails;

pub struct SavedImage {
    pub hash: [u8; 32],
    pub image_path: String,
    pub thumb_path: String,
    pub width: i64,
    pub height: i64,
    pub byte_size: i64,
}
