//! The properties of a bar (`BarProperties.xaml`); its sizes and range step by 1 with
//! PageUp and PageDown too (`LargeChange="1"`).

use eframe::egui::Ui;
use ip_model::{BarItem, DisplayItem};

use super::chart::{self, At, Half};
use super::sensor;
use crate::number::Rule;
use crate::text::{charts as text, properties};
use crate::widgets::{color_field, slider};

fn looks(ui: &mut Ui, at: At, item: &mut BarItem) {
    chart::sizes(ui, at, &item.chart, 1.0);
    // The original sets no limit.
    let rule = Rule::whole(i32::MIN, i32::MAX).large(1.0);
    let radius = item.corner_radius.into();
    chart::number(ui, at, text::CORNER_RADIUS, rule, radius, |item, v| {
        if let DisplayItem::Bar(bar) = item {
            bar.corner_radius = v as i32;
        }
    });
    color_field(ui, text::BAR_COLOR, &mut item.chart.color);
    chart::frame_and_background(ui, &mut item.chart);
    chart::switched(
        ui,
        text::SHOW_GRADIENT,
        &mut item.gradient,
        text::GRADIENT_COLOR,
        &mut item.gradient_color,
    );
}

pub(super) fn show(ui: &mut Ui, at: At, item: &mut BarItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => looks(ui, at, item),
        Half::Second => {
            ui.checkbox(&mut item.chart.flip_x, text::FLIP);
            sensor::bound(ui, &item.binding);
            chart::range(ui, at, &mut item.chart, 1.0);
            chart::thresholds(ui, at, &mut item.chart);
            slider(
                ui,
                properties::ROTATION,
                &mut item.base.rotation,
                -180..=180,
            );
        }
    });
}
