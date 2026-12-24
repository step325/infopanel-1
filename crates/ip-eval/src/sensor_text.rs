//! The text of a sensor item (`SensorDisplayItem.EvaluateText`).

use ip_dotnet::{NumberFormat, format_number, to_lower};
use ip_model::SensorItem;
use ip_sensors::{Reading, Snapshot};

use crate::Locale;
use crate::reading::{find, selected, value_text};
use crate::scale::scale;
use crate::thousands::{group_number, group_text};

/// The value of a reading with the modifiers of the item, before any scaling.
pub(crate) fn modified(item: &SensorItem, reading: &Reading) -> f64 {
    let mut value = selected(reading, &item.binding.value_type);
    let factor = item.multiplication_modifier;
    value = if !item.division_toggle {
        value * factor + item.addition_modifier
    } else if factor != 0.0 {
        value / factor + item.addition_modifier
    } else {
        value + item.addition_modifier
    };
    if item.absolute_addition {
        value.abs()
    } else {
        value
    }
}

/// Decimals of a value that was not scaled, from the unit of the sensor.
fn decimals_of(unit: &str, locale: &Locale) -> u32 {
    match to_lower(unit, &locale.name).as_str() {
        "gb" => 1,
        "kb/s" | "mb/s" | "mbar/min" | "mbar" => 2,
        "v" => 3,
        _ => 0,
    }
}

/// The number as text, with the unit it now has.
fn number_text(item: &SensorItem, reading: &Reading, locale: &Locale) -> (String, String) {
    let mut unit = shown_unit(item, reading).to_owned();
    let mut value = modified(item, reading);
    let scaled = item.auto_scale.then(|| scale(value, &unit)).flatten();
    let auto_scaled = scaled.is_some();
    if let Some((scaled, scaled_unit)) = scaled {
        (value, unit) = (scaled, scaled_unit);
    }
    let decimals = if item.override_precision {
        match item.precision {
            1 => 1,
            2 => 2,
            3 => 3,
            _ => {
                value = value.floor();
                0
            }
        }
    } else if auto_scaled {
        match value.abs() {
            small if small < 10.0 => 2,
            medium if medium < 100.0 => 1,
            _ => 0,
        }
    } else {
        decimals_of(&reading.unit, locale)
    };
    let format = NumberFormat::Pattern {
        integer_digits: 1,
        min_decimals: decimals,
        max_decimals: decimals,
    };
    (format_number(value, &format, &locale.numbers), unit)
}

fn shown_unit<'a>(item: &'a SensorItem, reading: &'a Reading) -> &'a str {
    if item.override_unit {
        &item.unit
    } else {
        &reading.unit
    }
}

/// The text of the item; `-` when its sensor is not there.
pub fn sensor_text(item: &SensorItem, snapshot: &Snapshot, locale: &Locale) -> String {
    let Some(reading) = find(&item.binding, snapshot) else {
        return "-".to_owned();
    };
    // An empty text is not a text: the item shows the number, which is 0.
    let given = value_text(reading, locale).filter(|text| !text.is_empty());
    let (mut text, unit) = match given {
        Some(text) => {
            let text = if item.show_thousands_separator {
                group_text(&text)
            } else {
                text.into_owned()
            };
            (text, shown_unit(item, reading).to_owned())
        }
        None => {
            let (text, unit) = number_text(item, reading, locale);
            if item.show_thousands_separator {
                (group_number(text, locale), unit)
            } else {
                (text, unit)
            }
        }
    };
    if item.show_unit {
        // The space stays even before an empty unit, and counts in the measured width.
        if item.separate_unit_with_space {
            text.push(' ');
        }
        text.push_str(&unit);
    }
    if item.show_name {
        text = format!("{} {text}", item.base.name);
    }
    text
}
