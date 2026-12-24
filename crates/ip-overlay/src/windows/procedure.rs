//! The window procedures: they only note what happened.

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, HTCLIENT, SPI_SETWORKAREA, WM_APP, WM_CAPTURECHANGED, WM_CLOSE,
    WM_DISPLAYCHANGE, WM_DPICHANGED, WM_KEYDOWN, WM_KEYUP, WM_SETCURSOR, WM_SETTINGCHANGE,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
};

use super::input::{key, pointer, set_cursor};
use super::{Raw, post};

pub(super) unsafe extern "system" fn controller_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_APP => post(Raw::Commands),
        // Not handed to Windows, which would destroy the window and leave the thread
        // waiting for ever: the program ends, and with it the thread.
        WM_CLOSE => post(Raw::CloseAsked),
        WM_TIMER => post(Raw::Tick),
        WM_DISPLAYCHANGE => post(Raw::Monitors),
        // A taskbar moved or resized changes only the work area, which Windows does not
        // report as a change of the displays.
        WM_SETTINGCHANGE if wparam == SPI_SETWORKAREA as WPARAM => post(Raw::WorkArea),
        // SAFETY: the parameters are those received.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}

pub(super) unsafe extern "system" fn overlay_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(input) = pointer(message) {
        post(Raw::Pointer(window, input));
        return 0;
    }
    match message {
        WM_KEYDOWN | WM_KEYUP => post(Raw::Key(window, key(wparam, message == WM_KEYDOWN))),
        WM_SYSKEYDOWN | WM_SYSKEYUP => {
            post(Raw::Key(window, key(wparam, message == WM_SYSKEYDOWN)));
            // Alt+F4 closes the window, as in the original.
            // SAFETY: the parameters are those received.
            return unsafe { DefWindowProcW(window, message, wparam, lparam) };
        }
        WM_CAPTURECHANGED if lparam as HWND != window => post(Raw::CaptureLost(window)),
        WM_CLOSE => post(Raw::Close(window)),
        // The rectangle Windows suggests is not applied: a profile is in physical
        // pixels and keeps its size on every monitor.
        WM_DPICHANGED => {}
        WM_SETCURSOR if (lparam & 0xFFFF) as u32 == HTCLIENT => {
            set_cursor(window);
            return 1;
        }
        // SAFETY: the parameters are those received.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
    0
}
