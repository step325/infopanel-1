//! The three sliders of the text panel (`TextProperties.xaml:144,258,288`): dragged, they
//! act at once. Nearest: `the_numbers_of_a_text_keep_to_the_limits`
//! (`design_properties.rs`), about the boxes.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers, accesskit::Role, pos2};
use egui_kittest::kittest::Queryable;
use ip_model::DisplayItem;

fn values(ui: &Ui) -> (i32, i32, i32) {
    let mut item = first_item(ui);
    let rotation = item.base().unwrap().rotation;
    let style = item.style_mut().unwrap();
    (style.marquee_speed, style.glow_radius, rotation)
}

/// Drags the slider far beyond one end and reads before letting go.
fn drag_to(ui: &mut Ui, label: &str, x: f32) -> (i32, i32, i32) {
    let rect = ui.get_by_role_and_label(Role::Slider, label).rect();
    ui.drag_at(rect.center());
    ui.run();
    let end = pos2(rect.center().x + x, rect.center().y);
    ui.hover_at(end);
    ui.run();
    let held = values(ui);
    ui.drop_at(end);
    ui.run();
    held
}

#[test]
fn the_sliders_act_while_dragged_and_keep_their_limits() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    click(&mut ui, "Marquee");
    click(&mut ui, "Glow effect");
    click(&mut ui, "OK");
    assert_eq!(drag_to(&mut ui, "Marquee speed", 2000.0).0, 1000);
    assert_eq!(drag_to(&mut ui, "Glow radius", 2000.0).1, 20);
    assert_eq!(drag_to(&mut ui, "Rotation °", 2000.0).2, 180);
    assert!(shows(&ui, "180"), "the number beside the slider");
    drag_to(&mut ui, "Marquee speed", -2000.0);
    drag_to(&mut ui, "Glow radius", -2000.0);
    drag_to(&mut ui, "Rotation °", -2000.0);
    assert_eq!(values(&ui), (1, 2, -180));
    ui.get_by_role_and_label(Role::Slider, "Rotation °").focus();
    ui.run();
    ui.key_press(Key::ArrowRight);
    ui.run();
    assert_eq!(values(&ui).2, -179, "steps of one");
}

/// A value of a file outside the slider is not touched by showing it.
#[test]
fn a_slider_does_not_change_what_it_only_shows() {
    let dir = TempDir::new();
    let DisplayItem::Text(mut item) = text_at("a", 0, 0) else {
        panic!("not a text");
    };
    item.base.rotation = 270;
    let mut ui = design(&dir, vec![DisplayItem::Text(item)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    assert_eq!(values(&ui).2, 270);
}
