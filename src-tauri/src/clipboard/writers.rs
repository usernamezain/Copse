#[cfg(target_os = "windows")]
pub fn write_unicode_text(text: &str) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::Ordering;

    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard, SetClipboardData,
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
