//! One plugin of a folder: its buttons and its settings.

use std::path::Path;

use eframe::egui::Ui;
use ip_plugins::PluginMetadata;

use super::setting;
use crate::PluginRequest;
use crate::pages::Screen;
use crate::text::plugins as text;

fn buttons(ui: &mut Ui, screen: &mut Screen<'_>, key: &str, module: &PluginMetadata) {
    ui.horizontal_wrapped(|ui| {
        for action in &module.actions {
            if ui.button(&action.display_name).clicked() {
                screen.state.ask_plugins(PluginRequest::Action {
                    key: key.to_owned(),
                    plugin_id: module.id.clone(),
                    method: action.method_name.clone(),
                });
            }
        }
        let Some(file) = &module.config_file_path else {
            return;
        };
        if ui.button(text::OPEN_CONFIG).clicked() {
            screen.backend.open_file(Path::new(file));
        }
        if ui.button(text::RELOAD).clicked() {
            let key = key.to_owned();
            screen.state.ask_plugins(PluginRequest::Reload { key });
        }
    });
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, key: &str, module: &PluginMetadata) {
    ui.add_space(6.0);
    ui.strong(&module.name);
    if !module.description.is_empty() {
        ui.weak(&module.description);
    }
    buttons(ui, screen, key, module);
    if !module.is_configurable {
        return;
    }
    for property in &module.config_properties {
        ui.push_id(&property.key, |ui| {
            setting::show(ui, screen, (key, &module.id), property);
        });
    }
}
