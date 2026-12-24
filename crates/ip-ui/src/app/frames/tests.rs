use std::sync::Arc;

use eframe::egui::{Color32, ColorImage, Context, Event, Key, Modifiers, PointerButton, Pos2};

use super::{Frames, slices};

fn stroke(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn button(pressed: bool) -> Event {
    Event::PointerButton {
        pos: Pos2::ZERO,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn text(text: &str) -> Event {
    Event::Text(text.to_owned())
}

#[test]
fn typing_and_an_event_that_closes_are_never_together() {
    let moved = Event::PointerMoved(Pos2::ZERO);
    let (tab, up) = (stroke(Key::Tab, true), stroke(Key::ArrowUp, true));
    let released = stroke(Key::ArrowUp, false);
    let erase = stroke(Key::Backspace, true);
    let enter = stroke(Key::Enter, true);
    let (page, escape) = (stroke(Key::PageUp, true), stroke(Key::Escape, true));
    let cases = [
        (vec![], vec![vec![]]),
        (vec![text("7"), text("8")], vec![vec![text("7"), text("8")]]),
        (
            vec![tab.clone(), text("9")],
            vec![vec![tab], vec![text("9")]],
        ),
        (
            vec![text("7"), up.clone(), released.clone()],
            vec![vec![text("7")], vec![up], vec![released]],
        ),
        (
            vec![erase.clone(), enter.clone()],
            vec![vec![erase], vec![enter]],
        ),
        (
            vec![moved.clone(), button(true), button(false)],
            vec![vec![moved, button(true)], vec![button(false)]],
        ),
        (
            vec![page.clone(), escape.clone()],
            vec![vec![page], vec![escape]],
        ),
    ];
    for (events, expected) in cases {
        assert_eq!(slices(events.clone()), expected, "{events:?}");
    }
}

#[test]
fn an_event_is_seen_with_the_modifiers_it_arrived_with() {
    let moved = Event::PointerMoved(Pos2::ZERO);
    let ctrl = Event::ModifiersChanged(Modifiers::CTRL);
    let none = Event::ModifiersChanged(Modifiers::NONE);
    let let_go = stroke(Key::ControlLeft, false);
    let tab = stroke(Key::Tab, true);
    let cases = [
        (
            vec![moved.clone(), ctrl.clone()],
            vec![vec![moved], vec![ctrl.clone()]],
        ),
        (
            vec![button(false), let_go.clone(), none.clone()],
            vec![vec![button(false)], vec![let_go, none.clone()]],
        ),
        (vec![tab.clone(), none.clone()], vec![vec![tab], vec![none]]),
        // Pressing a modifier types nothing: the press of the mouse goes with it.
        (
            vec![stroke(Key::ShiftLeft, true), ctrl.clone(), button(true)],
            vec![vec![stroke(Key::ShiftLeft, true), ctrl, button(true)]],
        ),
    ];
    for (events, expected) in cases {
        assert_eq!(slices(events.clone()), expected, "{events:?}");
    }
}

#[test]
fn a_stepping_button_held_down_stays_in_one_frame() {
    let (up, down) = (stroke(Key::ArrowUp, true), stroke(Key::ArrowDown, true));
    let (page, tab) = (stroke(Key::PageDown, true), stroke(Key::Tab, true));
    let cases = [
        (
            vec![up.clone(), up.clone(), down.clone()],
            vec![vec![up.clone(), up.clone()], vec![down]],
        ),
        (
            vec![text("7"), page.clone(), page.clone()],
            vec![vec![text("7")], vec![page.clone(), page]],
        ),
        (
            vec![tab.clone(), tab.clone()],
            vec![vec![tab.clone()], vec![tab]],
        ),
    ];
    for (events, expected) in cases {
        assert_eq!(slices(events.clone()), expected, "{events:?}");
    }
}

/// The box clicked takes the focus in a frame before the one of the press.
#[test]
fn a_press_after_the_mouse_button_waits_for_the_next_frame() {
    let (k, let_go) = (stroke(Key::K, true), stroke(Key::K, false));
    let paste = Event::Paste("x".to_owned());
    let black = ColorImage::filled([1, 1], Color32::BLACK);
    let picture = Event::PasteImage(Arc::new(black));
    let cases = [
        (
            vec![button(false), k.clone()],
            vec![vec![button(false)], vec![k.clone()]],
        ),
        (
            vec![button(true), k.clone()],
            vec![vec![button(true)], vec![k.clone()]],
        ),
        // `egui-winit` says these instead of the key.
        (
            vec![button(false), paste.clone()],
            vec![vec![button(false)], vec![paste]],
        ),
        (
            vec![button(false), picture.clone()],
            vec![vec![button(false)], vec![picture]],
        ),
        (
            vec![button(false), Event::Copy],
            vec![vec![button(false)], vec![Event::Copy]],
        ),
        (
            vec![button(false), let_go.clone()],
            vec![vec![button(false), let_go]],
        ),
        (vec![k.clone(), button(false)], vec![vec![k, button(false)]]),
    ];
    for (events, expected) in cases {
        assert_eq!(slices(events.clone()), expected, "{events:?}");
    }
}

#[test]
fn what_waits_goes_before_what_arrives_later() {
    let mut frames = Frames::default();
    let tab = stroke(Key::Tab, true);
    let mut events = vec![text("7"), tab.clone(), text("9")];
    frames.feed(&mut events);
    assert_eq!(events, [text("7")]);
    assert!(frames.drawn(&Context::default()));
    let mut events = vec![text("1")];
    frames.feed(&mut events);
    assert_eq!(events, [tab]);
    assert!(frames.drawn(&Context::default()));
    let mut events = Vec::new();
    frames.feed(&mut events);
    assert_eq!(events, [text("9"), text("1")]);
    assert!(!frames.drawn(&Context::default()));
}

/// A hidden window: `eframe` keeps the events not drawn and gives them again.
#[test]
fn events_given_again_keep_their_place() {
    let mut frames = Frames::default();
    let tab = stroke(Key::Tab, true);
    let mut events = vec![tab.clone(), text("9")];
    frames.feed(&mut events);
    events.push(text("1"));
    frames.feed(&mut events);
    assert_eq!(events, [tab]);
    assert!(frames.drawn(&Context::default()));
    let mut events = Vec::new();
    frames.feed(&mut events);
    assert_eq!(events, [text("9"), text("1")]);
}
