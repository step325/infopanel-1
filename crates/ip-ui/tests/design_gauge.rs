//! The panel of the gauge (`CustomProperties.xaml`) and its list of images, at most 101
//! of them. Nearest: `design_properties.rs`, which has no list of anything.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, GaugeImage, GaugeItem, ImageItem};

fn gauge_of(names: &[&str]) -> DisplayItem {
    let mut item = GaugeItem::default();
    let image = |name: &&str| {
        let mut image = ImageItem::default();
        image.base.name = (*name).to_owned();
        image.image.file_path = Some((*name).to_owned());
        image.image.relative_path = true;
        GaugeImage::Image(image)
    };
    item.images = names.iter().map(image).collect();
    DisplayItem::Gauge(item)
}

fn gauge(ui: &Ui) -> GaugeItem {
    read!(ui, DisplayItem::Gauge)
}

fn files(ui: &Ui) -> String {
    let path = |image: &GaugeImage| match image {
        GaugeImage::Image(image) => image.image.file_path.clone().unwrap_or_default(),
        GaugeImage::Opaque(_) => "?".to_owned(),
    };
    gauge(ui)
        .images
        .iter()
        .map(path)
        .collect::<Vec<_>>()
        .join(" ")
}

fn pick(ui: &mut Ui, name: &str, modifiers: Modifiers) {
    ui.get_by_role_and_label(Role::Button, name)
        .click_modifiers(modifiers);
    ui.run();
}

#[test]
fn the_numbers_of_a_gauge_keep_to_the_limits() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, gauge_of(&[]));
    write_number(&mut ui, "Min value (sensor lower bound)", "-12,5");
    write_number(&mut ui, "Max value (sensor upper bound)", "3400,1234");
    write_number(&mut ui, "Width", "120");
    write_number(&mut ui, "Height", "-3");
    write_number(&mut ui, "Animation speed (index-units/sec)", "-2");
    let item = gauge(&ui);
    assert_eq!((item.min_value, item.max_value), (-12.5, 3400.123));
    // The original sets no minimum on the sizes of a gauge.
    assert_eq!((item.width, item.height), (120, -3));
    assert_eq!(item.animation_speed, 0.0);
    write_number(&mut ui, "Animation speed (index-units/sec)", "7,25");
    assert_eq!(gauge(&ui).animation_speed, 7.2);
    drag_slider(&mut ui, "Resize scale", FAR);
    drag_slider(&mut ui, "Rotation °", -FAR);
    assert_eq!((gauge(&ui).scale, base_of(&ui).rotation), (200, -180));
    drag_slider(&mut ui, "Resize scale", -FAR);
    assert_eq!(gauge(&ui).scale, 5);
    click(&mut ui, "Mirror");
    assert!(gauge(&ui).flip_x);
}

#[test]
fn the_chosen_images_take_the_place_of_the_list() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, gauge_of(&["old.png"]));
    assert!(says(&ui, "Select up to 101 images"));
    ui.state_mut().backend_mut().files =
        vec![a_file(&dir, "a.png", "a"), a_file(&dir, "b.gif", "b")];
    click(&mut ui, "Select Images");
    assert_eq!(files(&ui), "a.png b.gif");
    assert_eq!(assets(&ui), ["a.png", "b.gif"]);
    assert_eq!(
        ui.state().backend().asked_extensions.join(" "),
        "jpg jpeg png gif"
    );
    let GaugeImage::Image(first) = gauge(&ui).images[0].clone() else {
        panic!("not an image");
    };
    assert!(first.image.relative_path);
    assert_eq!(first.base.name, "a.png");
    assert!(shows(&ui, "≤99%") && shows(&ui, "≤100%"));
    // Giving up keeps the list.
    ui.state_mut().backend_mut().files = Vec::new();
    click(&mut ui, "Select Images");
    assert_eq!(files(&ui), "a.png b.gif");
}

#[test]
fn at_most_101_images_are_taken() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, gauge_of(&["old.png"]));
    let many: Vec<_> = (0..102)
        .map(|n| a_file(&dir, &format!("{n}.png"), "x"))
        .collect();
    ui.state_mut().backend_mut().files = many.clone();
    click(&mut ui, "Select Images");
    assert!(says(&ui, "maximum of 101 images"));
    assert_eq!(files(&ui), "old.png");
    assert!(assets(&ui).is_empty());
    ui.state_mut().backend_mut().files = many[..101].to_vec();
    click(&mut ui, "Select Images");
    assert_eq!(gauge(&ui).images.len(), 101);
}

#[test]
fn refused_files_are_left_out_and_a_choice_of_none_keeps_the_list() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, gauge_of(&["old.png"]));
    let remote = std::path::PathBuf::from(r"\\server\share\a.png");
    ui.state_mut().backend_mut().files = vec![remote.clone(), a_file(&dir, "v.mp4", "v")];
    click(&mut ui, "Select Images");
    assert!(says(&ui, "network and device paths are not opened"));
    assert!(says(&ui, "not one of the supported types"));
    assert_eq!(files(&ui), "old.png");
    ui.state_mut().backend_mut().files = vec![remote, a_file(&dir, "b.png", "b")];
    click(&mut ui, "Select Images");
    assert_eq!(files(&ui), "b.png");
}

#[test]
fn images_are_moved_and_deleted() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, gauge_of(&["a.png", "b.png", "c.png", "d.png"]));
    for label in ["Move Image Up", "Move Image Down", "Delete Images"] {
        assert!(disabled(&ui, Role::Button, label), "{label}");
    }
    pick(&mut ui, "c.png", Modifiers::NONE);
    click(&mut ui, "Move Image Up");
    assert_eq!(files(&ui), "a.png c.png b.png d.png");
    click(&mut ui, "Move Image Up");
    click(&mut ui, "Move Image Up");
    assert_eq!(files(&ui), "c.png a.png b.png d.png");
    click(&mut ui, "Move Image Down");
    assert_eq!(files(&ui), "a.png c.png b.png d.png");
    // Ctrl adds and takes away; Shift takes the range from the last one clicked.
    pick(&mut ui, "d.png", Modifiers::COMMAND);
    click(&mut ui, "Delete Images");
    assert_eq!(files(&ui), "a.png b.png");
    assert!(
        disabled(&ui, Role::Button, "Delete Images"),
        "nothing picked"
    );
    pick(&mut ui, "a.png", Modifiers::NONE);
    pick(&mut ui, "b.png", Modifiers::SHIFT);
    click(&mut ui, "Delete Images");
    assert_eq!(files(&ui), "");
}

#[test]
fn the_picks_of_one_gauge_are_not_those_of_another() {
    let dir = TempDir::new();
    let mut first = gauge_of(&["a.png", "b.png"]);
    let mut second = gauge_of(&["c.png", "d.png"]);
    for (item, name) in [(&mut first, "one"), (&mut second, "two")] {
        if let DisplayItem::Gauge(gauge) = item {
            gauge.base.name = name.into();
        }
    }
    let mut ui = design(&dir, vec![first, second]);
    click_row(&mut ui, "one", Modifiers::NONE);
    pick(&mut ui, "b.png", Modifiers::NONE);
    click_row(&mut ui, "two", Modifiers::NONE);
    assert!(disabled(&ui, Role::Button, "Delete Images"));
}
