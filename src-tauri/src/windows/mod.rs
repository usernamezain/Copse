use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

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

pub fn open_main_window(app: &AppHandle, acrylic_enabled: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return Ok(());
    }

    let win = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Copse")
        .inner_size(960.0, 680.0)
        .min_inner_size(720.0, 520.0)
        .transparent(true)
        .build()
        .map_err(|e| format!("Failed to create main window: {e}"))?;

    let _ = apply_acrylic(&win, acrylic_enabled);
    let _ = win.set_focus();
    Ok(())
}
