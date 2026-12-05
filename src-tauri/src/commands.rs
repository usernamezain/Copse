use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

use crate::clipboard::writers;
use crate::db::{
    self, DbWriter,
    queries::{self, Cursor, ListItemsResponse, StorageStats},
};
use crate::paste;
use crate::search::{self, SearchFilters};
use crate::settings::{SettingDef, SettingsStore, settings_schema};

#[tauri::command]
pub fn set_acrylic(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    crate::windows::apply_acrylic(&window, enabled)
}

#[tauri::command]
pub fn open_main_window(app: AppHandle, settings: State<'_, SettingsStore>) -> Result<(), String> {
    let acrylic = settings.get_bool("appearance.acrylic", true);
    crate::windows::open_main_window(&app, acrylic)
}

#[tauri::command]
pub fn list_items(
    db: State<'_, DbWriter>,
    tab: String,
    cursor: Option<Cursor>,
    limit: Option<usize>,
) -> Result<ListItemsResponse, String> {
    let conn = db.open_readonly()?;
    queries::list_items(&conn, &tab, cursor, limit.unwrap_or(15))
        .map_err(|e| format!("Failed to list items: {e}"))
}

#[tauri::command]
pub fn search(
    db: State<'_, DbWriter>,
    query: String,
    filters: Option<SearchFilters>,
    cursor: Option<Cursor>,
    limit: Option<usize>,
) -> Result<ListItemsResponse, String> {
    let conn = db.open_readonly()?;
    search::search_items(
        &conn,
        &query,
        &filters.unwrap_or_default(),
        cursor,
        limit.unwrap_or(15),
    )
    .map_err(|e| format!("Failed to search items: {e}"))
}

#[tauri::command]
pub fn paste_item(
    app: AppHandle,
    db: State<'_, DbWriter>,
    id: i64,
    plain_text: bool,
) -> Result<(), String> {
    let conn = db.open_readonly()?;
    let payload = queries::get_item_for_paste(&conn, id)
        .map_err(|e| format!("Failed to read item: {e}"))?
        .ok_or_else(|| "Item not found".to_string())?;

    match payload.kind.as_str() {
        "image" => {
            let path = payload
                .image_path
                .ok_or_else(|| "Image path missing".to_string())?;
            writers::write_image_from_path(&path)?;
        }
        "html" if !plain_text => {
            let html = payload
                .html_content
                .ok_or_else(|| "HTML content missing".to_string())?;
            let text = payload.text_content.unwrap_or_default();
            writers::write_html_and_text(&html, &text)?;
        }
        "files" => {
            let files_json = payload
                .files_json
                .ok_or_else(|| "Files JSON missing".to_string())?;
            let paths: Vec<String> = serde_json::from_str(&files_json)
                .map_err(|e| format!("Invalid files JSON: {e}"))?;
            writers::write_files(&paths)?;
        }
        _ => {
            let text = payload
                .text_content
                .ok_or_else(|| "Text content missing".to_string())?;
            writers::write_unicode_text(&text)?;
        }
    }

    if let Some(popup) = app.get_webview_window("popup") {
        let _ = popup.hide();
    }

    std::thread::spawn(|| {
        paste::restore_focus_and_paste();
    });

    Ok(())
}

#[tauri::command]
pub fn transform_and_paste(
    app: AppHandle,
    db: State<'_, DbWriter>,
    id: i64,
    mode: String,
    paste_now: bool,
) -> Result<String, String> {
    let conn = db.open_readonly()?;
    let payload = queries::get_item_for_paste(&conn, id)
        .map_err(|e| format!("Failed to read item: {e}"))?
        .ok_or_else(|| "Item not found".to_string())?;
    let text = payload
        .text_content
        .ok_or_else(|| "Item has no text content".to_string())?;
    let transformed = crate::transforms::apply_transform(&text, &mode)?;
    writers::write_unicode_text(&transformed)?;

    if paste_now {
        if let Some(popup) = app.get_webview_window("popup") {
            let _ = popup.hide();
            std::thread::spawn(crate::windows::trim_idle_working_set);
        }
        std::thread::spawn(|| {
            paste::restore_focus_and_paste();
        });
    }

    Ok(transformed)
}

#[tauri::command]
pub fn hide_popup(app: AppHandle) {
    if let Some(popup) = app.get_webview_window("popup") {
        let _ = popup.hide();
        std::thread::spawn(crate::windows::trim_idle_working_set);
    }
}

#[tauri::command]
pub fn toggle_pin(db: State<'_, DbWriter>, id: i64) -> Result<bool, String> {
    let conn = db.open_readonly()?;
    queries::toggle_pin(&conn, id).map_err(|e| format!("Failed to toggle pin: {e}"))
}

#[tauri::command]
pub fn reorder_pin(db: State<'_, DbWriter>, id: i64, new_order: i64) -> Result<(), String> {
    let conn = db.open_readonly()?;
    queries::reorder_pin(&conn, id, new_order).map_err(|e| format!("Failed to reorder pin: {e}"))
}

#[tauri::command]
pub fn trash_item(db: State<'_, DbWriter>, id: i64) -> Result<(), String> {
    let conn = db.open_readonly()?;
    queries::trash_item(&conn, id).map_err(|e| format!("Failed to trash item: {e}"))
}

#[tauri::command]
pub fn restore_item(db: State<'_, DbWriter>, id: i64) -> Result<(), String> {
    let conn = db.open_readonly()?;
    queries::restore_item(&conn, id).map_err(|e| format!("Failed to restore item: {e}"))
}

#[tauri::command]
pub fn delete_permanently(db: State<'_, DbWriter>, id: i64) -> Result<(), String> {
    let conn = db.open_readonly()?;
    queries::delete_permanently(&conn, id)
        .map_err(|e| format!("Failed to delete item permanently: {e}"))
}

#[tauri::command]
pub fn empty_trash(db: State<'_, DbWriter>) -> Result<usize, String> {
    let conn = db.open_readonly()?;
    queries::empty_trash(&conn).map_err(|e| format!("Failed to empty trash: {e}"))
}

#[tauri::command]
pub fn get_settings_schema() -> Vec<SettingDef> {
    settings_schema()
}

#[tauri::command]
pub fn get_settings(settings: State<'_, SettingsStore>) -> HashMap<String, Value> {
    settings.get_all()
}

fn apply_live_setting(
    app: &AppHandle,
    settings: &SettingsStore,
    key: &str,
    value: &Value,
    old_value: Option<Value>,
) -> Result<(), String> {
    if key == "general.startWithWindows"
        && let Some(enabled) = value.as_bool()
    {
        use tauri_plugin_autostart::ManagerExt;
        if enabled {
            app.autolaunch()
                .enable()
                .map_err(|e| format!("Failed to enable autostart: {e}"))?;
        } else {
            app.autolaunch()
                .disable()
                .map_err(|e| format!("Failed to disable autostart: {e}"))?;
        }
    }

    if key == "capture.paused"
        && let Some(paused) = value.as_bool()
    {
        crate::update_tray_paused(app, paused);
    }

    if key == "appearance.acrylic"
        && let Some(enabled) = value.as_bool()
    {
        for label in ["main", "popup"] {
            if let Some(win) = app.get_webview_window(label) {
                let _ = crate::windows::apply_acrylic(&win, enabled);
            }
        }
    }

    if key == "hotkeys.togglePopup" || key == "hotkeys.openMain" {
        let new_str = value
            .as_str()
            .ok_or_else(|| "Hotkey must be a string".to_string())?;
        let new_sc: Shortcut = new_str
            .parse()
            .map_err(|_| format!("Invalid shortcut format: {new_str}"))?;

        let other_key = if key == "hotkeys.togglePopup" {
            "hotkeys.openMain"
        } else {
            "hotkeys.togglePopup"
        };
        if let Ok(other_sc) = settings.get_string(other_key, "").parse::<Shortcut>()
            && other_sc == new_sc
        {
            return Err(format!("Shortcut {new_str} conflicts with {other_key}"));
        }

        if let Some(old_str) = old_value.and_then(|v| v.as_str().map(|s| s.to_string()))
            && let Ok(old_sc) = old_str.parse::<Shortcut>()
            && old_sc != new_sc
        {
            let _ = app.global_shortcut().unregister(old_sc);
        }

        app.global_shortcut()
            .register(new_sc)
            .map_err(|e| format!("Shortcut conflict or registration failed: {e}"))?;
    }

    Ok(())
}

#[tauri::command]
pub fn set_setting(
    app: AppHandle,
    settings: State<'_, SettingsStore>,
    key: String,
    value: Value,
) -> Result<HashMap<String, Value>, String> {
    let old_value = settings.get_value(&key);
    apply_live_setting(&app, &settings, &key, &value, old_value)?;
    let updated = settings.set(&key, value)?;
    let _ = app.emit("settings-changed", &updated);
    Ok(updated)
}

#[tauri::command]
pub fn reset_setting(
    app: AppHandle,
    settings: State<'_, SettingsStore>,
    key: String,
) -> Result<HashMap<String, Value>, String> {
    let old_value = settings.get_value(&key);
    let def = settings_schema()
        .into_iter()
        .find(|d| d.key == key)
        .ok_or_else(|| format!("Unknown setting: {key}"))?;
    apply_live_setting(&app, &settings, &key, &def.default, old_value)?;
    let updated = settings.reset(&key)?;
    let _ = app.emit("settings-changed", &updated);
    Ok(updated)
}

#[tauri::command]
pub fn get_storage_stats(
    db: State<'_, DbWriter>,
    settings: State<'_, SettingsStore>,
) -> Result<StorageStats, String> {
    let conn = db.open_readonly()?;
    let data_dir = db::app_data_dir()?;
    let _ = queries::enforce_storage_limits(&conn, &settings);
    queries::get_storage_stats(&conn, &data_dir, &settings)
        .map_err(|e| format!("Failed to get stats: {e}"))
}

#[tauri::command]
pub fn quick_clear(db: State<'_, DbWriter>, scope: String) -> Result<usize, String> {
    let conn = db.open_readonly()?;
    queries::quick_clear(&conn, &scope).map_err(|e| format!("Failed to quick clear: {e}"))
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst).map_err(|e| format!("Failed to create dir: {e}"))?;
    for entry in fs::read_dir(src)
        .map_err(|e| format!("Failed to read dir: {e}"))?
        .flatten()
    {
        let p = entry.path();
        let target = dst.join(entry.file_name());
        if p.is_dir() {
            copy_dir_recursive(&p, &target)?;
        } else {
            fs::copy(&p, &target).map_err(|e| format!("Failed to copy file: {e}"))?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn export_backup(db: State<'_, DbWriter>) -> Result<String, String> {
    let data_dir = db::app_data_dir()?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup_dir = data_dir.join("backups").join(format!("copse-backup-{ts}"));
    fs::create_dir_all(&backup_dir).map_err(|e| format!("Failed to create backup dir: {e}"))?;

    let conn = db.open_readonly()?;
    let dest_db = backup_dir.join("copse.db");
    conn.execute(
        "VACUUM INTO ?1",
        rusqlite::params![dest_db.to_string_lossy().as_ref()],
    )
    .map_err(|e| format!("Failed to export DB: {e}"))?;

    let settings_src = data_dir.join("settings.json");
    if settings_src.exists() {
        let _ = fs::copy(settings_src, backup_dir.join("settings.json"));
    }
    copy_dir_recursive(&data_dir.join("images"), &backup_dir.join("images"))?;

    Ok(backup_dir.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn clear_all_history(db: State<'_, DbWriter>) -> Result<usize, String> {
    let conn = db.open_readonly()?;
    let data_dir = db::app_data_dir()?;
    queries::clear_all_history(&conn, &data_dir)
        .map_err(|e| format!("Failed to clear history: {e}"))
}

#[tauri::command]
pub fn ocr_image(db: State<'_, DbWriter>, id: i64) -> Result<Option<String>, String> {
    let conn = db.open_readonly()?;
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT image_path, text_content FROM items WHERE id = ?1 AND kind = 'image'",
            rusqlite::params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();

    let Some((image_path, existing_text)) = row else {
        return Err("Image item not found".to_string());
    };

    if let Some(existing) = existing_text
        && !existing.trim().is_empty()
    {
        return Ok(Some(existing));
    }

    let Some(path) = image_path else {
        return Ok(None);
    };

    let extracted = crate::ocr::extract_text_from_png(std::path::Path::new(&path));
    if let Some(ref text) = extracted {
        let _ = conn.execute(
            "UPDATE items SET text_content = ?1 WHERE id = ?2",
            rusqlite::params![text, id],
        );
    }
    Ok(extracted)
}

#[tauri::command]
pub fn check_for_updates() -> Result<crate::updater::UpdateCheckResult, String> {
    crate::updater::check_for_updates()
}

#[cfg(debug_assertions)]
#[tauri::command]
pub fn seed_test_data(db: State<'_, DbWriter>) -> Result<String, String> {
    let mut conn = db.open_readonly()?;
    let tx = conn
        .transaction()
        .map_err(|e| format!("Failed to start tx: {e}"))?;
    {
        let mut stmt = tx
            .prepare(
                "INSERT OR IGNORE INTO items (kind, hash, text_content, byte_size, source_app, created_at, last_used_at, use_count)
                 VALUES ('text', ?1, ?2, ?3, 'seed.exe', ?4, ?4, 1)",
            )
            .map_err(|e| format!("Prepare failed: {e}"))?;
        for i in 0..100_000i64 {
            let text =
                format!("Seeded clipboard item number {i} with searchable keyword copsebench");
            let hash = blake3::hash(text.as_bytes());
            stmt.execute(rusqlite::params![
                hash.as_bytes().as_slice(),
                text,
                text.len() as i64,
                1_700_000_000_000i64 + i
            ])
            .map_err(|e| format!("Insert text failed: {e}"))?;
        }
        let mut img_stmt = tx
            .prepare(
                "INSERT OR IGNORE INTO items (kind, hash, image_path, thumb_path, width, height, byte_size, source_app, created_at, last_used_at, use_count)
                 VALUES ('image', ?1, ?2, ?3, 1920, 1080, 102400, 'seed.exe', ?4, ?4, 1)",
            )
            .map_err(|e| format!("Prepare img failed: {e}"))?;
        for i in 0..5_000i64 {
            let key = format!("seed-img-{i}");
            let hash = blake3::hash(key.as_bytes());
            img_stmt
                .execute(rusqlite::params![
                    hash.as_bytes().as_slice(),
                    format!("images/00/seed_{i}.png"),
                    format!("images/00/seed_{i}_thumb.png"),
                    1_700_000_200_000i64 + i
                ])
                .map_err(|e| format!("Insert img failed: {e}"))?;
        }
    }
    tx.commit().map_err(|e| format!("Commit failed: {e}"))?;
    Ok("Seeded 100,000 text items and 5,000 image items".to_string())
}
