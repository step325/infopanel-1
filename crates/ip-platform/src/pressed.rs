//! A press as a message of Windows tells it: the virtual-key code and what was held with
//! it. `egui` cannot say either: the interface asks them to whoever runs the event loop.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use ip_model::Modifiers;

#[cfg(windows)]
pub use windows::{held_system_chord, pressed_from_message};

const WM_KEYDOWN: u32 = 0x0100;
const WM_SYSKEYDOWN: u32 = 0x0104;
/// Bit 30 of `lParam`: it was already down.
const WAS_DOWN: isize = 1 << 30;
const VK_SHIFT: u8 = 0x10;
const VK_CONTROL: u8 = 0x11;
const VK_MENU: u8 = 0x12;
const VK_LWIN: u8 = 0x5B;
const VK_RWIN: u8 = 0x5C;
const VK_SPACE: u8 = 0x20;
const VK_F4: u8 = 0x73;
const VK_F10: u8 = 0x79;
/// The codes of the modifiers, either side or one of the two.
const MODIFIERS: [u8; 11] = [
    VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5,
];

/// A key pressed, never a modifier, with what was held at that moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PressedKey {
    /// The virtual-key code (`wParam` of `WM_KEYDOWN` and `WM_SYSKEYDOWN`).
    pub code: u8,
    /// Ctrl, Alt, Shift and the Windows key.
    pub modifiers: Modifiers,
}

/// The key down that a message tells, new or repeated, unless it is a modifier.
fn key_down(message: u32, wparam: usize, held: impl Fn(u8) -> bool) -> Option<PressedKey> {
    if !matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN) {
        return None;
    }
    let code = u8::try_from(wparam).ok()?;
    if code == 0 || MODIFIERS.contains(&code) {
        return None;
    }
    let modifiers = Modifiers {
        alt: held(VK_MENU),
        control: held(VK_CONTROL),
        shift: held(VK_SHIFT),
        windows: held(VK_LWIN) || held(VK_RWIN),
    };
    Some(PressedKey { code, modifiers })
}

/// The press a message of Windows tells, if it is one: `held` says whether the key of a
/// virtual-key code is down. An automatic repeat is no press, and neither is a modifier
/// by itself.
pub fn pressed_of(
    message: u32,
    wparam: usize,
    lparam: isize,
    held: impl Fn(u8) -> bool,
) -> Option<PressedKey> {
    if lparam & WAS_DOWN != 0 {
        return None;
    }
    key_down(message, wparam, held)
}

/// Whether Windows acts on this press by itself (closes the window, opens its menu)
/// unless the message is kept from it: F4 and Space with Alt, whatever else is held, and
/// F10 alone or with Shift.
pub fn is_system_chord(press: PressedKey) -> bool {
    let held = press.modifiers;
    match press.code {
        VK_F4 | VK_SPACE => held.alt,
        VK_F10 => !held.alt && !held.control && !held.windows,
        _ => false,
    }
}

/// Whether a message is a key down of a chord of [`is_system_chord`]: to be kept from
/// Windows, which would act on each of them. An automatic repeat counts, so `lParam`,
/// which tells it apart, is not asked.
pub fn system_chord_of(message: u32, wparam: usize, held: impl Fn(u8) -> bool) -> bool {
    key_down(message, wparam, held).is_some_and(is_system_chord)
}

#[cfg(test)]
mod tests;
