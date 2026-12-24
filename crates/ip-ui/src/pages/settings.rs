//! The settings page (`SettingsPage.xaml`): the same controls, limits and lists.

mod application;
mod panel;
pub(crate) mod remote;
mod sensors;

use eframe::egui::Ui;
use ip_editor::same_value;

use crate::Change;
use crate::pages::Screen;
use crate::text::settings as text;

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.heading(text::HEADING);
    let before = screen.state.settings.clone();
    let settings = &mut screen.state.settings;
    application::show(ui, settings);
    panel::show(ui, settings);
    sensors::show(ui, screen);
    remote::show(ui, screen);
    if !same_value(&screen.state.settings, &before) {
        screen.state.record(Change::Settings);
    }
}
