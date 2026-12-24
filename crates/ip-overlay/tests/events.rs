//! What only reaches the program: the other buttons, a lost capture, the keyboard.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Call, id, profile, rig};
use ip_overlay::{
    Button, Key, KeyEvent, Modifiers, OverlayEvent, Point, PointerAction, PointerEvent,
    PointerInput,
};

fn pointer(action: PointerAction, x: i32, y: i32) -> OverlayEvent {
    OverlayEvent::Pointer(PointerEvent {
        action,
        at: Point { x, y },
        modifiers: Modifiers::default(),
    })
}

#[test]
fn a_lost_capture_is_told_to_who_follows_the_pointer() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.pointer(PointerAction::Down(Button::Middle), 2070, 250, 0);
    rig.heard.take();
    rig.engine.capture_lost(id(1), Duration::ZERO);
    let lost = pointer(PointerAction::Lost, 50, 50);
    assert_eq!(rig.heard.take(), [lost]);
    // The system says it again when the program itself releases: nothing to tell.
    rig.engine.capture_lost(id(1), Duration::ZERO);
    assert_eq!(rig.heard.take(), []);
}

#[test]
fn the_other_buttons_and_the_hovering_pointer_only_reach_the_program() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.move_to(2070, 250, 0);
    rig.pointer(PointerAction::Down(Button::Middle), 2070, 250, 0);
    rig.pointer(PointerAction::Down(Button::Left), 2070, 250, 0);
    rig.pointer(PointerAction::Up(Button::Middle), 2070, 250, 0);
    rig.pointer(PointerAction::Up(Button::Left), 2070, 250, 0);
    assert_eq!(rig.calls(), [Call::Capture(id(1)), Call::Release]);
    let heard = rig.heard.take();
    let moved = |event: &OverlayEvent| matches!(event, OverlayEvent::Moved(_));
    assert!(!heard.iter().any(moved));
}

#[test]
fn what_the_keyboard_says_goes_to_the_program() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    let event = KeyEvent {
        key: Key::from_virtual(0x2E),
        pressed: false,
        modifiers: Modifiers::default(),
    };
    rig.engine.key(id(1), event);
    assert_eq!(event.key, Key::Delete);
    assert_eq!(rig.heard.take(), [OverlayEvent::Key(event)]);
    let arrows = [0x25, 0x26, 0x27, 0x28, 0x41].map(Key::from_virtual);
    let expected = [Key::Left, Key::Up, Key::Right, Key::Down, Key::Other(0x41)];
    assert_eq!(arrows, expected);
}

#[test]
fn only_the_left_modifiers_add_to_a_selection() {
    let right = Modifiers {
        right_shift: true,
        right_ctrl: true,
        ..Modifiers::default()
    };
    assert!(right.shift() && right.ctrl() && !right.extends());
    let left = Modifiers {
        left_ctrl: true,
        ..Modifiers::default()
    };
    assert!(left.extends() && left.ctrl() && !left.shift());
}

#[test]
fn a_press_on_another_window_ends_what_the_first_one_was_doing() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    let mut second = profile();
    second.guid = id(2);
    rig.open(&second);
    rig.pointer(PointerAction::Down(Button::Middle), 2070, 250, 0);
    rig.calls();
    rig.heard.take();
    let input = PointerInput {
        action: PointerAction::Down(Button::Middle),
        screen: Point { x: 2070, y: 250 },
        modifiers: Modifiers::default(),
    };
    rig.engine.pointer(id(2), input, Duration::ZERO);
    assert_eq!(rig.calls(), [Call::Capture(id(2))]);
    let lost = pointer(PointerAction::Lost, 50, 50);
    let pressed = pointer(PointerAction::Down(Button::Middle), 50, 50);
    assert_eq!(rig.heard.take(), [lost, pressed]);
}

/// The border is outside what the original sees of the mouse: neither the press nor what
/// follows of it arrives there.
#[test]
fn a_button_pressed_on_the_border_is_not_told_when_let_go_or_lost_either() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    for button in [Button::Middle, Button::Right] {
        rig.pointer(PointerAction::Down(button), 2022, 250, 0);
        rig.pointer(PointerAction::Up(button), 2022, 250, 0);
    }
    rig.pointer(PointerAction::Down(Button::Middle), 2022, 250, 0);
    rig.engine.capture_lost(id(1), Duration::ZERO);
    assert_eq!(rig.heard.take(), []);
}

/// A request from outside, as a `taskkill` without `/F`, ends the whole program: the
/// window thread only passes it on, its windows staying.
#[test]
fn a_request_to_close_from_outside_is_passed_on_and_closes_no_window() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.close_asked();
    assert_eq!(rig.heard.asked_to_close(), 1);
    assert!(rig.engine.is_open(id(1)));
}
