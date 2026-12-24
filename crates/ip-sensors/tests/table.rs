//! The plugin table. The expected summaries are observed from `tools/oracle/plugin-table`,
//! which compiles the C# `ProxyPluginTable.ToString` as it is.

use std::sync::Arc;

use ip_sensors::{Cell, Numbers, Reading, Table, Value};

fn text(value: &str) -> Cell {
    Cell::Text(value.into())
}

fn number(now: f64, unit: &str) -> Cell {
    let numbers = Numbers {
        now,
        min: 0.0,
        max: 0.0,
        average: Some(0.0),
    };
    Cell::Number {
        numbers,
        unit: unit.into(),
    }
}

fn table(columns: &[&str], rows: Vec<Vec<Cell>>) -> Table {
    Table {
        columns: columns.iter().map(|&c| c.into()).collect(),
        rows,
        default_format: "0:10".into(),
    }
}

/// Stands for the number formatting, which is not done in this crate. It gives what the
/// oracle printed for these two cells.
fn printed(numbers: &Numbers, unit: &str) -> String {
    match (numbers.now, unit) {
        (45.25, "°C") => "45.2°C".to_owned(),
        (100.0, "%") => "100%".to_owned(),
        other => format!("unexpected {other:?}"),
    }
}

#[test]
fn the_summary_joins_the_cells_of_the_first_row() {
    let first = vec![text("game.exe"), number(45.25, "°C"), number(100.0, "%")];
    let other = vec![text("other"), number(1.0, "°C"), number(2.0, "%")];
    let table = table(&["Process", "CPU", "Load"], vec![first, other]);

    assert_eq!(table.summary(printed), "game.exe, 45.2°C, 100%");
}

#[test]
fn the_summary_follows_the_columns_and_is_a_dash_without_rows() {
    let cases = [
        (table(&["a", "b"], vec![]), "-"),
        (table(&["a", "b", "c"], vec![vec![text("x")]]), "x, , "),
        (table(&["a"], vec![vec![text("x"), text("extra")]]), "x"),
        (table(&["a", "b"], vec![vec![text(""), text("")]]), ", "),
        (table(&[], vec![]), "-"),
        (table(&[], vec![vec![]]), ""),
    ];

    for (table, expected) in cases {
        assert_eq!(table.summary(printed), expected, "{table:?}");
    }
}

#[test]
fn a_table_has_no_current_value() {
    let reading = Reading {
        name: "Processes".into(),
        kind: "Table".into(),
        unit: "".into(),
        value: Value::Table(Arc::new(table(&["a"], vec![vec![number(1.0, "%")]]))),
    };

    assert_eq!(reading.now(), None);
}
