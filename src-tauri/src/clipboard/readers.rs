#[cfg(target_os = "windows")]
pub mod win32 {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::Path;
    use std::thread;
    use std::time::Duration;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, GetClipboardOwner, IsClipboardFormatAvailable,
        OpenClipboard, RegisterClipboardFormatW,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::core::{PWSTR, w};

    const CF_UNICODETEXT_FMT: u32 = 13;
    const CF_DIB_FMT: u32 = 8;
    const CF_HDROP_FMT: u32 = 15;
    const CF_DIBV5_FMT: u32 = 17;

    pub enum ClipboardImage {
        Png(Vec<u8>),
        Dib(Vec<u8>),
    }

    pub fn open_clipboard_with_retry(hwnd: HWND) -> bool {
        for attempt in 0..5 {
            if unsafe { OpenClipboard(hwnd) }.is_ok() {
                return true;
            }
            if attempt < 4 {
                thread::sleep(Duration::from_millis(20));
            }
        }
        false
    }

    pub fn should_exclude_from_history() -> bool {
        let exclude_fmt =
            unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
        if exclude_fmt != 0 && unsafe { IsClipboardFormatAvailable(exclude_fmt) }.is_ok() {
            return true;
        }

        let can_include_fmt =
            unsafe { RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")) };
        if can_include_fmt != 0
            && unsafe { IsClipboardFormatAvailable(can_include_fmt) }.is_ok()
            && let Ok(handle) = unsafe { GetClipboardData(can_include_fmt) }
        {
            let hglobal = HGLOBAL(handle.0);
            let ptr = unsafe { GlobalLock(hglobal) };
            if !ptr.is_null() {
                let size = unsafe { GlobalSize(hglobal) };
                let val = if size >= 4 {
                    unsafe { *(ptr as *const u32) }
                } else if size >= 1 {
                    unsafe { *(ptr as *const u8) as u32 }
                } else {
                    1
                };
                let _ = unsafe { GlobalUnlock(hglobal) };
                if val == 0 {
                    return true;
                }
            }
        }

        false
    }

    pub fn read_unicode_text() -> Option<String> {
        if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT_FMT) }.is_err() {
            return None;
        }

        let handle = unsafe { GetClipboardData(CF_UNICODETEXT_FMT) }.ok()?;
        let hglobal = HGLOBAL(handle.0);
        let ptr = unsafe { GlobalLock(hglobal) } as *const u16;
        if ptr.is_null() {
            return None;
        }

        let max_u16 = unsafe { GlobalSize(hglobal) } / 2;
        let slice = unsafe { std::slice::from_raw_parts(ptr, max_u16) };
        let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        let text = OsString::from_wide(&slice[..len])
            .to_string_lossy()
            .into_owned();

        let _ = unsafe { GlobalUnlock(hglobal) };

        if text.trim().is_empty() {
            None
        } else {
            Some(text)
        }
    }

    pub fn source_app_name() -> Option<String> {
        let owner = unsafe { GetClipboardOwner() }.ok()?;
        if owner.0.is_null() {
            return None;
        }

        let mut pid: u32 = 0;
        unsafe { GetWindowThreadProcessId(owner, Some(&mut pid)) };
        if pid == 0 {
            return None;
        }

        let process: HANDLE =
            unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let mut buf = vec![0u16; 512];
        let mut size = buf.len() as u32;
        let ok = unsafe {
            QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            )
        };
        let _ = unsafe { windows::Win32::Foundation::CloseHandle(process) };
        ok.ok()?;

        let path_str = OsString::from_wide(&buf[..size as usize])
            .to_string_lossy()
            .into_owned();
        Path::new(&path_str)
            .file_name()
            .and_then(|n| n.to_str())
            .map(|s| s.to_string())
    }

    pub fn read_html_format() -> Option<String> {
        let html_fmt = unsafe { RegisterClipboardFormatW(w!("HTML Format")) };
        if html_fmt == 0 || unsafe { IsClipboardFormatAvailable(html_fmt) }.is_err() {
            return None;
        }
        let bytes = read_hglobal_bytes(html_fmt)?;
        let len = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        let html = String::from_utf8_lossy(&bytes[..len]).into_owned();
        if html.trim().is_empty() {
            None
        } else {
            Some(html)
        }
    }

    pub fn read_files() -> Option<Vec<String>> {
        use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

        if unsafe { IsClipboardFormatAvailable(CF_HDROP_FMT) }.is_err() {
            return None;
        }
        let handle = unsafe { GetClipboardData(CF_HDROP_FMT) }.ok()?;
        let hdrop = HDROP(handle.0);
        let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
        if count == 0 {
            return None;
        }
        let mut paths = Vec::with_capacity(count as usize);
        for i in 0..count {
            let len = unsafe { DragQueryFileW(hdrop, i, None) };
            if len == 0 {
                continue;
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = unsafe { DragQueryFileW(hdrop, i, Some(&mut buf)) };
            if copied > 0 {
                let path = OsString::from_wide(&buf[..copied as usize])
                    .to_string_lossy()
                    .into_owned();
                paths.push(path);
            }
        }
        if paths.is_empty() { None } else { Some(paths) }
    }

    pub fn read_image() -> Option<ClipboardImage> {
        let png_fmt = unsafe { RegisterClipboardFormatW(w!("PNG")) };
        if png_fmt != 0
            && unsafe { IsClipboardFormatAvailable(png_fmt) }.is_ok()
            && let Some(bytes) = read_hglobal_bytes(png_fmt)
        {
            return Some(ClipboardImage::Png(bytes));
        }

        for fmt in [CF_DIBV5_FMT, CF_DIB_FMT] {
            if unsafe { IsClipboardFormatAvailable(fmt) }.is_ok()
                && let Some(bytes) = read_hglobal_bytes(fmt)
            {
                return Some(ClipboardImage::Dib(bytes));
            }
        }
        None
    }

    fn read_hglobal_bytes(fmt: u32) -> Option<Vec<u8>> {
        let handle = unsafe { GetClipboardData(fmt) }.ok()?;
        let hglobal = HGLOBAL(handle.0);
        let size = unsafe { GlobalSize(hglobal) };
        if size == 0 || size > crate::images::encode::MAX_IMAGE_BYTES {
            return None;
        }
        let ptr = unsafe { GlobalLock(hglobal) } as *const u8;
        if ptr.is_null() {
            return None;
        }
        let slice = unsafe { std::slice::from_raw_parts(ptr, size) };
        let vec = slice.to_vec();
        let _ = unsafe { GlobalUnlock(hglobal) };
        Some(vec)
    }

    pub fn close_clipboard() {
        let _ = unsafe { CloseClipboard() };
    }
}
