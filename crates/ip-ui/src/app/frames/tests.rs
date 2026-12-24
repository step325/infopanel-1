use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2};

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
fn what_waits_goes_before_what_arrives_later() {
    let mut frames = Frames::default();
    let tab = stroke(Key::Tab, true);
    let mut events = vec![text("7"), tab.clone(), text("9")];
    frames.feed(&mut events);
    assert_eq!(events, [text("7")]);
    assert!(frames.drawn());
    let mut events = vec![text("1")];
    frames.feed(&mut events);
    assert_eq!(events, [tab]);
    assert!(frames.drawn());
    let mut events = Vec::new();
    frames.feed(&mut events);
    assert_eq!(events, [text("9"), text("1")]);
    assert!(!frames.drawn());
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
    assert!(frames.drawn());
    let mut events = Vec::new();
    frames.feed(&mut events);
    assert_eq!(events, [text("9"), text("1")]);
}
