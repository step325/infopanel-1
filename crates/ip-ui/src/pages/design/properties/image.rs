//! The properties of the pictures and videos (`ImageProperties.xaml`): a file, an
//! address, the image of a range of a sensor and the image whose address a sensor gives.

mod details;
mod source;

pub(super) use source::sensor_address;

use eframe::egui::Ui;
use ip_model::{DisplayItem, ImageProperties, ItemBase};

use super::chart::{self, At, Half};
use super::thumbnail;
use crate::number::Rule;
use crate::pages::Screen;
use crate::text::{media as text, properties};
use crate::widgets::{color_field, slider};

/// The common and the image part of an item that shows an image.
fn parts(item: &mut DisplayItem) -> Option<(&mut ItemBase, &mut ImageProperties)> {
    match item {
        DisplayItem::Image(it) => Some((&mut it.base, &mut it.image)),
        DisplayItem::HttpImage(it) => Some((&mut it.base, &mut it.image)),
        DisplayItem::SensorImage(it) => Some((&mut it.base, &mut it.image)),
        _ => None,
    }
}

fn image_of(item: &mut DisplayItem) -> Option<&mut ImageProperties> {
    parts(item).map(|(_, image)| image)
}

fn sizes(ui: &mut Ui, at: At, image: &ImageProperties) {
    // 0 is the size of the image itself.
    let rule = Rule::whole(0, i32::MAX);
    chart::number(ui, at, text::WIDTH, rule, image.width.into(), |item, v| {
        image_of(item).into_iter().for_each(|i| i.width = v as i32);
    });
    chart::number(
        ui,
        at,
        text::HEIGHT,
        rule,
        image.height.into(),
        |item, v| {
            image_of(item).into_iter().for_each(|i| i.height = v as i32);
        },
    );
}

/// `Width` and `Height` of the picture of the panel.
const PICTURE: [u32; 2] = [200, 110];

fn looks(ui: &mut Ui, at: At, item: &mut DisplayItem) {
    let Some((base, image)) = parts(item) else {
        return;
    };
    sizes(ui, at, image);
    slider(ui, text::SCALE, &mut image.scale, 1..=200);
    slider(ui, properties::ROTATION, &mut base.rotation, -180..=180);
    slider(ui, text::VOLUME, &mut image.volume, 0..=100);
    ui.checkbox(&mut image.layer, text::LAYER);
    color_field(ui, text::LAYER_COLOR, &mut image.layer_color);
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, at: At, item: &mut DisplayItem) {
    chart::halves(ui, |ui, half| match half {
        Half::First => {
            source::show(ui, screen, at, item);
            looks(ui, at, item);
            let shown = thumbnail::of_item(screen, item);
            let label = text::IMAGE_PREVIEW;
            thumbnail::show(ui, screen, at, label, shown, PICTURE);
        }
        Half::Second => details::show(ui, at, item),
    });
}
