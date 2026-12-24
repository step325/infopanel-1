//! Ctrl and Shift let go right after a click on the list, between the same two frames as
//! the release of the mouse. Nearest: `a_click_selects_ctrl_adds_and_shift_takes_the_range`
//! (`design_list.rs`), which gives every event its own frame and has no room left.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Modifiers};

#[test]
fn a_click_keeps_the_modifiers_held_when_it_arrived() {
    for (held, expected) in [
        (Modifiers::COMMAND, vec!["a", "c"]),
        (Modifiers::SHIFT, vec!["a", "b", "c"]),
    ] {
        let dir = TempDir::new();
        let items = ["a", "b", "c"].map(|name| text_at(name, 0, 0));
        let mut ui = design(&dir, items.into());
        click_row(&mut ui, "a", Modifiers::NONE);
        let [moved, press, release] = clicking(&ui, "c");
        frame(&mut ui, vec![moved, Event::ModifiersChanged(held)]);
        frame(&mut ui, vec![press, release]);
        same_frame(&mut ui, vec![Event::ModifiersChanged(Modifiers::NONE)]);
        assert_eq!(selected(&ui), expected, "{held:?}");
    }
}
