//! The properties of a table of a plugin (`TableSensorProperties.xaml`).

use eframe::egui::{TextEdit, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, TableSensorItem};

use crate::number::{Rule, Target, field};
use crate::text::properties as text;
use crate::widgets::help;

pub(super) fn show(ui: &mut Ui, at: (Guid, ItemId), item: &mut TableSensorItem) {
    ui.horizontal(|ui| {
        ui.label(text::TABLE_SENSOR);
        ui.strong(&item.sensor_name);
    });
    // The file of a table names no remote computer.
    help(ui, &text::sensor_source(&item.sensor_type, -1));
    ui.checkbox(&mut item.show_header, text::SHOW_HEADERS);
    // The original sets no limit.
    let target = Target::Item(at.0, at.1, |item, v| {
        if let DisplayItem::TableSensor(table) = item {
            table.max_rows = v as i32;
        }
    });
    let rule = Rule::whole(i32::MIN, i32::MAX);
    field(ui, text::MAX_ROWS, rule, item.max_rows.into(), target);
    // Taken as typed, not when the box is left: a click elsewhere may take the box off
    // the screen.
    let name = ui.label(text::TABLE_FORMAT).id;
    let format = TextEdit::singleline(&mut item.table_format).desired_width(220.0);
    ui.add(format).labelled_by(name);
    help(ui, text::FORMAT_DETAILS);
}
