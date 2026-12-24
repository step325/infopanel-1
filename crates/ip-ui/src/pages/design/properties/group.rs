//! The properties of a group (`GroupProperties.xaml`).

use eframe::egui::Ui;
use ip_model::GroupItem;

use crate::text::charts as text;
use crate::widgets::text_box;

pub(super) fn show(ui: &mut Ui, item: &mut GroupItem) {
    let name = &mut item.base.name;
    text_box(ui, text::GROUP_NAME, name, text::GROUP_NAME_LIMIT);
    ui.checkbox(&mut item.base.is_locked, text::GROUP_LOCK);
}
