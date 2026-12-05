pub const APP_NAME: &str = "Copse";

pub mod clipboard;
pub mod commands;
pub mod db;
pub mod images;
pub mod logging;
pub mod ocr;
pub mod paste;
pub mod search;
pub mod settings;
pub mod transforms;
pub mod updater;
pub mod windows;

use tauri::{
    Emitter, Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

pub struct TrayState {
    pub tray: tauri::tray::TrayIcon,
    pub pause_item: MenuItem<tauri::Wry>,
}

pub fn update_tray_paused(app: &tauri::AppHandle, paused: bool) {
    if let Some(state) = app.try_state::<TrayState>() {
        let label = if paused {
            "Resume Capture"
        } else {
            "Pause Capture"
        };
        let tip = if paused { "Copse (Paused)" } else { APP_NAME };
        let _ = state.pause_item.set_text(label);
        let _ = state.tray.set_tooltip(Some(tip));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let acrylic = app
                .try_state::<settings::SettingsStore>()
                .is_none_or(|s| s.get_bool("appearance.acrylic", true));
            let _ = windows::open_main_window(app, acrylic);
        }))
        .invoke_handler(tauri::generate_handler![
            commands::set_acrylic,
            commands::open_main_window,
            commands::list_items,
            commands::search,
            commands::paste_item,
            commands::transform_and_paste,
            commands::hide_popup,
            commands::toggle_pin,
            commands::reorder_pin,
            commands::trash_item,
            commands::restore_item,
            commands::delete_permanently,
            commands::empty_trash,
            commands::get_settings_schema,
            commands::get_settings,
            commands::set_setting,
            commands::reset_setting,
            commands::get_storage_stats,
            commands::quick_clear,
            commands::export_backup,
            commands::clear_all_history,
            commands::ocr_image,
            commands::check_for_updates,
            #[cfg(debug_assertions)]
            commands::seed_test_data,
        ])
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let Some(store) = app.try_state::<settings::SettingsStore>() else {
                        return;
                    };
                    let toggle_sc = store
                        .get_string("hotkeys.togglePopup", "Ctrl+Shift+V")
                        .parse::<Shortcut>()
                        .ok();
                    let main_sc = store
                        .get_string("hotkeys.openMain", "Ctrl+Shift+M")
                        .parse::<Shortcut>()
                        .ok();

                    if toggle_sc.as_ref() == Some(shortcut)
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
                    } else if main_sc.as_ref() == Some(shortcut) {
                        let acrylic = store.get_bool("appearance.acrylic", true);
                        let _ = windows::open_main_window(app, acrylic);
                    }
                })
                .build(),
        )
        .setup(|app| {
            let data_dir = db::app_data_dir().map_err(std::io::Error::other)?;
            let images_dir = data_dir.join("images");
            let _ = std::fs::create_dir_all(&images_dir);
            let _ = app
                .asset_protocol_scope()
                .allow_directory(&images_dir, true);
            let settings_store = settings::SettingsStore::load(data_dir.join("settings.json"));
            let acrylic_enabled = settings_store.get_bool("appearance.acrylic", true);
            app.manage(settings_store.clone());

            let paused = settings_store.get_bool("capture.paused", false);
            let open_item = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let pause_item = MenuItem::with_id(
                app,
                "pause",
                if paused {
                    "Resume Capture"
                } else {
                    "Pause Capture"
                },
                true,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &pause_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip(if paused { "Copse (Paused)" } else { APP_NAME })
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        let acrylic = app
                            .try_state::<settings::SettingsStore>()
                            .is_none_or(|s| s.get_bool("appearance.acrylic", true));
                        let _ = windows::open_main_window(app, acrylic);
                    }
                    "pause" => {
                        if let Some(store) = app.try_state::<settings::SettingsStore>() {
                            let next = !store.get_bool("capture.paused", false);
                            if let Ok(updated) =
                                store.set("capture.paused", serde_json::json!(next))
                            {
                                update_tray_paused(app, next);
                                let _ = app.emit("settings-changed", &updated);
                            }
                        }
                    }
                    "quit" => {
                        if let Some(store) = app.try_state::<settings::SettingsStore>()
                            && store.get_bool("privacy.clearOnExit", false)
                            && let Some(db) = app.try_state::<db::DbWriter>()
                            && let Ok(conn) = db.open_readonly()
                        {
                            let _ = db::queries::quick_clear(&conn, "purge_unpinned");
                        }
                        app.exit(0);
                    }
                    _ => {}
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            let tray = tray_builder.build(app)?;
            app.manage(TrayState { tray, pause_item });

            if let Some(popup) = app.get_webview_window("popup") {
                let _ = windows::apply_acrylic(&popup, acrylic_enabled);
                let popup_clone = popup.clone();
                popup.on_window_event(move |event| {
                    if let WindowEvent::Focused(false) = event {
                        let _ = popup_clone.hide();
                        std::thread::spawn(windows::trim_idle_working_set);
                    }
                });
            }

            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_secs(3));
                windows::trim_idle_working_set();
            });

            if settings_store.get_bool("general.startWithWindows", false) {
                use tauri_plugin_autostart::ManagerExt;
                let _ = app.autolaunch().enable();
            }

            for key in ["hotkeys.togglePopup", "hotkeys.openMain"] {
                let fallback = if key == "hotkeys.togglePopup" {
                    "Ctrl+Shift+V"
                } else {
                    "Ctrl+Shift+M"
                };
                if let Ok(sc) = settings_store.get_string(key, fallback).parse::<Shortcut>() {
                    let _ = app.global_shortcut().register(sc);
                }
            }

            let db_path = data_dir.join("copse.db");
            let db_writer = db::DbWriter::start(db_path).map_err(std::io::Error::other)?;
            app.manage(db_writer.clone());
            clipboard::listener::start_listener(db_writer, settings_store)
                .map_err(std::io::Error::other)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
