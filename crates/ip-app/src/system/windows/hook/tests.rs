//! The hook given messages made here: no window is needed.
#![allow(clippy::unwrap_used)]

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, WM_CLOSE, WM_KEYDOWN, WM_PAINT};

use super::message_hook;
use crate::hook::Keyboard;

fn message(kind: u32, wparam: usize, lparam: isize) -> MSG {
    MSG {
        message: kind,
        wParam: wparam,
        lParam: lparam,
        ..MSG::default()
    }
}

#[test]
fn a_posted_close_asks_to_quit_and_a_press_is_queued() {
    let keyboard = Keyboard::new(Arc::new(AtomicBool::new(false)));
    let woken = Arc::new(AtomicU32::new(0));
    let count = woken.clone();
    let mut hook = message_hook(keyboard.clone(), move || {
        count.fetch_add(1, Ordering::SeqCst);
    });
    let mut give = |message: MSG| hook(std::ptr::from_ref(&message).cast::<c_void>());

    assert!(!give(message(WM_PAINT, 0, 0)));
    assert!(!keyboard.quit_asked());
    assert!(!give(message(WM_KEYDOWN, 0x41, 1)));
    assert_eq!(keyboard.take().unwrap().code, 0x41);
    // A repeat is no new press.
    assert!(!give(message(WM_KEYDOWN, 0x41, 0x4000_0001)));
    assert_eq!(keyboard.take(), None);
    assert_eq!(woken.load(Ordering::SeqCst), 0);
    assert!(give(message(WM_CLOSE, 0, 0)));
    assert!(keyboard.quit_asked());
    assert_eq!(woken.load(Ordering::SeqCst), 1);
    assert!(!hook(std::ptr::null()));
}
