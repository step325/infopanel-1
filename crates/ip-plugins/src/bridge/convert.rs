//! The DTOs of the host as readings of the store (`PluginHostConnection.cs:462-573`).

use std::sync::Arc;

use ip_sensors::{Cell, Numbers, Reading, Table, Value};

use crate::{Entry, EntryUpdate, Kind, SensorValue, TableCell, TableValue};

fn text(value: Option<&str>) -> Arc<str> {
    value.unwrap_or_default().into()
}

fn numbers(value: &SensorValue) -> Numbers {
    Numbers {
        now: f64::from(value.value),
        min: f64::from(value.value_min),
        max: f64::from(value.value_max),
        average: Some(f64::from(value.value_avg)),
    }
}

fn cell(cell: &TableCell) -> Cell {
    match (cell.kind, &cell.sensor_value) {
        (Kind::Sensor, Some(value)) => Cell::Number {
            numbers: numbers(value),
            unit: text(cell.sensor_unit.as_deref()),
        },
        _ => Cell::Text(text(cell.text_value.as_deref())),
    }
}

/// Cells beyond the columns are dropped, as the original does.
fn table(value: &TableValue) -> Arc<Table> {
    let row = |row: &Vec<TableCell>| row.iter().take(value.columns.len()).map(cell).collect();
    Arc::new(Table {
        columns: value
            .columns
            .iter()
            .map(|name| name.as_str().into())
            .collect(),
        rows: value.rows.iter().map(row).collect(),
        default_format: value.default_format.as_str().into(),
    })
}

/// The reading of an entry at load. Data of an unknown kind is a text, as in the original.
/// A plugin does not say what quantity it measures.
pub(super) fn reading(entry: &Entry) -> Reading {
    let mut unit = text(None);
    let value = match entry.kind {
        Kind::Sensor => {
            let sensor = entry.sensor_value.clone().unwrap_or_default();
            unit = text(sensor.unit.as_deref());
            Value::Number(numbers(&sensor))
        }
        Kind::Table => Value::Table(entry.table_value.as_ref().map(table).unwrap_or_default()),
        Kind::Text | Kind::Other => Value::Text(text(entry.text_value.as_deref())),
    };
    Reading {
        name: entry.name.as_str().into(),
        kind: text(None),
        unit,
        value,
    }
}

/// Puts the new value in `reading`; `false` when the update has none of its kind.
pub(super) fn apply(reading: &mut Reading, update: &EntryUpdate) -> bool {
    match (&mut reading.value, update.kind) {
        (Value::Number(held), Kind::Sensor) => {
            let Some(new) = &update.sensor_value else {
                return false;
            };
            *held = numbers(new);
            // The original keeps the unit of the load (`:389-393`).
            reading.unit = text(new.unit.as_deref());
        }
        (Value::Text(held), Kind::Text) => {
            let Some(new) = &update.text_value else {
                return false;
            };
            *held = new.as_str().into();
        }
        (Value::Table(held), Kind::Table) => {
            let Some(new) = &update.table_value else {
                return false;
            };
            *held = table(new);
        }
        _ => return false,
    }
    true
}
