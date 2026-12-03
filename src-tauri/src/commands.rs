use tauri::WebviewWindow;

#[tauri::command]
pub fn set_acrylic(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    crate::windows::apply_acrylic(&window, enabled)
}
