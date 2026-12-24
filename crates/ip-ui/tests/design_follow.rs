//! The list follows a selection made elsewhere (`DisplayItems.xaml.cs`, which opens the
//! group and scrolls to the row). Nearest: `design_list.rs`, whose selections are all
//! made in the list.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, vec2};
use ip_model::DisplayItem;

const HEIGHT: f32 = 900.0;

fn many() -> Vec<DisplayItem> {
    (0..150).map(|i| text_at(&format!("t{i}"), 0, 0)).collect()
}

fn low_window(dir: &TempDir) -> Ui {
    let mut ui = design(dir, many());
    ui.set_size(vec2(1800.0, HEIGHT));
    ui.run();
    ui
}

fn in_view(ui: &Ui, name: &str) -> bool {
    let at = row(ui, name);
    at.top() >= 0.0 && at.bottom() <= HEIGHT
}

#[test]
fn an_item_chosen_on_the_canvas_is_shown_in_its_group() {
    let dir = TempDir::new();
    let mut inside = group("G", vec![shape_at("in", 100, 100)]);
    if let DisplayItem::Group(group) = &mut inside {
        group.is_expanded = false;
    }
    let mut ui = design(&dir, vec![inside]);
    click(&mut ui, "100%");
    assert!(!shows(&ui, "in"), "the group is closed");
    let at = on_canvas(&ui, 120.0, 120.0);
    drag(&mut ui, at, at);
    assert_eq!(selected(&ui), ["in"]);
    assert!(shows(&ui, "in"));
    // Closed again by the user, it stays closed.
    click(&mut ui, "Collapse");
    assert!(!shows(&ui, "in"));
}

#[test]
fn an_added_item_is_scrolled_to() {
    let dir = TempDir::new();
    let mut ui = low_window(&dir);
    click(&mut ui, "+ Shape");
    assert!(in_view(&ui, "Shape"), "{:?}", row(&ui, "Shape"));
}

#[test]
fn a_row_moved_out_of_view_is_scrolled_to() {
    let dir = TempDir::new();
    let mut ui = low_window(&dir);
    click_row(&mut ui, "t0", Modifiers::NONE);
    click(&mut ui, "Bottom");
    assert!(in_view(&ui, "t0"), "{:?}", row(&ui, "t0"));
    click(&mut ui, "Top");
    assert!(in_view(&ui, "t0"), "{:?}", row(&ui, "t0"));
}
