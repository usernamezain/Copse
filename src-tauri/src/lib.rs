pub const APP_NAME: &str = "Copse";

pub mod clipboard;
pub mod commands;
pub mod db;
pub mod images;
pub mod logging;
pub mod paste;
pub mod search;
pub mod settings;
pub mod windows;

use tauri::{
    Emitter, Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![
            commands::set_acrylic,
            commands::list_items,
            commands::search,
            commands::paste_item,
            commands::hide_popup,
            commands::toggle_pin,
            commands::reorder_pin,
            commands::trash_item,
            commands::restore_item,
            commands::delete_permanently,
            commands::empty_trash,
        ])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let default_sc =
                            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyV);
                        if shortcut == &default_sc
                            && let Some(popup) = app.get_webview_window("popup")
                        {
                            if popup.is_visible().unwrap_or(false) {
                                let _ = popup.hide();
                            } else {
                                paste::capture_foreground_window();
                                let scale = popup.scale_factor().unwrap_or(1.0);
                                let w = (420.0 * scale) as i32;
                                let h = (560.0 * scale) as i32;
                                paste::position_near_cursor(&popup, w, h);
                                let _ = popup.show();
                                let _ = popup.set_focus();
                                let _ = popup.emit("popup-opened", ());
                            }
                        }
                    }
                })
                .build(),
        )
        .setup(|app| {
            let open_item = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip(APP_NAME)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            tray_builder.build(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let _ = windows::apply_acrylic(&window, true);
            }
            if let Some(popup) = app.get_webview_window("popup") {
                let _ = windows::apply_acrylic(&popup, true);
                let popup_clone = popup.clone();
                popup.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let _ = popup_clone.hide();
                    }
                });
            }

            let default_sc = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyV);
            let _ = app.global_shortcut().register(default_sc);

            let db_path = db::app_data_dir()
                .map_err(std::io::Error::other)?
                .join("copse.db");
            let db_writer = db::DbWriter::start(db_path).map_err(std::io::Error::other)?;
            app.manage(db_writer.clone());
            clipboard::listener::start_listener(db_writer).map_err(std::io::Error::other)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
