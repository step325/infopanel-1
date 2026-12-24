//! The thread before its first window: DPI awareness, window classes, the controller.

use std::io;
use std::ptr;

use windows_sys::Win32::Foundation::{ERROR_CLASS_ALREADY_EXISTS, HINSTANCE, HWND};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, IDC_ARROW, LoadCursorW, RegisterClassW, WNDCLASSW, WNDPROC,
    WS_POPUP,
};
use windows_sys::core::{PCWSTR, w};

use super::procedure::{controller_procedure, overlay_procedure};
use crate::OverlayError;

/// The class of the overlay windows.
pub(super) const OVERLAY_CLASS: PCWSTR = w!("InfoPanelRsOverlay");

const CONTROLLER_CLASS: PCWSTR = w!("InfoPanelRsOverlayThread");

pub(super) fn failed(action: &'static str) -> OverlayError {
    OverlayError::System {
        action,
        source: io::Error::last_os_error(),
    }
}

pub(super) fn instance() -> HINSTANCE {
    // SAFETY: a null name asks for the module of the program.
    unsafe { GetModuleHandleW(ptr::null()) }
}

fn register(name: PCWSTR, procedure: WNDPROC) -> Result<(), OverlayError> {
    let class = WNDCLASSW {
        hInstance: instance(),
        lpszClassName: name,
        lpfnWndProc: procedure,
        // SAFETY: a cursor of the system, which is never freed.
        hCursor: unsafe { LoadCursorW(ptr::null_mut(), IDC_ARROW) },
        ..WNDCLASSW::default()
    };
    // SAFETY: the name is static and the procedure lives as long as the program.
    if unsafe { RegisterClassW(&class) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    // A second window thread of the same process finds the classes made.
    if error.raw_os_error() == Some(ERROR_CLASS_ALREADY_EXISTS as i32) {
        return Ok(());
    }
    Err(OverlayError::System {
        action: "register a window class",
        source: error,
    })
}

/// Prepares this thread and returns its controller: a window never shown, top level so
/// that it hears of the changes of the displays.
pub(super) fn prepare() -> Result<HWND, OverlayError> {
    // Sizes and positions are physical pixels, also when the program did not ask for it.
    // SAFETY: a constant of the system; no memory is touched.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    register(OVERLAY_CLASS, Some(overlay_procedure))?;
    register(CONTROLLER_CLASS, Some(controller_procedure))?;
    // SAFETY: the class is registered; no parent, menu or parameter is given.
    let controller = unsafe {
        CreateWindowExW(
            0,
            CONTROLLER_CLASS,
            ptr::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            instance(),
            ptr::null(),
        )
    };
    if controller.is_null() {
        return Err(failed("make the window of the overlay thread"));
    }
    Ok(controller)
}

pub(super) fn remove(controller: HWND) {
    // SAFETY: the window of this thread made by `prepare`.
    unsafe { DestroyWindow(controller) };
}
