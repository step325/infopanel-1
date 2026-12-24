//! The panel of the images (`ImageProperties.xaml`), of a picture, of a sensor image and
//! of an HTTP image. Nearest: `design_properties.rs` and `design_sliders.rs`, which
//! prepare a text and reach none of these fields.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::Arc;

use common::*;
use eframe::egui::{Modifiers, accesskit::Role};
use ip_model::{
    DisplayItem, HttpImageItem, ImageItem, ImageProperties, ImageType, SensorImageItem, SensorType,
    SensorValueType,
};
use ip_sensors::{BlockKey, Reading, SensorId, SensorStore, Value};

fn picture(name: &str) -> DisplayItem {
    let mut item = ImageItem::default();
    item.base.name = name.into();
    DisplayItem::Image(item)
}

fn image(ui: &Ui) -> ImageProperties {
    read!(ui, DisplayItem::Image).image
}

#[test]
fn the_sizes_sliders_and_switches_of_a_picture_keep_to_the_limits() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, picture("p"));
    write_number(&mut ui, "Width", "320");
    write_number(&mut ui, "Height", "-5");
    assert_eq!((image(&ui).width, image(&ui).height), (320, 0));
    drag_slider(&mut ui, "Resize scale", FAR);
    drag_slider(&mut ui, "Rotation °", FAR);
    drag_slider(&mut ui, "Volume", FAR);
    let taken = image(&ui);
    assert_eq!(
        (taken.scale, base_of(&ui).rotation, taken.volume),
        (200, 180, 100)
    );
    drag_slider(&mut ui, "Resize scale", -FAR);
    drag_slider(&mut ui, "Rotation °", -FAR);
    drag_slider(&mut ui, "Volume", -FAR);
    let taken = image(&ui);
    assert_eq!(
        (taken.scale, base_of(&ui).rotation, taken.volume),
        (1, -180, 0)
    );
    click(&mut ui, "Add Fill Layer");
    write(&mut ui, "Fill color", "#80102030");
    click(&mut ui, "Show Panel");
    click(&mut ui, "Use Caching");
    let taken = image(&ui);
    assert!(taken.layer && taken.show_panel && !taken.cache);
    assert_eq!(taken.layer_color, "#80102030");
    write(&mut ui, "Name", "Logo");
    assert_eq!(base_of(&ui).name, "Logo");
}

#[test]
fn a_web_address_is_taken_when_the_box_is_left_and_only_if_it_is_one() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, picture("p"));
    choose(&mut ui, "Type", "URL");
    assert_eq!(image(&ui).image_type, ImageType::Url);
    assert!(!shows(&ui, "Use Caching"), "only for files");
    type_in(&mut ui, "HTTP/HTTPS URL", "http://host/a.png");
    assert_eq!(image(&ui).http_url, None, "not while typing");
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
    assert_eq!(image(&ui).http_url.as_deref(), Some("http://host/a.png"));
    // The setter of the original refuses what is not of the web.
    write(&mut ui, "HTTP/HTTPS URL", "ftp://host/b.png");
    write(&mut ui, "HTTP/HTTPS URL", "Https://host/b.png");
    assert_eq!(image(&ui).http_url.as_deref(), Some("http://host/a.png"));
    write_number(&mut ui, "Refresh every (s), 0 = never", "30");
    assert_eq!(image(&ui).refresh_interval, 30);
    write_number(&mut ui, "Refresh every (s), 0 = never", "-1");
    assert_eq!(image(&ui).refresh_interval, 0);
    // Emptied, the box is taken too.
    type_in(&mut ui, "HTTP/HTTPS URL", "x");
    ui.key_press(eframe::egui::Key::Backspace);
    ui.run();
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
    assert_eq!(image(&ui).http_url.as_deref(), Some(""));
}

#[test]
fn a_stream_address_stays_when_another_row_is_clicked() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![picture("p"), picture("q")]);
    click_row(&mut ui, "p", Modifiers::NONE);
    choose(&mut ui, "Type", "RTSP");
    type_in(&mut ui, "RTSP Stream URL", "RTSP://camera/1");
    click_row(&mut ui, "q", Modifiers::NONE);
    assert_eq!(image(&ui).rtsp_url.as_deref(), Some("RTSP://camera/1"));
    let DisplayItem::Image(other) = session(&ui).items()[1].clone() else {
        panic!("not an image");
    };
    assert_eq!(other.image.rtsp_url, None);
}

#[test]
fn a_network_path_typed_as_an_address_is_refused_with_the_reason() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, picture("p"));
    choose(&mut ui, "Type", "URL");
    write(&mut ui, "HTTP/HTTPS URL", r"\\server\share\a.png");
    assert_eq!(image(&ui).http_url, None);
    assert!(says(&ui, "network and device paths are not opened"));
    // The name of a device at the end of a web address is only a name.
    write(&mut ui, "HTTP/HTTPS URL", "http://host/con");
    assert_eq!(image(&ui).http_url.as_deref(), Some("http://host/con"));
}

fn sensor_image() -> DisplayItem {
    let mut item = SensorImageItem::default();
    item.base.name = "s".into();
    item.binding.sensor_name = "CPU".into();
    DisplayItem::SensorImage(item)
}

#[test]
fn a_sensor_image_has_its_reading_and_thresholds() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, sensor_image());
    assert!(shows(&ui, "CPU") && shows(&ui, "HWiNFO Sensor"));
    assert!(shows(&ui, "Select Media"));
    choose(&mut ui, "Reading", "MAX");
    write_number(&mut ui, "Show when ≥ Threshold #1", "12,3456");
    write_number(&mut ui, "Hide when > Threshold #2", "-4");
    let item = read!(&ui, DisplayItem::SensorImage);
    assert_eq!(item.binding.value_type, SensorValueType::Max);
    assert_eq!((item.threshold1, item.threshold2), (12.346, 0.0));
}

/// Publishes `text` as what the sensor of the plugin says.
fn say(ui: &mut Ui, text: &str) {
    let reading = Reading {
        name: "Cover".into(),
        kind: "Text".into(),
        unit: "".into(),
        value: Value::Text(Arc::from(text)),
    };
    let publisher = SensorStore::new();
    let id = SensorId::Plugin("/p/c/cover".into());
    publisher.publish(BlockKey::Plugin("p".into()), vec![(id, reading)]);
    ui.state_mut().state_mut().sensors.readings = publisher.snapshot();
    ui.run();
}

#[test]
fn an_http_image_shows_what_its_sensor_says_and_changes_no_source() {
    let dir = TempDir::new();
    let mut item = HttpImageItem::default();
    item.base.name = "h".into();
    item.binding.sensor_name = "Cover".into();
    item.binding.sensor_type = SensorType::Plugin;
    item.binding.plugin_sensor_id = "/p/c/cover".into();
    let mut ui = opened(&dir, DisplayItem::HttpImage(item));
    say(&mut ui, "http://host/cover.png");
    assert!(shows_value(&ui, "HTTP/HTTPS URL", "http://host/cover.png"));
    assert!(!says(&ui, "Path refused"));
    assert!(!shows(&ui, "Select Media"));
    assert!(disabled(&ui, Role::ComboBox, "Type"));
    write_number(&mut ui, "Refresh every (s), 0 = never", "5");
    let item = read!(&ui, DisplayItem::HttpImage);
    assert_eq!(item.image.refresh_interval, 5);
    // A plugin draws its image in shared memory: the renderer takes this address.
    say(&mut ui, "plugin-image://weather/map");
    assert!(shows_value(
        &ui,
        "HTTP/HTTPS URL",
        "plugin-image://weather/map"
    ));
    assert!(!says(&ui, "Path refused"));
    say(&mut ui, "HTTPS://host/cover.png");
    assert!(!says(&ui, "Path refused"));
    say(&mut ui, "plugin-image://no-image-named");
    assert!(says(&ui, "not a web address"), "nothing is drawn");
    // What the sensor says is not filtered by the model, and is not opened.
    say(&mut ui, r"\\server\share\a.png");
    assert!(says(&ui, "not a web address"));
}
