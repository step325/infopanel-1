//! Closing the window (`MainWindow.xaml.cs:280-318`): the notice before the cleaning,
//! and the window that stays while overlays are open and no icon could bring it back.
//! A file of its own: `navigation.rs`, the nearest, moves between pages and never closes.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{ViewportCommand, ViewportId};
use egui_kittest::kittest::Queryable;

fn closes(ui: &Ui) -> bool {
    let output = &ui.output().viewport_output[&ViewportId::ROOT];
    output.commands.contains(&ViewportCommand::Close)
}

#[test]
fn the_notice_is_drawn_before_anything_is_cleaned() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    ui.state_mut().state_mut().exit();
    ui.step();
    assert!(says(&ui, "Cleaning up"));
    assert_eq!(ui.state().backend().closed, 0);
    assert!(!closes(&ui));
    ui.step();
    assert_eq!(ui.state().backend().closed, 1);
    assert!(closes(&ui));
    ui.step();
    assert_eq!(ui.state().backend().closed, 1, "cleaned once");
}

/// The end of the session of Windows leaves no frame for a notice: what the program
/// saves is saved at once, also with the window on the screen.
#[test]
fn leaving_now_cleans_in_the_same_frame() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    ui.state_mut().state_mut().leave_now();
    ui.step();
    assert_eq!(ui.state().backend().closed, 1);
    assert!(closes(&ui));
    ui.step();
    assert_eq!(ui.state().backend().closed, 1, "cleaned once");
}

#[test]
fn with_overlays_open_and_no_icon_the_menu_offers_to_exit() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    assert!(!shows(&ui, "Exit"));
    ui.state_mut().state_mut().overlays_shown = true;
    ui.run();
    ui.get_by_label("Exit").click();
    ui.step();
    ui.step();
    ui.step();
    assert_eq!(ui.state().backend().closed, 1);
}

/// With "Close to minimize" the X only minimizes, overlays open or not: without an icon
/// the menu is again the way out (`MainWindow.xaml:254` always had one).
#[test]
fn with_close_to_minimize_and_no_icon_the_menu_offers_to_exit() {
    let dir = TempDir::new();
    let mut ui = harness(state(&dir, &["One"]), Fake::default());
    ui.state_mut().state_mut().settings.ui.close_to_minimize = true;
    ui.run();
    assert!(shows(&ui, "Exit"));
    ui.state_mut().state_mut().tray_available = true;
    ui.run();
    assert!(!shows(&ui, "Exit"), "the icon has its own");
    ui.state_mut().state_mut().tray_available = false;
    ui.run();
    ui.get_by_label("Exit").click();
    ui.step();
    ui.step();
    ui.step();
    assert_eq!(ui.state().backend().closed, 1);
}
