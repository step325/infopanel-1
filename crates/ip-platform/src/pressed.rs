//! A press as a message of Windows tells it: the virtual-key code and what was held with
//! it. `egui` cannot say either: the interface asks them to whoever runs the event loop.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use ip_model::Modifiers;

#[cfg(windows)]
pub use windows::pressed_from_message;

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

/// The press a message of Windows tells, if it is one: `held` says whether the key of a
/// virtual-key code is down. An automatic repeat is no press, and neither is a modifier
/// by itself.
pub fn pressed_of(
    message: u32,
    wparam: usize,
    lparam: isize,
    held: impl Fn(u8) -> bool,
) -> Option<PressedKey> {
    let down = matches!(message, WM_KEYDOWN | WM_SYSKEYDOWN);
    if !down || lparam & WAS_DOWN != 0 {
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

/// Whether the press is Alt+F4, Alt+Space or F10, with exactly these modifiers: Windows
/// acts on them by itself (closes the window, opens its menu) unless the message is kept
/// from it.
pub fn is_system_chord(press: PressedKey) -> bool {
    let held = press.modifiers;
    let alt = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    match press.code {
        VK_F4 | VK_SPACE => held == alt,
        VK_F10 => held == Modifiers::default(),
        _ => false,
    }
}

#[cfg(test)]
mod tests;
