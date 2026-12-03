use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::clipboard::writers;
use crate::db::DbWriter;
use crate::db::queries::{self, Cursor, ListItemsResponse};
use crate::paste;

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
pub fn paste_item(
    app: AppHandle,
    db: State<'_, DbWriter>,
    id: i64,
    _plain_text: bool,
) -> Result<(), String> {
    let conn = db.open_readonly()?;
    let text = queries::get_item_text(&conn, id)
        .map_err(|e| format!("Failed to read item: {e}"))?
        .ok_or_else(|| "Item not found".to_string())?;

    writers::write_unicode_text(&text)?;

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
