//! The properties of a gauge (`CustomProperties.xaml`): the range of its sensor, how it
//! is drawn and its images.

mod images;
mod picks;
mod preview;

use eframe::egui::Ui;
use ip_model::{DisplayItem, GaugeItem};

use super::chart::{self, At, Half};
use crate::number::Rule;
use crate::pages::Screen;
use crate::text::{media as text, properties};
use crate::widgets::slider;

pub(crate) use picks::Picks;

fn range(ui: &mut Ui, at: At, item: &GaugeItem) {
    let rule = Rule::new(f64::MIN, f64::MAX).decimals(3);
    chart::number(ui, at, text::MIN_VALUE, rule, item.min_value, |item, v| {
        if let DisplayItem::Gauge(gauge) = item {
            gauge.min_value = v;
        }
    });
    chart::number(ui, at, text::MAX_VALUE, rule, item.max_value, |item, v| {
        if let DisplayItem::Gauge(gauge) = item {
            gauge.max_value = v;
        }
    });
}

fn sizes(ui: &mut Ui, at: At, item: &GaugeItem) {
    // The original sets no limit.
    let rule = Rule::whole(i32::MIN, i32::MAX);
    chart::number(ui, at, text::WIDTH, rule, item.width.into(), |item, v| {
        if let DisplayItem::Gauge(gauge) = item {
            gauge.width = v as i32;
        }
    });
    chart::number(ui, at, text::HEIGHT, rule, item.height.into(), |item, v| {
        if let DisplayItem::Gauge(gauge) = item {
            gauge.height = v as i32;
        }
    });
}

fn motion(ui: &mut Ui, at: At, item: &mut GaugeItem) {
    slider(ui, text::SCALE, &mut item.scale, 5..=200);
    let rule = Rule::new(0.0, f64::MAX).decimals(1);
    let speed = item.animation_speed;
    ui.scope(|ui| {
        chart::number(ui, at, text::ANIMATION_SPEED, rule, speed, |item, v| {
            if let DisplayItem::Gauge(gauge) = item {
                gauge.animation_speed = v;
            }
        });
    })
    .response
    .on_hover_text(text::ANIMATION_HINT);
    ui.checkbox(&mut item.flip_x, text::MIRROR);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut GaugeItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => {
            range(ui, at, item);
            sizes(ui, at, item);
            slider(
                ui,
                properties::ROTATION,
                &mut item.base.rotation,
                -180..=180,
            );
            motion(ui, at, item);
        }
        Half::Second => {
            images::show(ui, screen, at, item);
            preview::show(ui, screen, at, item);
        }
    });
}
