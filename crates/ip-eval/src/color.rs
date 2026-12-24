//! The color of a sensor item (`SensorDisplayItem.EvaluateColor`).

use std::borrow::Cow;

use ip_model::SensorItem;
use ip_sensors::Snapshot;

use crate::reading::find;
use crate::sensor_text::modified;

/// The color with the `#` the C# setter adds to the text of the file.
pub(crate) fn hashed(color: &str) -> Cow<'_, str> {
    if color.starts_with('#') {
        Cow::Borrowed(color)
    } else {
        Cow::Owned(format!("#{color}"))
    }
}

/// The color of the item: that of the highest threshold reached by the value, which is
/// compared before any scaling; otherwise the color of the text.
pub fn sensor_color<'a>(item: &'a SensorItem, snapshot: &Snapshot) -> Cow<'a, str> {
    let thresholds = item.threshold1 > 0.0 || item.threshold2 > 0.0;
    let reading = find(&item.binding, snapshot).filter(|_| thresholds);
    let color = match reading.map(|reading| modified(item, reading)) {
        Some(value) if item.threshold2 > 0.0 && value >= item.threshold2 => &item.threshold2_color,
        Some(value) if item.threshold1 > 0.0 && value >= item.threshold1 => &item.threshold1_color,
        _ => &item.style.color,
    };
    hashed(color)
}
