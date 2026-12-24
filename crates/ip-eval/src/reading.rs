//! The reading of the sensor an item shows, seen as the C# `SensorReading`.

use std::borrow::Cow;

use ip_dotnet::{NumberFormat, format_number, math};
use ip_model::{SensorBinding, SensorType, SensorValueType};
use ip_sensors::{HwInfoKey, Numbers, Reading, SensorId, Snapshot, Value};

use crate::Locale;

/// The identity of the sensor an item is bound to; `None` for a source nobody knows.
pub fn sensor_id(binding: &SensorBinding) -> Option<SensorId> {
    Some(match binding.sensor_type {
        SensorType::HwInfo => SensorId::HwInfo(HwInfoKey {
            remote: binding.hw_info_remote_index,
            id: binding.id,
            instance: binding.instance,
            entry: binding.entry_id,
        }),
        SensorType::Libre => SensorId::Libre(binding.libre_sensor_id.as_str().into()),
        SensorType::Plugin => SensorId::Plugin(binding.plugin_sensor_id.as_str().into()),
        // The Linux port saves the id of a kernel sensor in `LibreSensorId`.
        SensorType::Hwmon => SensorId::Hwmon(binding.libre_sensor_id.as_str().into()),
        SensorType::Unknown(_) => return None,
    })
}

/// The reading of the sensor of an item, if anybody publishes it.
pub(crate) fn find<'a>(binding: &SensorBinding, snapshot: &'a Snapshot) -> Option<&'a Reading> {
    snapshot.get(&sensor_id(binding)?)
}

/// The number `value_type` asks for. Texts and tables have 0 in all four.
pub(crate) fn selected(reading: &Reading, value_type: &SensorValueType) -> f64 {
    let Value::Number(numbers) = &reading.value else {
        return 0.0;
    };
    match value_type {
        SensorValueType::Min => numbers.min,
        SensorValueType::Max => numbers.max,
        // LibreHardwareMonitor has no average, and the C# shows 0.
        SensorValueType::Average => numbers.average.unwrap_or(0.0),
        SensorValueType::Now | SensorValueType::Unknown(_) => numbers.now,
    }
}

/// `SensorReading.ValueText`: the text of a plugin, or the first row of its table.
pub(crate) fn value_text<'a>(reading: &'a Reading, locale: &Locale) -> Option<Cow<'a, str>> {
    match &reading.value {
        Value::Number(_) => None,
        Value::Text(text) => Some(Cow::Borrowed(&**text)),
        Value::Table(table) => {
            let number = |numbers: &Numbers, unit: &str| plugin_number(numbers.now, unit, locale);
            Some(Cow::Owned(table.summary(number)))
        }
    }
}

/// `ProxyPluginSensor.ToString()`: the text of a number in a plugin table.
pub(crate) fn plugin_number(value: f64, unit: &str, locale: &Locale) -> String {
    let rounded = math::round_digits(value, 1).unwrap_or(value);
    if unit == "%" && rounded == 100.0 {
        return "100%".to_owned();
    }
    if unit == "%" && rounded == 0.0 {
        return "0%".to_owned();
    }
    let format = NumberFormat::Fixed(Some(1));
    let number = format_number(rounded, &format, &locale.numbers);
    format!("{number}{unit}")
}
