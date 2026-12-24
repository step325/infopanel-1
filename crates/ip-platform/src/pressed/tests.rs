use ip_model::Modifiers;

#[cfg(windows)]
use super::pressed_from_message;
use super::{PressedKey, is_system_chord, pressed_of};

const KEYDOWN: u32 = 0x0100;
const KEYUP: u32 = 0x0101;
const SYSKEYDOWN: u32 = 0x0104;
/// Bit 30 of `lParam`: it was already down.
const REPEATED: isize = 1 << 30;

fn none(_: u8) -> bool {
    false
}

#[test]
fn both_messages_of_a_press_give_the_code() {
    for message in [KEYDOWN, SYSKEYDOWN] {
        let expected = PressedKey {
            code: 0x6A,
            modifiers: Modifiers::default(),
        };
        assert_eq!(pressed_of(message, 0x6A, 1, none), Some(expected));
    }
    assert_eq!(pressed_of(KEYUP, 0x6A, 1, none), None);
}

#[test]
fn the_modifiers_are_those_held() {
    let cases: [(&[u8], [bool; 4]); 6] = [
        (&[0x11], [false, true, false, false]),
        (&[0x12], [true, false, false, false]),
        (&[0x10], [false, false, true, false]),
        (&[0x5B], [false, false, false, true]),
        (&[0x5C], [false, false, false, true]),
        // AltGr is a left Ctrl and a right Alt.
        (&[0x11, 0x12], [true, true, false, false]),
    ];
    for (down, [alt, control, shift, windows]) in cases {
        let told = pressed_of(KEYDOWN, 0x51, 1, |code| down.contains(&code));
        let expected = Modifiers {
            alt,
            control,
            shift,
            windows,
        };
        assert_eq!(told.map(|p| p.modifiers), Some(expected), "{down:x?}");
    }
}

#[test]
fn a_repeat_a_modifier_and_what_is_no_code_are_no_press() {
    assert_eq!(pressed_of(KEYDOWN, 0x41, REPEATED | 1, none), None);
    let modifiers = [0x10, 0x11, 0x12, 0x5B, 0x5C];
    for code in modifiers.into_iter().chain(0xA0..=0xA5).chain([0, 0x141]) {
        assert_eq!(pressed_of(KEYDOWN, code, 1, none), None, "{code:#x}");
    }
}

#[test]
fn only_alt_f4_alt_space_and_f10_are_chords_of_the_window() {
    let cases = [
        (0x73, [true, false, false, false], true),
        (0x20, [true, false, false, false], true),
        (0x79, [false, false, false, false], true),
        (0x73, [false, false, false, false], false),
        (0x73, [true, true, false, false], false),
        (0x20, [false, true, false, false], false),
        (0x79, [false, false, true, false], false),
        (0x41, [true, false, false, false], false),
    ];
    for (code, [alt, control, shift, windows], expected) in cases {
        let modifiers = Modifiers {
            alt,
            control,
            shift,
            windows,
        };
        let press = PressedKey { code, modifiers };
        assert_eq!(is_system_chord(press), expected, "{press:?}");
    }
}

#[cfg(windows)]
#[test]
fn a_message_is_read_with_the_modifiers_of_the_system() {
    assert_eq!(pressed_from_message(KEYUP, 0x41, 1), None);
    let told = pressed_from_message(KEYDOWN, 0x41, 1);
    assert_eq!(told.map(|press| press.code), Some(0x41));
}
