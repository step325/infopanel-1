//! The hook on the messages of the event loop of the main window, the one window of
//! this thread: `winit` hands it every message taken from the queue, before the window.
//! Those a program posts there, unlike those the system sends, pass through it: a
//! `WM_CLOSE` among them is `taskkill` asking the program to end.

#[cfg(test)]
mod tests;

use std::ffi::c_void;

use ip_platform::{held_system_chord, pressed_from_message};
use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, WM_CLOSE};

use crate::hook::Keyboard;

/// What `with_msg_hook` of `winit` is given: `true` keeps the message from the window.
/// `wake` is called when the interface would not know otherwise.
pub(crate) fn message_hook(
    keyboard: Keyboard,
    wake: impl Fn() + 'static,
) -> impl FnMut(*const c_void) -> bool + 'static {
    move |pointer| {
        // SAFETY: `winit` gives a pointer to the `MSG` it has just read, which lives
        // for the whole call.
        let Some(message) = (unsafe { pointer.cast::<MSG>().as_ref() }) else {
            return false;
        };
        if message.message == WM_CLOSE {
            // Closing the program whole, saves included, in place of the window alone.
            keyboard.ask_to_quit();
            wake();
            return true;
        }
        let press = pressed_from_message(message.message, message.wParam, message.lParam);
        let system = held_system_chord(message.message, message.wParam);
        let verdict = keyboard.message(press, system);
        if verdict.wake {
            wake();
        }
        verdict.keep
    }
}
