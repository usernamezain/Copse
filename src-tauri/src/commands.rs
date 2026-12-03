use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::clipboard::writers;
use crate::db::DbWriter;
use crate::db::queries::{self, Cursor, ListItemsResponse};
use crate::paste;
use crate::search::{self, SearchFilters};

#[tauri::command]
pub fn set_acrylic(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    crate::windows::apply_acrylic(&window, enabled)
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
pub fn hide_popup(app: AppHandle) {
    if let Some(popup) = app.get_webview_window("popup") {
        let _ = popup.hide();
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
