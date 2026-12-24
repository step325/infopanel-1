//! Image and gauge items with every property away from its default, against the oracle
//! (`ImageValues.cs`). `custom.rs` does the same for the text family.
mod common;

use common::{custom_base, forget, frame, load, saved, text_of};
use ip_model::{
    DisplayItem, GaugeImage, GaugeItem, HttpImageItem, ImageItem, ImageProperties, ImageType,
    Layout, SensorBinding, SensorImageItem, SensorType, SensorValueType,
};

/// Observed: written and read as .NET does.
fn check(file: &str, item: DisplayItem) {
    assert_eq!(saved(vec![item.clone()]), text_of(file), "{file}");
    let read: Vec<DisplayItem> = load(file).items.into_iter().map(forget).collect();
    assert_eq!(read, vec![item], "{file}");
}

fn custom_image(image_type: ImageType, http_url: &str) -> ImageProperties {
    ImageProperties {
        image_type,
        file_path: Some("C:\\pics\\a & b.png".into()),
        relative_path: true,
        rtsp_url: Some("RTSP://camera/1".into()),
        http_url: Some(http_url.into()),
        cache: false,
        refresh_interval: 30,
        scale: 150,
        layer: true,
        layer_color: "#80112233".into(),
        show_panel: true,
        volume: 40,
        width: 320,
        height: 64,
    }
}

fn binding(value_type: SensorValueType, name: &str, libre: &str, plugin: &str) -> SensorBinding {
    SensorBinding {
        value_type,
        sensor_name: name.into(),
        sensor_type: SensorType::Libre,
        hw_info_remote_index: 2,
        id: u32::MAX,
        instance: 1,
        entry_id: 134_217_728,
        libre_sensor_id: libre.into(),
        plugin_sensor_id: plugin.into(),
    }
}

fn custom_image_item(image_type: ImageType, http_url: &str) -> ImageItem {
    ImageItem {
        base: custom_base(),
        image: custom_image(image_type, http_url),
        layout: Layout::default(),
    }
}

#[test]
fn image() {
    let item = custom_image_item(ImageType::Rtsp, "https://example.test/i.png");
    check("oracle/image_custom.xml", DisplayItem::Image(item));
}

/// Observed: an empty text is written, an absent one is not.
#[test]
fn image_with_empty_texts() {
    let mut item = ImageItem::default();
    item.image.file_path = Some(String::new());
    item.image.rtsp_url = Some(String::new());
    item.image.http_url = Some(String::new());
    check("oracle/image_empty_texts.xml", DisplayItem::Image(item));
}

/// Observed: `HttpUrl` holds what the sensor said when the file was saved, which need
/// not be a web address.
#[test]
fn http_image() {
    let cases = [
        ("custom", "/plugin/url", "http://example.test/a.png?x=1&y=2"),
        (
            "plugin_image",
            "/plugin/image",
            "plugin-image://weather/map",
        ),
    ];
    for (case, plugin, url) in cases {
        let mut sensor = binding(SensorValueType::Average, "Cover", "/lpc/0/fan/1", plugin);
        sensor.sensor_type = SensorType::Plugin;
        let item = HttpImageItem {
            base: custom_base(),
            image: custom_image(ImageType::Url, url),
            binding: sensor,
            layout: Layout::default(),
        };
        let file = format!("oracle/http_{case}.xml");
        check(&file, DisplayItem::HttpImage(item));
    }
}

#[test]
fn sensor_image() {
    let item = SensorImageItem {
        base: custom_base(),
        image: custom_image(ImageType::Rtsp, "http://example.test/i.png"),
        binding: binding(
            SensorValueType::Min,
            "CPU Package",
            "/amdcpu/0/temperature/2",
            "/plugin/x",
        ),
        threshold1: -0.5,
        threshold2: 1e20,
        layout: Layout::default(),
    };
    check(
        "oracle/sensor_image_custom.xml",
        DisplayItem::SensorImage(item),
    );
}

#[test]
fn gauge() {
    let first = custom_image_item(ImageType::Rtsp, "https://example.test/i.png");
    let images = [first, frame("frame.png"), ImageItem::default()];
    let item = GaugeItem {
        base: custom_base(),
        binding: binding(
            SensorValueType::Max,
            "GPU Load",
            "/gpu/0/load/0",
            "/plugin/x",
        ),
        flip_x: true,
        min_value: -12.5,
        max_value: 1e-5,
        scale: 50,
        animation_speed: 7.25,
        images: images.into_iter().map(GaugeImage::Image).collect(),
        width: 200,
        height: 100,
        layout: Layout::default(),
    };
    check("oracle/gauge_custom.xml", DisplayItem::Gauge(item));
}

/// Observed input: the serializer accepts derived types in a gauge, which the program
/// never puts there. Keeping them untyped is a choice of this port.
#[test]
fn derived_images_in_a_gauge_are_kept_as_they_are() {
    let items = load("oracle/gauge_derived_images.xml").items;
    let Some(DisplayItem::Gauge(gauge)) = items.first() else {
        panic!("{items:?}");
    };
    let types: Vec<_> = gauge
        .images
        .iter()
        .map(|image| match image {
            GaugeImage::Opaque(opaque) => opaque.type_name(),
            GaugeImage::Image(_) => None,
        })
        .collect();
    assert_eq!(
        types,
        [Some("SensorImageDisplayItem"), Some("HttpImageDisplayItem")]
    );
}
