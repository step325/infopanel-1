//! What the Design page shares with the editing on the overlay window, which the program
//! does: the selection, the step and the session. Nearest:
//! `a_window_minimized_or_hidden_listens_to_nothing` (hotkey_listening.rs), which holds no
//! profile, and `a_program_started_again_says_so_too` (design_restore.rs), whose session
//! is opened by the page.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Duration;

use common::*;
use eframe::egui::{Modifiers, ViewportId};

fn minimize(ui: &mut Ui) {
    let root = ui.input_mut().viewports.entry(ViewportId::ROOT);
    root.or_default().minimized = Some(true);
    ui.step();
}

#[test]
fn the_selection_is_dropped_when_the_window_is_minimized_and_not_again() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    minimize(&mut ui);
    assert!(selected(&ui).is_empty());
    // As a click on the overlay window while the main one stays minimized.
    let id = session(&ui).nodes()[0].id();
    let state = ui.state_mut().state_mut();
    state.sessions.get_mut(&guid(1)).unwrap().select(id);
    ui.step();
    ui.step();
    assert_eq!(selected(&ui), ["a"]);
}

#[test]
fn the_step_of_the_move_buttons_is_that_of_the_state() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    assert_eq!(ui.state().state().move_step.pixels(), 5);
    click(&mut ui, "5 px");
    assert_eq!(ui.state().state().move_step.pixels(), 10);
}

#[test]
fn a_session_opened_for_the_overlay_leaves_the_copy_for_the_page_to_ask_about() {
    let dir = TempDir::new();
    let mut state = design_state(&dir, vec![text_at("file", 0, 0)]);
    state.settings.editor.autosave_enabled = true;
    state.settings.editor.autosave_idle_seconds = 1;
    let copy = leave_a_copy(&state, "old");
    let left = std::fs::read(&copy).unwrap();
    state.open_for_overlay(guid(1)).unwrap();
    let session = state.sessions.get_mut(&guid(1)).unwrap();
    let id = session.nodes()[0].id();
    session.select(id);
    session.delete_selected();
    let mut ui = harness(state, Fake::default());
    ui.step();
    std::thread::sleep(Duration::from_millis(1200));
    ui.step();
    ui.step();
    assert_eq!(std::fs::read(&copy).unwrap(), left);
    menu(&mut ui, "Design");
    assert!(shows(&ui, "Restore"), "the page asks");
}
