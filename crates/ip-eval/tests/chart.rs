//! Graphs, bars and donuts frame after frame, against what `GraphDraw.Run` of the original
//! draws (`tools/oracle/eval`, observed). One sample is taken at every frame but the first.

mod common;

use std::time::Duration;

use common::{Row, binding, measure, number, publish, rows};
use ip_eval::{ChartFrame, ChartMotion, GraphPoint, Level, bar_value, donut_value, graph_values};
use ip_model::{BarItem, ChartProperties, DonutItem, GraphItem, GraphType};
use ip_sensors::History;

const TABLE: &str = include_str!("data/chart.tsv");

fn chart(row: &Row<'_>) -> ChartProperties {
    let threshold = |name| Some(row.text(name)).filter(|t| !t.is_empty()).map(number);
    ChartProperties {
        min_value: row.int("min"),
        max_value: row.int("max"),
        auto_value: row.flag("auto"),
        width: row.int("width"),
        height: row.int("height"),
        color: "#000000".to_owned(),
        threshold: threshold("threshold1"),
        threshold_color: "#000001".to_owned(),
        threshold2: threshold("threshold2"),
        threshold2_color: "#000002".to_owned(),
        ..ChartProperties::default()
    }
}

fn digit(level: Level) -> u8 {
    match level {
        Level::Base => 0,
        Level::First => 1,
        Level::Second => 2,
    }
}

/// The paths of a line graph: the geometry of the renderer, as the C# computes it.
fn line(item: &GraphItem, points: &[GraphPoint], by_level: bool) -> String {
    let (width, height) = (item.chart.width, f64::from(item.chart.height as f32));
    let xy: Vec<String> = points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let x = width - i as i32 * item.step;
            let y = (height - (p.height + f64::from(item.thickness) / 2.0)) as i32;
            format!("{x},{y}")
        })
        .collect();
    if !by_level {
        return format!("0:{}", xy.join(" "));
    }
    let mut runs = Vec::new();
    let mut start = 0;
    while start + 1 < points.len() {
        let level = points[start].level;
        let mut end = start + 1;
        while end + 1 < points.len() && points[end].level == level {
            end += 1;
        }
        runs.push(format!("{}:{}", digit(level), xy[start..=end].join(" ")));
        start = end;
    }
    // With a single point there is no run, and nothing is drawn.
    if runs.is_empty() {
        return "-".to_owned();
    }
    runs.join("|")
}

fn histogram(item: &GraphItem, points: &[GraphPoint]) -> String {
    let step = item.thickness + item.step.max(1) + 2;
    let columns = points.iter().enumerate().map(|(i, p)| {
        let x = item.chart.width - item.thickness - 2 - i as i32 * step;
        let tall = p.height as i32;
        let top = item.chart.height - tall - 1;
        format!("{}:{x},{top},{},{tall}", digit(p.level), item.thickness)
    });
    columns.collect::<Vec<_>>().join("|")
}

/// The rectangle of Skia is made of `f32`, filled from the left or the bottom.
fn bar(item: &BarItem, frame: &ChartFrame<'_>, motion: &mut ChartMotion) -> String {
    let bar = bar_value(item, frame, motion);
    if bar.length <= 0.0 {
        return "-".to_owned();
    }
    let (width, height) = (item.chart.width as f32, item.chart.height as f32);
    let fill = bar.length as f32;
    let (wide, tall) = if height > width {
        (width, height - (height - fill.min(height)))
    } else {
        (fill.min(width), height)
    };
    let (wide, tall) = (f64::from(wide), f64::from(tall));
    format!("{}:{wide}:{tall}", &bar.color[bar.color.len() - 1..])
}

fn graph(item: &GraphItem, frame: &ChartFrame<'_>, motion: &mut ChartMotion) -> String {
    match graph_values(item, frame, motion) {
        None => "-".to_owned(),
        Some(g) if item.graph_type == GraphType::Histogram => histogram(item, &g.points),
        Some(g) => line(item, &g.points, g.by_level),
    }
}

/// What the case of a row draws at one frame, written as the oracle writes it.
fn drawn(row: &Row<'_>, frame: &ChartFrame<'_>, motion: &mut ChartMotion) -> String {
    let (binding, chart) = (binding("hwinfo"), chart(row));
    let (thickness, step) = (row.int("thickness"), row.int("step"));
    let graph_type = match row.text("kind") {
        "histogram" => GraphType::Histogram,
        _ => GraphType::Line,
    };
    match row.text("kind") {
        "bar" => {
            let item = BarItem {
                binding,
                chart,
                ..BarItem::default()
            };
            bar(&item, frame, motion)
        }
        "donut" => {
            let item = DonutItem {
                binding,
                chart,
                thickness,
                ..DonutItem::default()
            };
            donut_value(&item, frame, motion).map_or("-".to_owned(), |v| v.to_string())
        }
        _ => {
            let item = GraphItem {
                binding,
                chart,
                graph_type,
                thickness,
                step,
                ..GraphItem::default()
            };
            graph(&item, frame, motion)
        }
    }
}

/// The numbers of a bar frame as Rust prints them: .NET and Rust can end the shortest
/// text of the same `f64` with a different digit.
fn reprinted(frame: &str) -> String {
    let parts = frame.split(':').enumerate();
    let part = |(i, p): (usize, &str)| {
        if i == 0 {
            p.to_owned()
        } else {
            number(p).to_string()
        }
    };
    parts.map(part).collect::<Vec<_>>().join(":")
}

#[test]
fn charts_draw_what_the_original_draws() {
    for (case, row) in rows(TABLE).iter().enumerate() {
        let history = History::new(Duration::from_secs(1));
        let mut motion = ChartMotion::default();
        let frames: Vec<&str> = row.text("frames").split(';').collect();
        for (k, value) in row.text("values").split(' ').enumerate() {
            let now = Duration::from_secs(2 * k as u64);
            let value = measure(0.0, 0.0, None, number(value));
            let snapshot = publish("hwinfo", "", Some(value));
            history.sample_if_due(now, &snapshot);
            let frame = ChartFrame {
                snapshot: &snapshot,
                history: &history,
                now,
                frame_rate: row.int("frame_rate"),
                preview: false,
            };
            let got = drawn(row, &frame, &mut motion);
            let expected = if row.text("kind") == "bar" {
                reprinted(frames[k])
            } else {
                frames[k].to_owned()
            };
            assert_eq!(got, expected, "case {case} {} frame {k}", row.text("kind"));
        }
    }
}
