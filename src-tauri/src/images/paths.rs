use std::path::{Path, PathBuf};

pub fn image_paths(data_dir: &Path, hash_hex: &str) -> (PathBuf, PathBuf) {
    let prefix = &hash_hex[..2];
    let dir = data_dir.join("images").join(prefix);
    let orig = dir.join(format!("{hash_hex}.png"));
    let thumb = dir.join(format!("{hash_hex}_thumb.png"));
    (orig, thumb)
}
