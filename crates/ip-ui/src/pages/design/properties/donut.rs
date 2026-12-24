//! The properties of a donut (`DonutProperties.xaml`), which has no thresholds: the
//! original draws none for it.

use eframe::egui::Ui;
use ip_model::{DisplayItem, DonutItem};

use super::chart::{self, At, Half};
use super::sensor;
use crate::number::Rule;
use crate::text::{charts as text, properties};
use crate::widgets::{color_field, slider};

fn ring(ui: &mut Ui, at: At, item: &DonutItem) {
    // `Radius` sets both sides to twice itself, which they refuse at zero and below.
    let rule = Rule::size(i32::MAX / 2).large(1.0);
    let radius = item.radius().into();
    chart::number(ui, at, text::RADIUS, rule, radius, |item, v| {
        if let DisplayItem::Donut(donut) = item {
            let side = (v as i32).saturating_mul(2);
            (donut.chart.width, donut.chart.height) = (side, side);
        }
    });
    let rule = Rule::size(i32::MAX).large(1.0);
    let thickness = item.thickness.into();
    chart::number(ui, at, text::THICKNESS, rule, thickness, |item, v| {
        if let DisplayItem::Donut(donut) = item {
            donut.thickness = v as i32;
        }
    });
}

pub(super) fn show(ui: &mut Ui, at: At, item: &mut DonutItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => {
            ring(ui, at, item);
            color_field(ui, text::DONUT_COLOR, &mut item.chart.color);
            chart::frame_and_background(ui, &mut item.chart);
            slider(ui, text::SPAN, &mut item.span, 1..=360);
            slider(
                ui,
                properties::ROTATION,
                &mut item.base.rotation,
                -180..=180,
            );
        }
        Half::Second => {
            sensor::bound(ui, &item.binding);
            chart::range(ui, at, &mut item.chart, 1.0);
        }
    });
}
