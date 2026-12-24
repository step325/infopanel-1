//! Test files and the items they hold.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use ip_model::{
    DisplayItem, DisplayItems, FileFormat, GaugeImage, ImageItem, ItemBase, Layout, Listed,
    PanelDevice, PanelModel, ReadCount, ReadRadius, Settings, TextStyle, read_display_items,
    write_display_items,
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
        DisplayItem::Graph(it) => it.layout = Layout::default(),
        DisplayItem::Bar(it) => it.layout = Layout::default(),
        DisplayItem::Donut(it) => {
            it.layout = Layout::default();
            it.radius = ReadRadius::default();
        }
        DisplayItem::Shape(it) => it.layout = Layout::default(),
        DisplayItem::Guide(it) => it.layout = Layout::default(),
        DisplayItem::Group(it) => {
            it.layout = Layout::default();
            it.read_count = ReadCount::default();
            it.items = it.items.drain(..).map(forget).collect();
        }
        DisplayItem::Opaque(_) => {}
    }
    item
}

/// The items of `read_<case>.in.xml`, with the font the oracle gives an item that
/// names none.
pub fn case_items(case: &str) -> Vec<DisplayItem> {
    let items = load(&format!("oracle/read_{case}.in.xml")).items;
    items.into_iter().map(with_font).collect()
}

fn with_font(mut item: DisplayItem) -> DisplayItem {
    if let Some(style) = item.style_mut().filter(|style| style.font.is_empty()) {
        style.font = "Arial".into();
    }
    if let DisplayItem::Group(group) = &mut item {
        group.items = group.items.drain(..).map(with_font).collect();
    }
    item
}

/// The items saved as the oracle saves what it has read must be what it saved.
pub fn assert_read_like_dotnet(case: &str, items: Vec<DisplayItem>) {
    let expected = text_of(&format!("oracle/read_{case}.out.xml"));
    assert_eq!(saved_as(items, FileFormat::unix()), expected, "{case}");
}

/// Writing a read document gives back these very bytes.
pub fn assert_kept(source: &str) {
    let written = write_display_items(&parse(source));
    assert!(
        written == source.as_bytes(),
        "written:\n{}\nexpected:\n{source}",
        String::from_utf8_lossy(&written)
    );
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
        ..ItemBase::default()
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

fn forget_devices<M: PanelModel>(devices: &mut [Listed<PanelDevice<M>>]) {
    for device in devices {
        if let Listed::Known(device) = device {
            device.layout = Layout::default();
        }
    }
}

/// The settings as if the program had just created them, in a given format without
/// byte order mark.
pub fn forget_settings(mut settings: Settings, mut format: FileFormat) -> Settings {
    settings.layout = Layout::default();
    for binding in &mut settings.hotkey_bindings {
        if let Listed::Known(binding) = binding {
            binding.layout = Layout::default();
        }
    }
    let devices = &mut settings.devices;
    forget_devices(&mut devices.beada);
    forget_devices(&mut devices.turing);
    forget_devices(&mut devices.lian_li);
    forget_devices(&mut devices.thermalright);
    forget_devices(&mut devices.thermaltake);
    forget_devices(&mut devices.jl);
    forget_devices(&mut devices.jonsbo);
    forget_devices(&mut devices.vmax);
    format.bom = false;
    settings.format = format;
    settings
}
