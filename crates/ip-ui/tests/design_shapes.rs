//! The panels of the shape, the guide and the group (`Views/Components/Shape/`, `Guide/`,
//! `Group/`). Nearest: `design_properties.rs`, about the text family; `design_list.rs`
//! locks a group from its row, not from a panel.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, GradientType, GuideItem, ShapeItem, ShapeType};

fn shape(ui: &Ui) -> ShapeItem {
    read!(ui, DisplayItem::Shape)
}

#[test]
fn a_shape_has_its_sizes_frame_and_fill() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, shape_at("s", 0, 0));
    assert!(!shows(&ui, "Radius"), "only a capsule has corners");
    write_number(&mut ui, "Width", "0");
    write_number(&mut ui, "Height", "80");
    write_number(&mut ui, "Frame thickness", "-2");
    let item = shape(&ui);
    // `Minimum="1"`: brought inside, not refused.
    assert_eq!((item.width, item.height, item.frame_thickness), (1, 80, 1));
    choose(&mut ui, "Type", "Capsule");
    write_number(&mut ui, "Radius", "12");
    click(&mut ui, "Show Frame");
    click(&mut ui, "Fill Shape");
    write(&mut ui, "Frame color", "#FF000001");
    write(&mut ui, "Fill color", "#FF000002");
    write(&mut ui, "Name", "Box");
    let item = shape(&ui);
    assert_eq!(
        (item.shape_type, item.corner_radius),
        (ShapeType::Capsule, 12)
    );
    assert!(!item.show_frame && !item.show_fill);
    assert_eq!(
        (item.frame_color.as_str(), item.fill_color.as_str()),
        ("#FF000001", "#FF000002")
    );
    assert_eq!(item.base.name, "Box");
}

#[test]
fn a_shape_has_its_gradient_and_animation() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, shape_at("s", 0, 0));
    click(&mut ui, "Add Gradient");
    choose(&mut ui, "Gradient type", "Spiral");
    write(&mut ui, "Gradient color 1", "#FF000003");
    write(&mut ui, "Gradient color 2", "#FF000004");
    drag_slider(&mut ui, "Gradient angle", -FAR);
    drag_slider(&mut ui, "Animation speed", FAR);
    drag_slider(&mut ui, "Rotation °", FAR);
    let item = shape(&ui);
    assert!(!item.show_gradient);
    assert_eq!(item.gradient_type, GradientType::Spiral);
    assert_eq!(item.gradient_color, "#FF000003");
    assert_eq!(item.gradient_color2, "#FF000004");
    assert_eq!(
        (item.gradient_angle, item.gradient_animation_speed),
        (-180, 3600)
    );
    assert_eq!(item.base.rotation, 180);
    drag_slider(&mut ui, "Animation speed", -FAR);
    assert_eq!(shape(&ui).gradient_animation_speed, 0);
}

#[test]
fn a_guide_has_its_length_color_and_direction() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, DisplayItem::Guide(GuideItem::default()));
    write_number(&mut ui, "Length", "0");
    assert_eq!(read!(&ui, DisplayItem::Guide).length, 1);
    write_number(&mut ui, "Length", "300");
    write(&mut ui, "Guide color", "#FF000001");
    write(&mut ui, "Name", "Middle");
    drag_slider(&mut ui, "Rotation ° (0 = horizontal, 90 = vertical)", FAR);
    let item = read!(&ui, DisplayItem::Guide);
    assert_eq!((item.length, item.color.as_str()), (300, "#FF000001"));
    assert_eq!(
        (item.base.name.as_str(), item.base.rotation),
        ("Middle", 180)
    );
}

#[test]
fn a_group_has_its_name_and_lock_and_keeps_its_items() {
    let dir = TempDir::new();
    let long = "a name that is longer than twenty";
    let mut ui = design(&dir, vec![group(long, vec![text_at("a", 0, 0)])]);
    click_row(&mut ui, long, Modifiers::NONE);
    // A longer name of a file is shown whole and not cut.
    assert!(shows_value(&ui, "Group Name", long));
    write(&mut ui, "Group Name", "abcdefghijklmnopqrstuvwxyz");
    click(&mut ui, "Lock - Prevent items from moving in or out");
    assert_eq!(tree(&ui), "abcdefghijklmnopqrst[a]");
    assert!(base_of(&ui).is_locked);
}
