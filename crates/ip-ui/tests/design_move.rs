//! The "Move" buttons of the panel on hidden and locked items. Nearest:
//! `the_arrows_of_the_panel_move_every_selected_item`, none of whose items is either.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use egui_kittest::kittest::{NodeT, Queryable};

fn x(ui: &Ui) -> i32 {
    first_item(ui).base().unwrap().x
}

fn enabled(ui: &Ui, label: &str) -> bool {
    !ui.get_by_label(label).accesskit_node().is_disabled()
}

/// As the original (`CommonProperties.xaml.cs:26-83`); the arrows of the keyboard and of
/// the overlay leave a hidden item where it is.
#[test]
fn the_buttons_move_a_hidden_item_and_leave_a_locked_one() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    click(&mut ui, "Visible a");
    click(&mut ui, "Move Right");
    assert_eq!(x(&ui), 5);
    click(&mut ui, "Lock a");
    click(&mut ui, "Move Right");
    assert_eq!(x(&ui), 5);
    assert!(!enabled(&ui, "Move Right"), "and say so");
}
