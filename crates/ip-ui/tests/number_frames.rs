//! Events that reach the window between two frames: what was typed stays in its field,
//! and before what follows it. Nearest: `an_arrow_applies_what_is_typed_first`
//! (`number_arrows.rs`), where every event has its own frame.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key};

/// The profile page with `77` typed in Width and not yet applied.
fn typed(dir: &TempDir) -> Ui {
    let mut ui = detail(state(dir, &["One"]), Fake::default());
    type_number(&mut ui, "Width", "77");
    ui
}

fn text(text: &str) -> Event {
    Event::Text(text.to_owned())
}

#[test]
fn what_follows_tab_is_typed_in_the_next_field() {
    let dir = TempDir::new();
    let mut ui = typed(&dir);
    let height = first(&ui).height;
    same_frame(&mut ui, vec![key_pressed(Key::Tab), text("9")]);
    ui.key_press(Key::Tab);
    ui.run();
    assert_eq!(first(&ui).width, 77);
    let typed: i32 = format!("{height}9").parse().unwrap();
    assert_eq!(first(&ui).height, typed.min(10_000));
}

#[test]
fn an_arrow_steps_what_was_typed_before_it() {
    let dir = TempDir::new();
    let mut ui = typed(&dir);
    same_frame(&mut ui, vec![text("7"), key_pressed(Key::ArrowUp)]);
    assert_eq!(first(&ui).width, 778);
}

/// The autorepeat of a held arrow, faster than the frames: it stops with the release.
#[test]
fn a_held_arrow_takes_no_frame_of_its_own() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "100");
    enter(&mut ui, "Width");
    for _ in 0..30 {
        let up = key_pressed(Key::ArrowUp);
        frame(&mut ui, vec![up.clone(), up]);
    }
    assert_eq!(first(&ui).width, 160);
}

#[test]
fn a_click_applies_what_was_typed_before_it() {
    for button in ["Topmost", "Close Panel", "Home", "New Profile"] {
        let dir = TempDir::new();
        let mut ui = typed(&dir);
        let mut events = vec![text("7")];
        events.extend(clicking(&ui, button));
        same_frame(&mut ui, events);
        assert_eq!(first(&ui).width, 777, "{button}");
        if button == "Topmost" {
            assert!(first(&ui).topmost, "the click itself is not lost");
        }
    }
}
