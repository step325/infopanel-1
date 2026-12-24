//! The canvas of the Design page and what the keyboard does there.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::Queryable;
use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_model::DisplayItem;

fn position(ui: &Ui, at: usize) -> (i32, i32) {
    let item = session(ui).items()[at].clone();
    let base = item.base().unwrap();
    (base.x, base.y)
}

fn two(dir: &TempDir) -> Ui {
    let mut ui = design(dir, vec![text_at("a", 0, 0), text_at("b", 200, 100)]);
    click(&mut ui, "100%");
    ui
}

#[test]
fn a_left_press_selects_and_a_drag_moves_by_the_step() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    let from = on_canvas(&ui, 10.0, 10.0);
    pointer_button(&mut ui, from, PointerButton::Primary, true);
    pointer_button(&mut ui, from, PointerButton::Primary, false);
    assert_eq!(selected(&ui), ["a"]);
    assert_eq!(position(&ui, 0), (0, 0), "a click does not move");
    drag(&mut ui, from, from + vec2(40.0, 21.0));
    assert_eq!(position(&ui, 0), (40, 20));
    click(&mut ui, "Undo");
    assert_eq!(position(&ui, 0), (0, 0), "one step");
}

#[test]
fn a_click_on_nothing_clears_the_selection() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    let on_b = on_canvas(&ui, 210.0, 110.0);
    drag(&mut ui, on_b, on_b);
    assert_eq!(selected(&ui), ["b"]);
    let empty = on_canvas(&ui, 400.0, 300.0);
    drag(&mut ui, empty, empty);
    assert!(selected(&ui).is_empty());
}

#[test]
fn the_zoom_scales_the_pointer() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    for _ in 0..3 {
        click(&mut ui, "Zoom In");
    }
    let canvas = ui.get_by_label("Canvas").rect();
    let zoom = canvas.width() / 600.0;
    assert!(zoom > 1.5, "{zoom}");
    let from = on_canvas(&ui, 210.0 * zoom, 110.0 * zoom);
    drag(&mut ui, from, from + vec2(50.0 * zoom, 0.0));
    assert_eq!(position(&ui, 1), (250, 100));
}

#[test]
fn a_handle_resizes_a_shape() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![shape_at("s", 100, 100)]);
    click(&mut ui, "100%");
    click_row(&mut ui, "s", Modifiers::NONE);
    let corner = on_canvas(&ui, 150.0, 150.0);
    drag(&mut ui, corner, corner + vec2(30.0, 20.0));
    let DisplayItem::Shape(shape) = first_item(&ui) else {
        panic!("not a shape");
    };
    assert_eq!((shape.width, shape.height), (80, 70));
}

#[test]
fn the_picture_of_the_profile_is_asked_for_and_shown() {
    let dir = TempDir::new();
    let mut ui = design(&dir, Vec::new());
    assert_eq!(ui.state().state().wanted_canvas(), Some(guid(1)));
    let data = vec![0; 600 * 400 * 4];
    let format = PixelFormat::Rgba8888;
    let frame = Frame::new(600, 400, format, AlphaType::Opaque, data).unwrap();
    ui.state_mut().state_mut().canvas.insert(guid(1), frame);
    ui.run();
    let canvas = ui.get_by_label("Canvas").rect();
    assert_eq!(
        pictures(&ui),
        [canvas],
        "drawn over the whole of the canvas"
    );
    menu(&mut ui, "Home");
    assert_eq!(ui.state().state().wanted_canvas(), None);
}

#[test]
fn arrows_move_on_release_and_delete_removes() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    ui.key_down(Key::ArrowRight);
    ui.run();
    assert_eq!(position(&ui, 0), (0, 0), "not while held");
    ui.key_up(Key::ArrowRight);
    ui.run();
    tap(&mut ui, Key::ArrowDown);
    assert_eq!(position(&ui, 0), (5, 5));
    ui.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    ui.run();
    assert_eq!(position(&ui, 0), (0, 0));
    ui.key_press_modifiers(Modifiers::COMMAND, Key::Y);
    ui.run();
    assert_eq!(position(&ui, 0), (5, 5));
    tap(&mut ui, Key::Delete);
    assert_eq!(tree(&ui), "b");
}

#[test]
fn what_is_typed_in_a_box_does_not_reach_the_editor() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    ui.get_by_role_and_label(Role::TextInput, "Search Items")
        .focus();
    ui.run();
    tap(&mut ui, Key::Delete);
    tap(&mut ui, Key::ArrowRight);
    assert_eq!(tree(&ui), "a b");
    assert_eq!(position(&ui, 0), (0, 0));
}

#[test]
fn leaving_the_page_clears_the_selection() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    menu(&mut ui, "Home");
    assert!(selected(&ui).is_empty());
}

/// Nearest: `what_is_typed_in_a_box_does_not_reach_the_editor`, about text boxes only.
#[test]
fn keys_do_nothing_while_a_list_is_open() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    ui.get_by_role_and_label(Role::ComboBox, "Font Family")
        .click();
    ui.run();
    tap(&mut ui, Key::ArrowDown);
    tap(&mut ui, Key::Delete);
    assert_eq!(tree(&ui), "a b");
    assert_eq!(position(&ui, 0), (0, 0));
}

/// The arrows then move the focus among the controls.
#[test]
fn arrows_leave_the_items_while_a_control_has_the_keyboard() {
    let dir = TempDir::new();
    let mut ui = two(&dir);
    click_row(&mut ui, "a", Modifiers::NONE);
    ui.get_by_label("Underline").focus();
    ui.run();
    tap(&mut ui, Key::ArrowDown);
    assert_eq!(position(&ui, 0), (0, 0));
}
