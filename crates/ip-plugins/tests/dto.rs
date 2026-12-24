//! Tolerant reading of the DTOs. Deduced: the recordings only show what this host writes.

#![allow(clippy::unwrap_used)]

mod common;

use ip_plugins::{ConfigProperty, ConfigType, Entry, Kind, SensorValue};

#[test]
fn explicit_nulls_and_missing_fields_take_the_defaults_of_the_csharp_classes() {
    let entry: Entry = serde_json::from_str(
        r#"{"Id":null,"Name":null,"Type":null,"SensorValue":null,"Extra":[1]}"#,
    )
    .unwrap();
    assert_eq!((entry.id.as_str(), entry.kind), ("", Kind::Other));
    assert!(entry.sensor_value.is_none());
    let property: ConfigProperty =
        serde_json::from_str(r#"{"Options":["a",null],"MaxValue":null}"#).unwrap();
    assert_eq!(property.options.unwrap(), ["a", ""]);
    assert_eq!(
        (property.kind, property.max_value),
        (ConfigType::String, None)
    );
}

/// As the app's settings page does with a type it does not know.
#[test]
fn an_unknown_type_of_setting_is_a_text() {
    let property: ConfigProperty = serde_json::from_str(r#"{"Type":"Color"}"#).unwrap();
    assert_eq!(property.kind, ConfigType::String);
}

/// Going through `f64` first would round twice and give the neighbouring `f32`.
#[test]
fn a_float_is_rounded_once() {
    let value: SensorValue = serde_json::from_str(r#"{"Value":7.038531E-26}"#).unwrap();
    assert_eq!(
        value.value.to_bits(),
        "7.038531e-26".parse::<f32>().unwrap().to_bits()
    );
}

#[test]
fn a_text_that_is_not_a_special_number_is_refused() {
    for bad in [
        r#"{"Value":"12"}"#,
        r#"{"Value":"inf"}"#,
        r#"{"Value":true}"#,
    ] {
        assert!(serde_json::from_str::<SensorValue>(bad).is_err(), "{bad}");
    }
}
