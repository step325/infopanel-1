//! Reading the tables printed by `tools/oracle/eval` and publishing their readings.

// Each test binary uses only part of this module.
#![allow(dead_code)]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use ip_eval::Locale;
use ip_model::{SensorBinding, SensorType};
use ip_sensors::{
    BlockKey, Cell, HwInfoKey, Numbers, Reading, SensorId, SensorStore, Snapshot, Table, Value,
};

/// One line of a table, its fields found by column name.
pub struct Row<'a> {
    names: Arc<Vec<&'a str>>,
    fields: Vec<String>,
}

impl Row<'_> {
    pub fn text(&self, name: &str) -> &str {
        let at = self.names.iter().position(|n| *n == name);
        &self.fields[at.unwrap_or_else(|| panic!("no column {name}"))]
    }

    pub fn number(&self, name: &str) -> f64 {
        number(self.text(name))
    }

    pub fn int(&self, name: &str) -> i32 {
        self.text(name).parse().unwrap()
    }

    pub fn flag(&self, name: &str) -> bool {
        self.text(name) == "1"
    }
}

pub fn number(text: &str) -> f64 {
    text.parse().unwrap()
}

pub fn rows(table: &str) -> Vec<Row<'_>> {
    let mut lines = table.split('\n').filter(|line| !line.is_empty());
    let names = Arc::new(lines.next().unwrap().split('\t').collect::<Vec<_>>());
    let row = |line: &str| Row {
        names: Arc::clone(&names),
        fields: line.split('\t').map(unescape).collect(),
    };
    lines.map(row).collect()
}

fn unescape(field: &str) -> String {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next().unwrap() {
            't' => '\t',
            'n' => '\n',
            'r' => '\r',
            'v' => '\u{b}',
            'f' => '\u{c}',
            '0' => '\0',
            other => other,
        });
    }
    out
}

pub fn locale(name: &str) -> Locale {
    match name {
        "invariant" => Locale::INVARIANT,
        "en-US" => Locale::EN_US,
        "it-IT" => Locale::IT_IT,
        other => panic!("unknown culture {other}"),
    }
}

/// The binding every test reading is published under, for one source.
pub fn binding(source: &str) -> SensorBinding {
    SensorBinding {
        sensor_type: match source {
            "libre" => SensorType::Libre,
            "plugin" => SensorType::Plugin,
            _ => SensorType::HwInfo,
        },
        id: 1,
        instance: 2,
        entry_id: 3,
        libre_sensor_id: "s".to_owned(),
        plugin_sensor_id: "s".to_owned(),
        ..SensorBinding::default()
    }
}

pub fn sensor_id(source: &str) -> SensorId {
    match source {
        "libre" => SensorId::Libre("s".into()),
        "plugin" => SensorId::Plugin("s".into()),
        _ => SensorId::HwInfo(HwInfoKey {
            remote: HwInfoKey::LOCAL,
            id: 1,
            instance: 2,
            entry: 3,
        }),
    }
}

/// A store holding one reading, or none.
pub fn publish(source: &str, unit: &str, value: Option<Value>) -> Arc<Snapshot> {
    let store = SensorStore::new();
    if let Some(value) = value {
        let reading = Reading {
            name: "n".into(),
            kind: "k".into(),
            unit: unit.into(),
            value,
        };
        store.publish(BlockKey::Libre, vec![(sensor_id(source), reading)]);
    }
    store.snapshot()
}

pub fn measure(min: f64, max: f64, average: Option<f64>, now: f64) -> Value {
    Value::Number(Numbers {
        now,
        min,
        max,
        average,
    })
}

/// A cell of the oracle: `t:text` or `n:number:unit`; the numbers are floats there.
pub fn cell(text: &str) -> Cell {
    let parts: Vec<&str> = text.split(':').collect();
    if parts[0] == "t" {
        return Cell::Text(parts[1].into());
    }
    let now = f64::from(parts[1].parse::<f32>().unwrap());
    Cell::Number {
        numbers: Numbers {
            now,
            min: 0.0,
            max: 0.0,
            average: None,
        },
        unit: parts[2].into(),
    }
}

/// A plugin table with the given rows, cells separated by `|`.
pub fn table(columns: usize, rows: &[&str]) -> Value {
    Value::Table(Arc::new(Table {
        columns: (0..columns).map(|c| format!("Col {c}").into()).collect(),
        rows: rows
            .iter()
            .map(|row| row.split('|').map(cell).collect())
            .collect(),
        default_format: "0:10".into(),
    }))
}

/// The reading of a row with `source`, `kind`, `unit`, `min`, `max`, `avg`, `now`, `text`.
pub fn row_snapshot(row: &Row<'_>) -> Arc<Snapshot> {
    let source = row.text("source");
    let value = match row.text("kind") {
        "none" => None,
        "text" => Some(Value::Text(row.text("text").into())),
        "cells" => {
            let cells = row.text("text");
            let count = cells.split('|').filter(|c| !c.is_empty()).count();
            let rows: &[&str] = if count == 0 { &[] } else { &[cells] };
            Some(table(count, rows))
        }
        _ => {
            let average = (source != "libre").then(|| row.number("avg"));
            let (min, max) = (row.number("min"), row.number("max"));
            Some(measure(min, max, average, row.number("now")))
        }
    };
    publish(source, row.text("unit"), value)
}
