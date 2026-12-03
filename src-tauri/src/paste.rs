use std::sync::atomic::{AtomicIsize, Ordering};

static PREV_FOREGROUND_HWND: AtomicIsize = AtomicIsize::new(0);

#[cfg(target_os = "windows")]
pub fn capture_foreground_window() {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    let hwnd = unsafe { GetForegroundWindow() };
    PREV_FOREGROUND_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
}

#[cfg(not(target_os = "windows"))]
pub fn capture_foreground_window() {}

#[cfg(target_os = "windows")]
pub fn position_near_cursor(window: &tauri::WebviewWindow, width: i32, height: i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let mut pt = POINT::default();
    if unsafe { GetCursorPos(&mut pt) }.is_err() {
        return;
    }

    let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return;
    }

    let work = info.rcWork;
    let x = (pt.x + 12).clamp(work.left, (work.right - width).max(work.left));
    let y = (pt.y + 12).clamp(work.top, (work.bottom - height).max(work.top));

    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
}

#[cfg(not(target_os = "windows"))]
pub fn position_near_cursor(_window: &tauri::WebviewWindow, _width: i32, _height: i32) {}

#[cfg(target_os = "windows")]
pub fn restore_focus_and_paste() {
    use std::thread;
    use std::time::Duration;

    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY,
        VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RCONTROL, VK_RMENU,
        VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_V,
    };
    use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;

    let raw = PREV_FOREGROUND_HWND.load(Ordering::Relaxed);
    if raw != 0 {
        let hwnd = HWND(raw as *mut std::ffi::c_void);
        unsafe {
            let _ = SetForegroundWindow(hwnd);
        }
    }

    thread::sleep(Duration::from_millis(25));

    let key_up = |vk: VIRTUAL_KEY| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: KEYEVENTF_KEYUP,
                ..Default::default()
            },
        },
    };

    let key_down = |vk: VIRTUAL_KEY| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                ..Default::default()
            },
        },
    };

    // Release any held modifier keys, then send Ctrl+V
    let inputs = [
        key_up(VK_SHIFT),
        key_up(VK_LSHIFT),
        key_up(VK_RSHIFT),
        key_up(VK_CONTROL),
        key_up(VK_LCONTROL),
        key_up(VK_RCONTROL),
        key_up(VK_MENU),
        key_up(VK_LMENU),
        key_up(VK_RMENU),
        key_up(VK_LWIN),
        key_up(VK_RWIN),
        key_down(VK_CONTROL),
        key_down(VK_V),
        key_up(VK_V),
        key_up(VK_CONTROL),
    ];

    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn restore_focus_and_paste() {}
