use ip_model::Modifiers;

use super::{PressedKey, is_system_chord, pressed_of, system_chord_of};
#[cfg(windows)]
use super::{held_system_chord, pressed_from_message};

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

/// Windows acts on Alt+F4 and Alt+Space whatever else is held, and on F10 with Shift too.
#[test]
fn the_chords_of_the_window_are_those_windows_acts_on() {
    let [alt, control, shift, windows] = [0, 1, 2, 3].map(|bit| 1_u8 << bit);
    let cases = [
        (0x73, alt, true),
        (0x73, alt | shift, true),
        (0x73, alt | control, true),
        (0x73, alt | windows, true),
        (0x73, 0, false),
        (0x73, control, false),
        (0x20, alt, true),
        (0x20, alt | shift, true),
        (0x20, alt | control, true),
        (0x20, control, false),
        (0x20, 0, false),
        (0x79, 0, true),
        (0x79, shift, true),
        (0x79, alt, false),
        (0x79, control, false),
        (0x79, shift | control, false),
        (0x79, windows, false),
        (0x41, alt, false),
    ];
    for (code, held, expected) in cases {
        let modifiers = Modifiers {
            alt: held & alt != 0,
            control: held & control != 0,
            shift: held & shift != 0,
            windows: held & windows != 0,
        };
        let press = PressedKey { code, modifiers };
        assert_eq!(is_system_chord(press), expected, "{press:?}");
    }
}

/// A repeat of Alt+F4 reaching Windows closes the window: it is kept from it too.
#[test]
fn a_repeat_of_a_system_chord_is_held_and_is_no_new_press() {
    let alt = |code: u8| code == 0x12;
    let cases = [
        (0x73, 0x2000_0001, true, true),
        (0x73, 0x6000_0001, false, true),
        (0x41, 0x2000_0001, true, false),
        (0x41, 0x6000_0001, false, false),
    ];
    for (code, lparam, new, kept) in cases {
        let told = pressed_of(SYSKEYDOWN, code, lparam, alt);
        assert_eq!(told.is_some(), new, "{code:#x} {lparam:#x}");
        let held = system_chord_of(SYSKEYDOWN, code, alt);
        assert_eq!(held, kept, "{code:#x} {lparam:#x}");
    }
    assert!(!system_chord_of(KEYUP, 0x73, alt));
}

#[cfg(windows)]
#[test]
fn a_message_is_read_with_the_modifiers_of_the_system() {
    assert_eq!(pressed_from_message(KEYUP, 0x41, 1), None);
    let told = pressed_from_message(KEYDOWN, 0x41, 1);
    assert_eq!(told.map(|press| press.code), Some(0x41));
}

#[cfg(windows)]
#[test]
fn a_repeated_message_of_a_system_chord_is_held() {
    // F10 alone needs nothing held.
    assert_eq!(pressed_from_message(SYSKEYDOWN, 0x79, 0x6000_0001), None);
    assert!(held_system_chord(SYSKEYDOWN, 0x79));
    assert!(!held_system_chord(KEYDOWN, 0x41));
}
