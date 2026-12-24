//! The class of the hidden window, its creation and its removal.

use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, HWND};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DestroyWindow, MSGFLT_ALLOW, RegisterClassExW,
    RegisterWindowMessageW, UnregisterClassW, WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_POPUP,
};

use super::last_error;
use super::procedure::{ICON_MESSAGE, procedure};

/// `"infopanel-rs.system"`, NUL terminated.
fn class_name() -> Vec<u16> {
    "infopanel-rs.system\0".encode_utf16().collect()
}

pub(super) fn create() -> io::Result<HWND> {
    let name = class_name();
    // SAFETY: null asks for the module of the program.
    let instance = unsafe { GetModuleHandleW(ptr::null()) };
    let class = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(procedure),
        hInstance: instance,
        lpszClassName: name.as_ptr(),
        ..Default::default()
    };
    // SAFETY: the structure and the name it points to outlive the call.
    if unsafe { RegisterClassExW(&class) } == 0 {
        let error = last_error();
        if error.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS as i32) {
            return Err(error);
        }
    }
    let (none, menu) = (ptr::null_mut(), ptr::null_mut());
    // SAFETY: a registered class; the window is never shown.
    let window = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            name.as_ptr(),
            name.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            none,
            menu,
            instance,
            ptr::null(),
        )
    };
    if window.is_null() {
        return Err(last_error());
    }
    Ok(window)
}

/// Lets the messages of the shell through to a process with more rights than it, and
/// gives the number of the one sent when Explorer starts anew.
pub(super) fn watch_taskbar(window: HWND) -> u32 {
    let name: Vec<u16> = "TaskbarCreated\0".encode_utf16().collect();
    // SAFETY: a NUL terminated name.
    let created = unsafe { RegisterWindowMessageW(name.as_ptr()) };
    for message in [created, ICON_MESSAGE] {
        // SAFETY: a window of this thread; no structure is asked back.
        unsafe { ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, ptr::null_mut()) };
    }
    created
}

pub(super) fn destroy(window: HWND) {
    let name = class_name();
    // SAFETY: a window of this thread, and then its class.
    unsafe {
        DestroyWindow(window);
        UnregisterClassW(name.as_ptr(), GetModuleHandleW(ptr::null()));
    }
}
