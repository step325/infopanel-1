//! Test files and the items they hold.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use ip_model::{
    DisplayItem, DisplayItems, FileFormat, GaugeImage, ImageItem, ItemBase, Layout, TextStyle,
    read_display_items, write_display_items,
};

/// The bytes of a file under `tests/data`.
pub fn data(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Reads a file under `tests/data`.
pub fn load(name: &str) -> DisplayItems {
    read_display_items(&data(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// Reads a document built by a test.
pub fn parse(source: &str) -> DisplayItems {
    read_display_items(source.as_bytes()).unwrap_or_else(|error| panic!("{error}"))
}

/// The text Windows would save for these items.
pub fn saved(items: Vec<DisplayItem>) -> String {
    saved_as(items, FileFormat::windows())
}

pub fn saved_as(items: Vec<DisplayItem>, format: FileFormat) -> String {
    let bytes = write_display_items(&DisplayItems { items, format });
    String::from_utf8(bytes).unwrap()
}

pub fn text_of(name: &str) -> String {
    String::from_utf8(data(name)).unwrap()
}

/// The item as if the program had just created it: no memory of the file it came from.
pub fn forget(mut item: DisplayItem) -> DisplayItem {
    match &mut item {
        DisplayItem::Text(it) => it.layout = Layout::default(),
        DisplayItem::Sensor(it) => it.layout = Layout::default(),
        DisplayItem::Clock(it) => it.layout = Layout::default(),
        DisplayItem::Calendar(it) => it.layout = Layout::default(),
        DisplayItem::TableSensor(it) => it.layout = Layout::default(),
        DisplayItem::Image(it) => it.layout = Layout::default(),
        DisplayItem::HttpImage(it) => it.layout = Layout::default(),
        DisplayItem::SensorImage(it) => it.layout = Layout::default(),
        DisplayItem::Gauge(it) => {
            it.layout = Layout::default();
            for image in &mut it.images {
                if let GaugeImage::Image(image) = image {
                    image.layout = Layout::default();
                }
            }
        }
        DisplayItem::Opaque(_) => {}
    }
    item
}

/// Default style with the font the oracle gives new items.
pub fn arial() -> TextStyle {
    TextStyle {
        font: "Arial".into(),
        ..TextStyle::default()
    }
}

/// The non-default base of the `*_custom.xml` files (`Values.cs`).
pub fn custom_base() -> ItemBase {
    ItemBase {
        name: "Named".into(),
        hidden: true,
        x: -7,
        y: i32::MAX,
        is_locked: true,
        rotation: 270,
    }
}

/// The non-default style of the `*_custom.xml` files (`Values.cs`).
pub fn custom_style() -> TextStyle {
    TextStyle {
        font: "Segoe UI".into(),
        font_size: 48,
        bold: true,
        italic: true,
        underline: true,
        strikeout: true,
        color: "#80ff0000".into(),
        uppercase: true,
        glow_radius: 12,
        font_style: "Semibold".into(),
        right_align: true,
        center_align: true,
        wrap: false,
        ellipsis: false,
        width: 320,
        height: 64,
        marquee: true,
        marquee_speed: 75,
        marquee_spacing: 12,
        glow_enabled: true,
        glow_color: "#00FF00".into(),
        glow_blend_mode: "Screen".into(),
    }
}

/// An image as the program creates it for a gauge.
pub fn frame(name: &str) -> ImageItem {
    let mut image = ImageItem::default();
    image.base.name = name.into();
    image.image.file_path = Some(name.into());
    image.image.relative_path = true;
    image
}
