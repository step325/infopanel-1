//! What a row says of the item itself: the source of its sensor and whether its picture
//! can be shown.

use ip_model::DisplayItem;

use crate::refusal::{self, Refusal};

/// The source of the sensor of an item, as the file names it.
pub(super) fn source(item: &DisplayItem) -> String {
    let binding = match item {
        DisplayItem::Sensor(it) => &it.binding,
        DisplayItem::Graph(it) => &it.binding,
        DisplayItem::Bar(it) => &it.binding,
        DisplayItem::Donut(it) => &it.binding,
        DisplayItem::Gauge(it) => &it.binding,
        DisplayItem::SensorImage(it) => &it.binding,
        DisplayItem::HttpImage(it) => &it.binding,
        DisplayItem::TableSensor(it) => return it.sensor_type.as_xml().to_owned(),
        _ => return String::new(),
    };
    binding.sensor_type.as_xml().to_owned()
}

/// Whether the picture of the item is a video, by the rule the renderer plays it by.
pub(super) fn is_video(item: &DisplayItem) -> bool {
    let path = match item {
        DisplayItem::Image(it) => &it.image.file_path,
        DisplayItem::SensorImage(it) => &it.image.file_path,
        _ => return false,
    };
    let found = path.as_deref().and_then(ip_video::classify);
    found == Some(ip_video::VideoLocation::File)
}

/// Why a picture or a video of the item is not opened, if one is not.
pub(super) fn refused(item: &DisplayItem) -> Option<Refusal> {
    match item {
        DisplayItem::Image(it) => refusal::image(&it.image),
        DisplayItem::SensorImage(it) => refusal::image(&it.image),
        DisplayItem::Gauge(it) => it.images.iter().find_map(|image| match image {
            ip_model::GaugeImage::Image(image) => refusal::image(&image.image),
            ip_model::GaugeImage::Opaque(_) => None,
        }),
        _ => None,
    }
}
