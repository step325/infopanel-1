//! What a sensor says about an image item.

use ip_model::{HttpImageItem, SensorImageItem};
use ip_sensors::Snapshot;

use crate::Locale;
use crate::reading::{find, selected, value_text};

/// `SensorImageDisplayItem.ShouldShow`: the raw value is within the two thresholds.
pub fn sensor_image_visible(item: &SensorImageItem, snapshot: &Snapshot) -> bool {
    find(&item.binding, snapshot).is_some_and(|reading| {
        let value = selected(reading, &item.binding.value_type);
        value >= item.threshold1 && value <= item.threshold2
    })
}

/// The address an HTTP image shows: the text of its sensor, `None` for a number or a
/// missing sensor.
pub fn http_image_address(
    item: &HttpImageItem,
    snapshot: &Snapshot,
    locale: &Locale,
) -> Option<String> {
    let reading = find(&item.binding, snapshot)?;
    value_text(reading, locale).map(|text| text.into_owned())
}
