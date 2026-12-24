//! `RegisterHotKey`.

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};

use super::{ROUTER, last_error};
use crate::{Hotkey, Refused};

/// Unregisters the hotkeys registered.
pub(super) fn unregister(window: HWND) {
    for id in ROUTER.with(|router| router.borrow_mut().take_registered()) {
        // SAFETY: a window of this thread.
        unsafe { UnregisterHotKey(window, id) };
    }
}

/// Registers `wanted` in the place of the hotkeys registered and gives those refused.
/// The numbers start from 1, as in the original.
pub(super) fn register(window: HWND, wanted: Vec<Hotkey>) -> Vec<Refused> {
    unregister(window);
    let mut refused = Vec::new();
    for (id, hotkey) in (1..).zip(wanted) {
        // SAFETY: a window of this thread.
        let done = unsafe { RegisterHotKey(window, id, hotkey.modifiers, hotkey.virtual_key) != 0 };
        if done {
            ROUTER.with(|router| router.borrow_mut().register(id, hotkey.action));
        } else {
            let code = last_error().raw_os_error().unwrap_or(0).unsigned_abs();
            refused.push(Refused { hotkey, code });
        }
    }
    refused
}
