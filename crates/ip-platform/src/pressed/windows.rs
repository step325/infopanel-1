//! The state of the modifiers, as the thread of the window has it at the message.

use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState;

use super::{PressedKey, pressed_of, system_chord_of};

fn down(code: u8) -> bool {
    // SAFETY: `GetKeyState` takes no pointer and accepts any virtual-key code.
    let state = unsafe { GetKeyState(i32::from(code)) };
    state < 0
}

/// [`pressed_of`] with the modifiers of the system. To be called by the thread that
/// received the message, while it handles it.
pub fn pressed_from_message(message: u32, wparam: usize, lparam: isize) -> Option<PressedKey> {
    pressed_of(message, wparam, lparam, down)
}

/// [`system_chord_of`] with the modifiers of the system; same thread as
/// [`pressed_from_message`].
pub fn held_system_chord(message: u32, wparam: usize) -> bool {
    system_chord_of(message, wparam, down)
}
