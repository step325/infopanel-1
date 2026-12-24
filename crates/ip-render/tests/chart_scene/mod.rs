//! A frame of 100 by 40 on black with a bar, a graph or a donut in its corner.

#![allow(dead_code, clippy::unwrap_used)]

use std::time::Duration;

use ip_eval::Locale;
use ip_model::{BarItem, DisplayItem, DonutItem, GraphItem, Profile};
use ip_render::{Rendered, Renderer};
use ip_sensors::{History, Snapshot};

use crate::chart_common::{number, snapshot};
use crate::common::context;

pub const RED: [u8; 4] = [0, 0, 255, 255];

pub fn bar(sensor: &str) -> BarItem {
    let mut item = BarItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.binding.plugin_sensor_id = sensor.to_owned();
    item.binding.sensor_type = ip_model::SensorType::Plugin;
    (item.chart.width, item.chart.height) = (100, 10);
    item.chart.frame = false;
    item.chart.background_color = "#FF000000".to_owned();
    item.chart.color = "#FFFF0000".to_owned();
    item.gradient = false;
    item
}

pub fn graph(sensor: &str) -> GraphItem {
    let mut item = GraphItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.binding = bar(sensor).binding;
    (item.chart.width, item.chart.height) = (40, 20);
    item
}

pub fn donut(sensor: &str) -> DonutItem {
    let mut item = DonutItem::default();
    (item.base.x, item.base.y) = (0, 0);
    item.binding = bar(sensor).binding;
    (item.chart.width, item.chart.height) = (40, 40);
    item
}

pub struct Scene {
    pub renderer: Renderer,
    pub history: History,
    pub snapshot: std::sync::Arc<Snapshot>,
    pub now: Duration,
    pub preview: bool,
}

impl Scene {
    pub fn new(history: History, values: &[(&str, f64)]) -> Self {
        let values = values.iter().map(|&(n, v)| (n.to_owned(), number(v)));
        Self {
            renderer: Renderer::new(),
            history,
            snapshot: snapshot(values),
            now: Duration::ZERO,
            preview: true,
        }
    }

    pub fn draw(&mut self, items: &[DisplayItem]) -> Rendered {
        let profile = Profile {
            width: 100,
            height: 40,
            background_color: "#FF000000".to_owned(),
            ..Profile::default()
        };
        let locale = Locale::INVARIANT;
        let mut frame_context = context(&self.snapshot, &locale);
        frame_context.charts.history = &self.history;
        frame_context.charts.now = self.now;
        frame_context.charts.preview = self.preview;
        self.renderer
            .render(&profile, items, &frame_context)
            .unwrap()
    }

    /// The pixel at a place, as blue, green, red, alpha.
    pub fn pixel(&mut self, items: &[DisplayItem], x: usize, y: usize) -> [u8; 4] {
        let data = self.draw(items).frame.data().to_vec();
        let at = (y * 100 + x) * 4;
        [data[at], data[at + 1], data[at + 2], data[at + 3]]
    }

    pub fn bytes(&mut self, items: &[DisplayItem]) -> Vec<u8> {
        let rendered = self.draw(items);
        assert!(rendered.failures.is_empty(), "{:?}", rendered.failures);
        rendered.frame.data().to_vec()
    }

    /// Pixels of the first row that the bar has filled.
    pub fn filled(&mut self, items: &[DisplayItem]) -> usize {
        let data = self.bytes(items);
        let row = data[..400].as_chunks::<4>().0;
        row.iter().filter(|pixel| pixel[2] > 127).count()
    }
}
