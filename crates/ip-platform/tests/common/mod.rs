//! The table written by tools/oracle/monitors: what the original code, run unedited on
//! .NET, does with a few sets of monitors.

#![allow(dead_code, clippy::unwrap_used)]

use ip_platform::{Monitor, Rect};

const TABLE: &str = include_str!("../data/monitors.tsv");

/// The rows of one kind, without the kind.
pub fn rows(kind: &str) -> Vec<Vec<&'static str>> {
    let rows: Vec<Vec<&str>> = TABLE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == kind)
        .map(|cells| cells[1..].to_vec())
        .collect();
    assert!(!rows.is_empty(), "no {kind} row");
    rows
}

pub fn number(cell: &str) -> i32 {
    cell.parse().unwrap()
}

/// A monitor at 96 DPI whose working area is all of it.
pub fn monitor(name: &str, x: i32, y: i32, width: i32, height: i32) -> Monitor {
    let bounds = Rect {
        x,
        y,
        width,
        height,
    };
    Monitor {
        device_name: name.to_owned(),
        friendly_name: None,
        bounds,
        work_area: bounds,
        dpi: 96,
        primary: false,
    }
}

/// The monitors of a layout, in the order the system gave them.
pub fn layout(name: &str) -> Vec<Monitor> {
    if name == "none" {
        return Vec::new();
    }
    rows("monitor")
        .into_iter()
        .filter(|cells| cells[0] == name)
        .map(|cells| {
            let [x, y, width, height] = [3, 4, 5, 6].map(|at| number(cells[at]));
            let mut found = monitor(cells[1], x, y, width, height);
            found.friendly_name = Some(cells[2].to_owned()).filter(|name| !name.is_empty());
            found.primary = cells[7] == "1";
            found
        })
        .collect()
}
