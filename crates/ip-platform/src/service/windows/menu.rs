//! The menu of the icon.

use std::ptr;

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, HMENU, MF_SEPARATOR, MF_STRING,
    PostMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenu, WM_NULL,
};

use crate::{MENU, MenuEntry};

fn append(menu: HMENU, entry: &MenuEntry) {
    let (flags, id, text) = match entry {
        MenuEntry::Item(command, label) => {
            let text: Vec<u16> = label.encode_utf16().chain([0]).collect();
            (MF_STRING, command.id() as usize, text)
        }
        MenuEntry::Separator => (MF_SEPARATOR, 0, vec![0]),
    };
    // SAFETY: a menu of this thread and a NUL terminated text, which is copied.
    unsafe { AppendMenuW(menu, flags, id, text.as_ptr()) };
}

/// Shows the menu at the pointer and gives the number chosen, if any. It returns when
/// the menu closes; messages are handled meanwhile.
pub(super) fn choose(window: HWND) -> Option<u32> {
    // SAFETY: makes an empty menu.
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return None;
    }
    for entry in &MENU {
        append(menu, entry);
    }
    let mut at = POINT::default();
    let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
    // SAFETY: `at` receives the pointer; the window and the menu are of this thread.
    // The window comes to the front first, and gets a message after, as Windows asks for
    // the menu to close when the user clicks elsewhere.
    let chosen = unsafe {
        GetCursorPos(&mut at);
        SetForegroundWindow(window);
        let chosen = TrackPopupMenu(menu, flags, at.x, at.y, 0, window, ptr::null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        chosen
    };
    u32::try_from(chosen).ok().filter(|&id| id != 0)
}
