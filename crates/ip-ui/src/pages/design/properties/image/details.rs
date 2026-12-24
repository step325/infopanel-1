//! The right side of the image panel: name, type, switches and what the sensor images
//! add.

use eframe::egui::Ui;
use ip_model::{DisplayItem, ImageProperties, ImageType, SensorImageItem};

use super::super::chart::{self, At};
use super::super::sensor;
use super::parts;
use crate::number::Rule;
use crate::text::media as text;
use crate::widgets::{named, text_box};

const TYPES: [ImageType; 3] = [ImageType::File, ImageType::Url, ImageType::Rtsp];

fn kind_and_switches(ui: &mut Ui, image: &mut ImageProperties, fixed: bool) {
    // An HTTP image is always of the web, whatever its file says.
    let mut shown = if fixed {
        ImageType::Url
    } else {
        image.image_type.clone()
    };
    ui.add_enabled_ui(!fixed, |ui| {
        named(ui, text::TYPE, &mut shown, &TYPES, ImageType::as_xml);
    });
    if !fixed {
        image.image_type = shown.clone();
    }
    if shown == ImageType::File {
        ui.checkbox(&mut image.cache, text::CACHE);
    }
    ui.checkbox(&mut image.show_panel, text::SHOW_PANEL);
}

fn thresholds(ui: &mut Ui, at: At, item: &SensorImageItem) {
    let rule = Rule::new(0.0, f64::MAX).decimals(3);
    chart::number(ui, at, text::SHOW_FROM, rule, item.threshold1, |item, v| {
        if let DisplayItem::SensorImage(image) = item {
            image.threshold1 = v;
        }
    });
    chart::number(
        ui,
        at,
        text::HIDE_ABOVE,
        rule,
        item.threshold2,
        |item, v| {
            if let DisplayItem::SensorImage(image) = item {
                image.threshold2 = v;
            }
        },
    );
}

pub(super) fn show(ui: &mut Ui, at: At, item: &mut DisplayItem) {
    let fixed = matches!(item, DisplayItem::HttpImage(_));
    if let Some((base, image)) = parts(item) {
        text_box(ui, text::NAME, &mut base.name, usize::MAX);
        kind_and_switches(ui, image, fixed);
    }
    match item {
        DisplayItem::SensorImage(it) => {
            sensor::bound(ui, &it.binding);
            sensor::readings(ui, &mut it.binding.value_type);
            thresholds(ui, at, it);
        }
        DisplayItem::HttpImage(it) => sensor::bound(ui, &it.binding),
        _ => {}
    }
}
