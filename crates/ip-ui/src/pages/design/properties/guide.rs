//! The properties of a guide line (`GuideProperties.xaml`).

use eframe::egui::Ui;
use ip_model::{DisplayItem, GuideItem};

use super::chart::{self, At};
use crate::number::Rule;
use crate::text::charts as text;
use crate::widgets::{color_field, slider, text_box};

pub(super) fn show(ui: &mut Ui, at: At, item: &mut GuideItem) {
    text_box(ui, text::NAME, &mut item.base.name, usize::MAX);
    let rule = Rule::whole(1, i32::MAX);
    chart::number(ui, at, text::LENGTH, rule, item.length.into(), |item, v| {
        if let DisplayItem::Guide(guide) = item {
            guide.length = v as i32;
        }
    });
    color_field(ui, text::GUIDE_COLOR, &mut item.color);
    slider(
        ui,
        text::GUIDE_ROTATION,
        &mut item.base.rotation,
        -180..=180,
    );
}
