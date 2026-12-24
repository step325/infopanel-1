//! The rules of sensor items that are choices of this port, or that need no oracle.

mod common;

use common::{binding, measure, publish, table};
use ip_eval::{Locale, sensor_color, sensor_id, sensor_text};
use ip_model::{SensorItem, SensorType};
use ip_sensors::{SensorId, Value};

fn item(source: &str) -> SensorItem {
    SensorItem {
        binding: binding(source),
        ..SensorItem::default()
    }
}

/// Observed: the C# shows `123GB` here (`double.TryParse` of `12,3`, invariant).
#[test]
fn the_thousands_separator_keeps_the_decimals_of_a_comma_culture() {
    let mut item = item("hwinfo");
    item.show_thousands_separator = true;
    let snapshot = publish("hwinfo", "GB", Some(measure(0.0, 0.0, None, 1234.34)));
    assert_eq!(sensor_text(&item, &snapshot, &Locale::IT_IT), "1,234.3GB");
}

/// Deduced: the model keeps the color as the file has it, the C# setter adds `#`.
#[test]
fn a_color_without_hash_gets_one() {
    let mut item = item("hwinfo");
    item.style.color = "FF0000".to_owned();
    let missing = publish("hwinfo", "", None);
    assert_eq!(sensor_color(&item, &missing), "#FF0000");
    item.threshold1 = 1.0;
    item.threshold1_color = "00FF00".to_owned();
    let present = publish("hwinfo", "", Some(measure(0.0, 0.0, None, 5.0)));
    assert_eq!(sensor_color(&item, &present), "#00FF00");
}

#[test]
fn each_source_names_its_sensor() {
    let mut item = item("libre");
    assert_eq!(sensor_id(&item.binding), Some(SensorId::Libre("s".into())));
    item.binding.sensor_type = SensorType::Hwmon;
    assert_eq!(sensor_id(&item.binding), Some(SensorId::Hwmon("s".into())));
    item.binding.sensor_type = SensorType::Unknown("Aida".to_owned());
    assert_eq!(sensor_id(&item.binding), None);
    let snapshot = publish("libre", "%", Some(measure(0.0, 0.0, None, 1.0)));
    assert_eq!(sensor_text(&item, &snapshot, &Locale::INVARIANT), "-");
}

/// Observed: a table bound to a sensor item reads as the cells of its first row.
#[test]
fn a_table_reads_as_its_first_row() {
    let item = item("plugin");
    let value = table(2, &["t:Disk|n:45.67:%", "t:other|n:1:%"]);
    let snapshot = publish("plugin", "", Some(value));
    assert_eq!(sensor_text(&item, &snapshot, &Locale::IT_IT), "Disk, 45,7%");
}

/// Observed: an empty text is not a text, and the item shows the number 0.
#[test]
fn an_empty_text_shows_zero() {
    let snapshot = publish("plugin", "", Some(Value::Text("".into())));
    let shown = sensor_text(&item("plugin"), &snapshot, &Locale::INVARIANT);
    assert_eq!(shown, "0");
}
