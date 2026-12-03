#[cfg(target_os = "windows")]
pub fn write_unicode_text(text: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};

    use super::listener::LAST_OWN_SEQ;

    const CF_UNICODETEXT_FMT: u32 = 13;

    let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let byte_len = wide.len() * 2;

    if !super::readers::win32::open_clipboard_with_retry(HWND::default()) {
        return Err("Failed to open clipboard for writing".to_string());
    }

    let result = (|| {
        unsafe { EmptyClipboard() }.map_err(|e| format!("EmptyClipboard failed: {e}"))?;
        let hglobal: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE, byte_len) }
            .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
        let ptr = unsafe { GlobalLock(hglobal) } as *mut u16;
        if ptr.is_null() {
            return Err("GlobalLock failed".to_string());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            let _ = GlobalUnlock(hglobal);
            SetClipboardData(CF_UNICODETEXT_FMT, HANDLE(hglobal.0))
                .map_err(|e| format!("SetClipboardData failed: {e}"))?;
        }
        Ok(())
    })();

    unsafe {
        let _ = CloseClipboard();
        let seq = GetClipboardSequenceNumber();
        LAST_OWN_SEQ.store(seq, Ordering::Relaxed);
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn write_unicode_text(_text: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn write_image_from_path(path: &str) -> Result<(), String> {
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, RegisterClipboardFormatW,
        SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::core::w;

    use super::listener::LAST_OWN_SEQ;

    const CF_DIB_FMT: u32 = 8;

    let png_bytes =
        std::fs::read(path).map_err(|e| format!("Failed to read image from disk: {e}"))?;
    let dyn_img = image::load_from_memory_with_format(&png_bytes, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to decode PNG: {e}"))?;
    let dib_bytes = crate::images::encode::dynamic_image_to_dib(&dyn_img);

    if !super::readers::win32::open_clipboard_with_retry(HWND::default()) {
        return Err("Failed to open clipboard for writing image".to_string());
    }

    let alloc_and_set = |fmt: u32, data: &[u8]| -> Result<(), String> {
        let hglobal: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE, data.len()) }
            .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
        let ptr = unsafe { GlobalLock(hglobal) } as *mut u8;
        if ptr.is_null() {
            return Err("GlobalLock failed".to_string());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
            let _ = GlobalUnlock(hglobal);
            SetClipboardData(fmt, HANDLE(hglobal.0))
                .map_err(|e| format!("SetClipboardData failed: {e}"))?;
        }
        Ok(())
    };

    let result = (|| {
        unsafe { EmptyClipboard() }.map_err(|e| format!("EmptyClipboard failed: {e}"))?;
        alloc_and_set(CF_DIB_FMT, &dib_bytes)?;
        let png_fmt = unsafe { RegisterClipboardFormatW(w!("PNG")) };
        if png_fmt != 0 {
            let _ = alloc_and_set(png_fmt, &png_bytes);
        }
        Ok(())
    })();

    unsafe {
        let _ = CloseClipboard();
        let seq = GetClipboardSequenceNumber();
        LAST_OWN_SEQ.store(seq, Ordering::Relaxed);
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn write_image_from_path(_path: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn write_html_and_text(html: &str, text: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, RegisterClipboardFormatW,
        SetClipboardData,
    };
    use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
    use windows::core::w;

    use super::listener::LAST_OWN_SEQ;

    const CF_UNICODETEXT_FMT: u32 = 13;

    let wide: Vec<u16> = OsStr::new(text).encode_wide().chain(Some(0)).collect();
    let mut html_bytes = html.as_bytes().to_vec();
    html_bytes.push(0);

    if !super::readers::win32::open_clipboard_with_retry(HWND::default()) {
        return Err("Failed to open clipboard for writing HTML".to_string());
    }

    let result = (|| {
        unsafe { EmptyClipboard() }.map_err(|e| format!("EmptyClipboard failed: {e}"))?;

        let h_text: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2) }
            .map_err(|e| format!("GlobalAlloc text failed: {e}"))?;
        let p_text = unsafe { GlobalLock(h_text) } as *mut u16;
        if p_text.is_null() {
            return Err("GlobalLock text failed".to_string());
        }
        unsafe {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), p_text, wide.len());
            let _ = GlobalUnlock(h_text);
            SetClipboardData(CF_UNICODETEXT_FMT, HANDLE(h_text.0))
                .map_err(|e| format!("SetClipboardData text failed: {e}"))?;
        }

        let html_fmt = unsafe { RegisterClipboardFormatW(w!("HTML Format")) };
        if html_fmt != 0 {
            let h_html: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE, html_bytes.len()) }
                .map_err(|e| format!("GlobalAlloc html failed: {e}"))?;
            let p_html = unsafe { GlobalLock(h_html) } as *mut u8;
            if !p_html.is_null() {
                unsafe {
                    std::ptr::copy_nonoverlapping(html_bytes.as_ptr(), p_html, html_bytes.len());
                    let _ = GlobalUnlock(h_html);
                    let _ = SetClipboardData(html_fmt, HANDLE(h_html.0));
                }
            }
        }
        Ok(())
    })();

    unsafe {
        let _ = CloseClipboard();
        let seq = GetClipboardSequenceNumber();
        LAST_OWN_SEQ.store(seq, Ordering::Relaxed);
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn write_html_and_text(_html: &str, _text: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn write_files(paths: &[String]) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock,
    };
    use windows::Win32::UI::Shell::DROPFILES;

    use super::listener::LAST_OWN_SEQ;

    const CF_HDROP_FMT: u32 = 15;

    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        wide_list.extend(OsStr::new(p).encode_wide());
        wide_list.push(0);
    }
    wide_list.push(0); // double null terminator

    let header_size = std::mem::size_of::<DROPFILES>();
    let total_bytes = header_size + wide_list.len() * 2;

    if !super::readers::win32::open_clipboard_with_retry(HWND::default()) {
        return Err("Failed to open clipboard for writing files".to_string());
    }

    let result = (|| {
        unsafe { EmptyClipboard() }.map_err(|e| format!("EmptyClipboard failed: {e}"))?;
        let hglobal: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, total_bytes) }
            .map_err(|e| format!("GlobalAlloc failed: {e}"))?;
        let ptr = unsafe { GlobalLock(hglobal) } as *mut u8;
        if ptr.is_null() {
            return Err("GlobalLock failed".to_string());
        }
        unsafe {
            let df = ptr as *mut DROPFILES;
            (*df).pFiles = header_size as u32;
            (*df).fWide = true.into();
            let dst = ptr.add(header_size) as *mut u16;
            std::ptr::copy_nonoverlapping(wide_list.as_ptr(), dst, wide_list.len());
            let _ = GlobalUnlock(hglobal);
            SetClipboardData(CF_HDROP_FMT, HANDLE(hglobal.0))
                .map_err(|e| format!("SetClipboardData CF_HDROP failed: {e}"))?;
        }
        Ok(())
    })();

    unsafe {
        let _ = CloseClipboard();
        let seq = GetClipboardSequenceNumber();
        LAST_OWN_SEQ.store(seq, Ordering::Relaxed);
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn write_files(_paths: &[String]) -> Result<(), String> {
    Ok(())
}
