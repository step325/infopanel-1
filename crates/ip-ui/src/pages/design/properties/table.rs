//! The properties of a table of a plugin (`TableSensorProperties.xaml`).

use eframe::egui::Ui;
use ip_model::TableSensorItem;

use crate::text::properties as text;
use crate::widgets::{lazy_text, number};

pub(super) fn show(ui: &mut Ui, item: &mut TableSensorItem) {
    ui.horizontal(|ui| {
        ui.label(text::TABLE_SENSOR);
        ui.strong(&item.sensor_name);
    });
    ui.checkbox(&mut item.show_header, text::SHOW_HEADERS);
    // The original sets no limit.
    number(ui, text::MAX_ROWS, &mut item.max_rows, i32::MIN..=i32::MAX);
    lazy_text(ui, text::TABLE_FORMAT, &mut item.table_format);
}
