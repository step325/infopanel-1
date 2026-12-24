//! The properties of a graph (`GraphProperties.xaml`).

use eframe::egui::Ui;
use ip_model::{DisplayItem, GraphItem, GraphType};

use super::chart::{self, At, Half};
use super::sensor;
use crate::number::Rule;
use crate::text::{charts as text, properties};
use crate::widgets::{color_field, named, slider};

fn line(ui: &mut Ui, at: At, item: &mut GraphItem) {
    let kinds = [GraphType::Line, GraphType::Histogram];
    named(
        ui,
        text::TYPE,
        &mut item.graph_type,
        &kinds,
        GraphType::as_xml,
    );
    // Both refused at zero and below by the setters.
    let rule = Rule::size(i32::MAX);
    chart::number(ui, at, text::STEP, rule, item.step.into(), |item, v| {
        if let DisplayItem::Graph(graph) = item {
            graph.step = v as i32;
        }
    });
    let thickness = item.thickness.into();
    chart::number(ui, at, text::THICKNESS, rule, thickness, |item, v| {
        if let DisplayItem::Graph(graph) = item {
            graph.thickness = v as i32;
        }
    });
}

fn looks(ui: &mut Ui, at: At, item: &mut GraphItem) {
    chart::sizes(ui, at, &item.chart, 10.0);
    ui.checkbox(&mut item.chart.flip_x, text::FLIP);
    color_field(ui, text::GRAPH_COLOR, &mut item.chart.color);
    chart::switched(
        ui,
        text::FILL_GRAPH,
        &mut item.fill,
        text::FILL_COLOR,
        &mut item.fill_color,
    );
    chart::frame_and_background(ui, &mut item.chart);
    slider(
        ui,
        properties::ROTATION,
        &mut item.base.rotation,
        -180..=180,
    );
}

pub(super) fn show(ui: &mut Ui, at: At, item: &mut GraphItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => looks(ui, at, item),
        Half::Second => {
            sensor::bound(ui, &item.binding);
            line(ui, at, item);
            chart::range(ui, at, &mut item.chart, 10.0);
            chart::thresholds(ui, at, &mut item.chart);
        }
    });
}
