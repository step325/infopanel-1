//! Charts and tables against the PNG `tools/oracle/charts` draws with the original
//! `GraphDraw.cs`, `FillDonut` and `DrawTableSensorDisplay`. `scenes.rs` cannot hold
//! them: its frames have no sensors and no history.
//!
//! The budgets are what was measured plus a fifth. The geometry is that of the reference:
//! what differs are the edges of slanted and curved shapes, which the two builds of Skia
//! antialias differently (`engine.rs`: up to 41 levels with bare calls), and the hinting
//! of small glyphs in the tables (see `scenes.rs`). A column or a point in the wrong
//! place goes far over the worst channel allowed.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod chart_common;
mod common;

use std::fs;
use std::sync::Arc;

use chart_common::{history, snapshot};
use common::{Budget, context, data_in, full, mismatch, number, rows_in};
use ip_eval::Locale;
use ip_model::{Profile, read_display_items};
use ip_render::{Pixels, Renderer};
use ip_sensors::{Cell, History, Snapshot, Table, Value};

/// Scene, pixels allowed over the tolerance and worst channel allowed.
const BUDGETS: [(&str, usize, u8); 7] = [
    ("line", 2300, 48),
    ("thresholds", 1450, 48),
    ("histogram", 0, 2),
    ("bar", 24, 32),
    ("donut", 115, 64),
    ("table", 5200, 180),
    ("placed", 470, 80),
];

fn samples(row: &[String]) -> Vec<f64> {
    let text = row[2].as_str();
    text.split(',')
        .filter(|part| *part != "-")
        .map(number)
        .collect()
}

fn tables() -> Vec<(String, Value)> {
    let rows = rows_in("charts", "tables.tsv");
    let grouped = rows.chunk_by(|a, b| a[0] == b[0]);
    let table = |lines: &[Vec<String>]| {
        let cells = |line: &Vec<String>| line[1].split('|').map(str::to_owned).collect::<Vec<_>>();
        let columns = cells(&lines[0]).into_iter().map(Into::into).collect();
        let text = |text: String| Cell::Text(text.into());
        let body = lines[1..]
            .iter()
            .map(|line| cells(line).into_iter().map(text).collect());
        let table = Table {
            columns,
            rows: body.collect(),
            default_format: "".into(),
        };
        (lines[0][0].clone(), Value::Table(Arc::new(table)))
    };
    grouped.map(table).collect()
}

/// The readings and the samples of `sensors.tsv`, with the tables.
fn sensors() -> (Arc<Snapshot>, History) {
    let rows = rows_in("charts", "sensors.tsv");
    let series: Vec<_> = rows
        .iter()
        .map(|row| (row[0].as_str(), samples(row)))
        .collect();
    let series: Vec<(&str, &[f64])> = series.iter().map(|(n, s)| (*n, s.as_slice())).collect();
    let current = rows
        .iter()
        .filter(|row| row[1] != "-")
        .map(|row| (row[0].clone(), chart_common::number(number(&row[1]))));
    (snapshot(current.chain(tables())), history(&series))
}

fn render(row: &[String], renderer: &mut Renderer, data: &(Arc<Snapshot>, History)) -> Pixels {
    let profile = Profile {
        width: full(&row[1], &row[5]),
        height: full(&row[2], &row[5]),
        background_color: row[3].clone(),
        font_scale: number(&row[4]),
        ..Profile::default()
    };
    let bytes = fs::read(data_in("charts", &format!("{}.xml", row[0]))).unwrap();
    let mut items = read_display_items(&bytes).unwrap();
    items.normalize();
    let locale = Locale::INVARIANT;
    let mut frame_context = context(&data.0, &locale);
    frame_context.scale = number(&row[5]);
    frame_context.charts.history = &data.1;
    let rendered = renderer
        .render(&profile, &items.items, &frame_context)
        .unwrap();
    assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
    Pixels::from_frame(&rendered.frame).unwrap()
}

#[test]
fn every_chart_scene_looks_like_the_oracle_observed() {
    let data = sensors();
    let mut renderer = Renderer::new();
    let mut failed = Vec::new();
    let scenes = rows_in("charts", "scenes.tsv");
    assert_eq!(scenes.len(), BUDGETS.len());
    for row in &scenes {
        let name = &row[0];
        let actual = render(row, &mut renderer, &data);
        let found = BUDGETS.iter().find(|(scene, ..)| scene == name);
        let &(_, pixels, max_delta) = found.unwrap();
        let budget = Budget { pixels, max_delta };
        failed.extend(mismatch("charts", name, &actual, budget));
    }
    assert!(failed.is_empty(), "scenes that differ: {failed:?}");
}
