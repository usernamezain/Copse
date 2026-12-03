use tauri::WebviewWindow;

pub mod main_window {}
pub mod popup {}
pub mod tray {}

pub fn apply_acrylic(window: &WebviewWindow, enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            window_vibrancy::apply_acrylic(window, None)
                .map_err(|e| format!("Failed to apply acrylic: {e}"))?;
        } else {
            window_vibrancy::clear_acrylic(window)
                .map_err(|e| format!("Failed to clear acrylic: {e}"))?;
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (window, enabled);

    Ok(())
}
