//! The ways a box is left without a click or Tab. Nearest: `leaving_a_box.rs`, where the
//! user leaves it.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, ViewportId};

fn typing(dir: &TempDir) -> Ui {
    let mut ui = design(dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    type_number(&mut ui, "Fixed Width", "90");
    ui
}

fn width(ui: &Ui) -> i32 {
    first_item(ui).style_mut().unwrap().width
}

/// One frame only: the next one would not be drawn by a minimized window.
#[test]
fn a_minimized_window_applies_what_is_typed() {
    let dir = TempDir::new();
    let mut ui = typing(&dir);
    let root = ui.input_mut().viewports.entry(ViewportId::ROOT);
    root.or_default().minimized = Some(true);
    ui.step();
    assert_eq!(width(&ui), 90);
}

/// In the very frame of the change, before the page that is left drops anything.
#[test]
fn a_page_changed_by_the_program_applies_what_is_typed_at_once() {
    let dir = TempDir::new();
    let mut ui = typing(&dir);
    ui.state_mut().state_mut().go_to(ip_ui::Page::Home);
    ui.step();
    assert_eq!(width(&ui), 90);
}

/// The program drops the selection: the box goes away while it has the keyboard.
#[test]
fn a_box_taken_off_the_screen_applies_what_is_typed() {
    let dir = TempDir::new();
    let mut ui = typing(&dir);
    let session = ui.state_mut().state_mut().sessions.get_mut(&guid(1));
    session.unwrap().clear_selection();
    ui.run();
    ui.run();
    assert_eq!(width(&ui), 90);
}
