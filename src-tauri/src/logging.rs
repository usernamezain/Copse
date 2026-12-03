use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_BYTES: u64 = 1024 * 1024;
const KEEP_FILES: usize = 3;

static LOG_LOCK: Mutex<()> = Mutex::new(());

fn log_path() -> Option<PathBuf> {
    crate::db::app_data_dir()
        .ok()
        .map(|d| d.join("logs").join("copse.log"))
}

fn rotate_if_needed(path: &PathBuf) {
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() >= MAX_LOG_BYTES {
            for i in (1..=KEEP_FILES).rev() {
                let src = if i == 1 {
                    path.clone()
                } else {
                    path.with_extension(format!("log.{}", i - 1))
                };
                let dst = path.with_extension(format!("log.{i}"));
                if dst.exists() {
                    let _ = fs::remove_file(&dst);
                }
                if src.exists() {
                    let _ = fs::rename(&src, &dst);
                }
            }
        }
    }
}

pub fn log_event(category: &str, message: &str) {
    let Some(path) = log_path() else {
        return;
    };
    let Ok(_guard) = LOG_LOCK.lock() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    rotate_if_needed(&path);

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "[{ts}] [{category}] {message}");
    }
}
