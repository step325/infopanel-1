use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ip_platform::PressedKey;

use super::{HELD, Keyboard, Verdict};

fn press(code: u8) -> PressedKey {
    PressedKey {
        code,
        modifiers: Default::default(),
    }
}

#[test]
fn presses_wait_in_order_and_the_oldest_go_first() {
    let keyboard = Keyboard::default();
    assert_eq!(keyboard.take(), None);
    let count = u8::try_from(HELD + 2).unwrap_or(u8::MAX);
    for code in 0..count {
        assert_eq!(
            keyboard.message(Some(press(code)), false),
            Verdict::default()
        );
    }
    assert_eq!(keyboard.take(), Some(press(2)));
    let left = std::iter::from_fn(|| keyboard.take()).count();
    assert_eq!(left, HELD - 1);
}

/// The rule written on `ip_ui::run`: only a capture box keeps Alt+F4 from Windows, and
/// a repeat is kept without waking.
#[test]
fn a_system_chord_is_kept_only_while_a_box_listens() {
    let listening = Arc::new(AtomicBool::new(false));
    let keyboard = Keyboard::new(listening.clone());
    let passed = Verdict::default();
    assert_eq!(keyboard.message(Some(press(0x73)), true), passed);
    listening.store(true, Ordering::Relaxed);
    let new = keyboard.message(Some(press(0x73)), true);
    assert_eq!(
        new,
        Verdict {
            keep: true,
            wake: true
        }
    );
    let repeat = keyboard.message(None, true);
    assert_eq!(
        repeat,
        Verdict {
            keep: true,
            wake: false
        }
    );
    assert_eq!(keyboard.message(Some(press(0x41)), false), passed);
}

#[test]
fn a_request_to_quit_is_heard_once() {
    let keyboard = Keyboard::default();
    assert!(!keyboard.quit_asked());
    keyboard.ask_to_quit();
    assert!(keyboard.quit_asked());
    assert!(!keyboard.quit_asked());
}
