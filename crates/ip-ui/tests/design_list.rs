//! The list of the items of the Design page.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, PointerButton, pos2, vec2};
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, ImageItem};

#[test]
fn the_items_are_listed_and_searched_by_name_or_kind() {
    let dir = TempDir::new();
    let inside = vec![shape_at("Red box", 0, 0), shape_at("Other", 0, 0)];
    let items = vec![text_at("Title", 0, 0), group("Frame", inside)];
    let mut ui = design(&dir, items);
    for name in ["Title", "Frame", "Red box", "Other"] {
        assert!(shows(&ui, name), "{name}");
    }
    write(&mut ui, "Search Items", "box red");
    assert!(!shows(&ui, "Title"));
    // A group is shown for one of its items, whose siblings are not filtered.
    assert!(shows(&ui, "Frame") && shows(&ui, "Other"));
    write(&mut ui, "Search Items", "text");
    assert!(shows(&ui, "Title") && !shows(&ui, "Frame"));
}

fn three(dir: &TempDir) -> Ui {
    let items = ["a", "b", "c"].map(|name| text_at(name, 0, 0));
    design(dir, items.into())
}

#[test]
fn a_click_selects_ctrl_adds_and_shift_takes_the_range() {
    let dir = TempDir::new();
    let mut ui = three(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    assert_eq!(selected(&ui), ["a"]);
    click_row(&mut ui, "c", Modifiers::COMMAND);
    assert_eq!(selected(&ui), ["a", "c"]);
    click_row(&mut ui, "c", Modifiers::COMMAND);
    assert_eq!(selected(&ui), ["a"]);
    click_row(&mut ui, "a", Modifiers::NONE);
    click_row(&mut ui, "c", Modifiers::SHIFT);
    assert_eq!(selected(&ui), ["a", "b", "c"]);
}

#[test]
fn the_order_buttons_move_the_selection() {
    let dir = TempDir::new();
    let mut ui = three(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    for (button, expected) in [
        ("Down", "b a c"),
        ("Bottom", "b c a"),
        ("Up", "b a c"),
        ("Top", "a b c"),
    ] {
        click(&mut ui, button);
        assert_eq!(tree(&ui), expected, "{button}");
    }
    click_row(&mut ui, "b", Modifiers::COMMAND);
    // With two selected the ends are not offered.
    click(&mut ui, "Bottom");
    assert_eq!(tree(&ui), "a b c");
    click(&mut ui, "Down");
    assert_eq!(tree(&ui), "c a b");
}

#[test]
fn duplicate_delete_undo_and_redo() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0), text_at("b", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    click(&mut ui, "Duplicate");
    assert_eq!(tree(&ui), "a a b");
    click(&mut ui, "Delete");
    assert_eq!(tree(&ui), "a b");
    click(&mut ui, "Undo");
    assert_eq!(tree(&ui), "a a b");
    click(&mut ui, "Redo");
    assert_eq!(tree(&ui), "a b");
    assert!(told(&ui).contains(&ip_ui::Change::Items(guid(1))));
}

fn three_and_a_group(dir: &TempDir) -> Ui {
    let inside = vec![shape_at("in", 0, 0)];
    let items = vec![text_at("a", 0, 0), text_at("b", 0, 0), group("G", inside)];
    design(dir, items)
}

#[test]
fn a_row_dragged_on_the_list_reorders_and_enters_groups() {
    let dir = TempDir::new();
    let mut ui = three_and_a_group(&dir);
    let below_b = row(&ui, "b").left_bottom() + vec2(5.0, -2.0);
    let from = row(&ui, "a").center();
    drag(&mut ui, from, below_b);
    assert_eq!(tree(&ui), "b a G[in]");
    let onto = row(&ui, "G").center();
    let from = row(&ui, "b").center();
    drag(&mut ui, from, onto);
    assert_eq!(tree(&ui), "a G[in b]");
    let above_a = pos2(row(&ui, "a").center().x, row(&ui, "a").top() + 2.0);
    let from = row(&ui, "b").center();
    drag(&mut ui, from, above_a);
    assert_eq!(tree(&ui), "b a G[in]");
}

#[test]
fn a_group_never_enters_a_group() {
    let dir = TempDir::new();
    let items = vec![group("A", Vec::new()), group("B", Vec::new())];
    let mut ui = design(&dir, items);
    let onto = row(&ui, "B").center();
    let from = row(&ui, "A").center();
    drag(&mut ui, from, onto);
    assert!(!tree(&ui).contains("B[A"), "{}", tree(&ui));
    assert_eq!(session(&ui).nodes().len(), 2);
}

#[test]
fn a_row_dragged_below_the_last_goes_to_the_end() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0), text_at("b", 0, 0)]);
    let end = ui.get_by_label("End of list").rect().center();
    let from = row(&ui, "a").center();
    drag(&mut ui, from, end);
    assert_eq!(tree(&ui), "b a");
}

#[test]
fn the_boxes_of_a_row_hide_and_lock() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click(&mut ui, "Visible a");
    click(&mut ui, "Lock a");
    let item = first_item(&ui);
    let base = item.base().unwrap();
    assert!(base.hidden && base.is_locked);
}

#[test]
fn each_add_button_makes_its_item() {
    let dir = TempDir::new();
    let mut ui = design(&dir, Vec::new());
    let kinds = [
        ("+ Text", "Custom Text"),
        ("+ Image", "Image"),
        ("+ Clock", "Clock"),
        ("+ Calendar", "Calendar"),
        ("+ Shape", "Shape"),
        ("+ Guide", "Guide"),
        ("+ Group", "New Group"),
    ];
    for (button, name) in kinds {
        click(&mut ui, button);
        let chosen = selected(&ui);
        assert_eq!(chosen.first().map(String::as_str), Some(name), "{button}");
    }
    assert_eq!(session(&ui).items().len(), kinds.len());
}

fn menu_of_group(ui: &mut Ui, entry: &str) {
    ui.get_by_label("G").click_button(PointerButton::Secondary);
    ui.run();
    click(ui, entry);
}

#[test]
fn a_group_is_deleted_or_dissolved_from_its_menu() {
    let dir = TempDir::new();
    let mut ui = three_and_a_group(&dir);
    menu_of_group(&mut ui, "Ungroup");
    assert_eq!(tree(&ui), "a b in");
    click(&mut ui, "Undo");
    menu_of_group(&mut ui, "Delete Group and Children");
    assert_eq!(tree(&ui), "a b");
}

#[test]
fn a_network_path_is_said_next_to_its_item() {
    let dir = TempDir::new();
    let mut image = ImageItem::default();
    image.base.name = "Far".into();
    image.image.file_path = Some(r"\\server\share\a.png".into());
    let ui = design(&dir, vec![DisplayItem::Image(image)]);
    assert!(says(&ui, "Path refused"));
}
