use std::sync::atomic::{AtomicU32, Ordering};

pub static LAST_OWN_SEQ: AtomicU32 = AtomicU32::new(0);

#[cfg(target_os = "windows")]
pub fn start_listener(
    db: crate::db::DbWriter,
    settings: crate::settings::SettingsStore,
) -> Result<(), String> {
    use std::cell::RefCell;
    use std::thread;

    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::DataExchange::{
        AddClipboardFormatListener, GetClipboardSequenceNumber, RemoveClipboardFormatListener,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
        RegisterClassW, TranslateMessage, WM_CLIPBOARDUPDATE, WM_DESTROY, WNDCLASSW,
    };
    use windows::core::w;

    use super::readers::win32;

    thread_local! {
        static DB_WRITER: RefCell<Option<crate::db::DbWriter>> = const { RefCell::new(None) };
        static SETTINGS: RefCell<Option<crate::settings::SettingsStore>> = const { RefCell::new(None) };
    }

    fn is_paused() -> bool {
        SETTINGS.with(|cell| {
            cell.borrow()
                .as_ref()
                .is_some_and(|s| s.get_bool("capture.paused", false))
        })
    }

    fn is_ignored_app(app: Option<&str>) -> bool {
        let Some(name) = app else {
            return false;
        };
        SETTINGS.with(|cell| {
            let guard = cell.borrow();
            let Some(s) = guard.as_ref() else {
                return false;
            };
            let list = s.get_string("capture.ignoredApps", "");
            list.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .any(|ignored| ignored.eq_ignore_ascii_case(name))
        })
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_CLIPBOARDUPDATE {
            if is_paused() {
                crate::logging::log_event("clipboard", "paused=true");
                return LRESULT(0);
            }

            let seq = unsafe { GetClipboardSequenceNumber() };
            if seq != 0 && seq == LAST_OWN_SEQ.load(Ordering::Relaxed) {
                return LRESULT(0);
            }

            if win32::open_clipboard_with_retry(hwnd) {
                let start = std::time::Instant::now();
                let source_app = win32::source_app_name();
                if is_ignored_app(source_app.as_deref()) {
                    crate::logging::log_event("clipboard", "ignored_app=true");
                } else if win32::should_exclude_from_history() {
                    crate::logging::log_event("clipboard", "excluded=true");
                } else if let Some(paths) = win32::read_files() {
                    let count = paths.len();
                    DB_WRITER.with(|cell| {
                        if let Some(db) = cell.borrow().as_ref() {
                            db.upsert_files(paths, source_app);
                        }
                    });
                    let elapsed_ms = start.elapsed().as_millis();
                    crate::logging::log_event(
                        "clipboard",
                        &format!("fmt=CF_HDROP count={count} dur_ms={elapsed_ms}"),
                    );
                } else if let Some(text) = win32::read_unicode_text() {
                    let byte_len = text.len();
                    if let Some(html) = win32::read_html_format() {
                        let html_len = html.len();
                        DB_WRITER.with(|cell| {
                            if let Some(db) = cell.borrow().as_ref() {
                                db.upsert_html(html, text, source_app);
                            }
                        });
                        let elapsed_ms = start.elapsed().as_millis();
                        crate::logging::log_event(
                            "clipboard",
                            &format!("fmt=HTML bytes={html_len} dur_ms={elapsed_ms}"),
                        );
                    } else {
                        DB_WRITER.with(|cell| {
                            if let Some(db) = cell.borrow().as_ref() {
                                db.upsert_text(text, source_app);
                            }
                        });
                        let elapsed_ms = start.elapsed().as_millis();
                        crate::logging::log_event(
                            "clipboard",
                            &format!("fmt=CF_UNICODETEXT bytes={byte_len} dur_ms={elapsed_ms}"),
                        );
                    }
                } else if let Some(img) = win32::read_image() {
                    if let Ok(data_dir) = crate::db::app_data_dir() {
                        let res = match img {
                            win32::ClipboardImage::Png(bytes) => {
                                crate::images::encode::save_raw_png(&data_dir, &bytes)
                            }
                            win32::ClipboardImage::Dib(bytes) => {
                                crate::images::encode::dib_to_dynamic_image(&bytes).and_then(
                                    |dyn_img| {
                                        crate::images::encode::save_dynamic_image(
                                            &data_dir, &dyn_img,
                                        )
                                    },
                                )
                            }
                        };
                        if let Ok(saved) = res {
                            let bytes = saved.byte_size;
                            DB_WRITER.with(|cell| {
                                if let Some(db) = cell.borrow().as_ref() {
                                    db.upsert_image(saved, source_app);
                                }
                            });
                            let elapsed_ms = start.elapsed().as_millis();
                            crate::logging::log_event(
                                "clipboard",
                                &format!("fmt=IMAGE bytes={bytes} dur_ms={elapsed_ms}"),
                            );
                        }
                    }
                }
                win32::close_clipboard();
            } else {
                crate::logging::log_event("clipboard", "open_clipboard_retry_exhausted");
            }
            return LRESULT(0);
        }

        if msg == WM_DESTROY {
            let _ = unsafe { RemoveClipboardFormatListener(hwnd) };
            return LRESULT(0);
        }

        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    thread::Builder::new()
        .name("copse-clipboard-listener".to_string())
        .spawn(move || {
            DB_WRITER.with(|cell| {
                *cell.borrow_mut() = Some(db);
            });
            SETTINGS.with(|cell| {
                *cell.borrow_mut() = Some(settings);
            });

            let class_name = w!("CopseClipboardListener");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                lpszClassName: class_name,
                ..Default::default()
            };

            unsafe {
                RegisterClassW(&wc);
                let hwnd = CreateWindowExW(
                    Default::default(),
                    class_name,
                    w!("CopseClipboardListener"),
                    Default::default(),
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    None,
                    None,
                    None,
                );

                if let Ok(hwnd) = hwnd {
                    let _ = AddClipboardFormatListener(hwnd);
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).into() {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
            }
        })
        .map_err(|e| format!("Failed to spawn clipboard listener thread: {e}"))?;

    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn start_listener(
    _db: crate::db::DbWriter,
    _settings: crate::settings::SettingsStore,
) -> Result<(), String> {
    Ok(())
}
