//! One plugin folder (`PluginProperties.xaml`).

use eframe::egui::{Checkbox, Color32, Ui};
use ip_plugins::{HostState, Origin};

use super::{module, stopwatch};
use crate::PluginCard;
use crate::dialog::Dialog;
use crate::pages::Screen;
use crate::plugins::{is_web_address, memory};
use crate::text::plugins as text;

fn about(ui: &mut Ui, screen: &mut Screen<'_>, card: &PluginCard) {
    ui.strong(card.package.display_name());
    let Some(info) = &card.package.info else {
        return;
    };
    let by = text::made_by(info.version.as_deref(), info.author.as_deref());
    if !by.is_empty() {
        ui.weak(by);
    }
    if let Some(description) = &info.description {
        ui.label(description);
    }
    match &info.website {
        Some(address) if is_web_address(address) => {
            if ui.link(address).clicked() {
                screen.backend.open_link(address);
            }
        }
        Some(address) => {
            ui.label(address);
        }
        None => {}
    }
}

/// Consumption and the trouble of the host.
fn running(ui: &mut Ui, screen: &Screen<'_>, card: &PluginCard) {
    if let Some(usage) = &card.usage {
        let numbers = &screen.state.numbers;
        let cpu = ip_dotnet::format_number(
            usage.cpu_percent,
            &ip_dotnet::NumberFormat::Fixed(Some(1)),
            numbers,
        );
        ui.horizontal(|ui| {
            ui.weak(text::cpu(&cpu));
            if let Some(bytes) = usage.memory_bytes {
                ui.weak(text::memory(&memory(bytes, numbers)));
            }
        });
    }
    let trouble = match &card.state {
        HostState::Off | HostState::Running => None,
        HostState::Starting => Some(text::STARTING.to_owned()),
        HostState::StartingSlowly => Some(text::STARTING_SLOWLY.to_owned()),
        HostState::Restarting { reason, .. } => Some(text::restarting(reason)),
        HostState::Failed { reason } => Some(text::failed(reason)),
    };
    if let Some(trouble) = trouble {
        ui.colored_label(Color32::ORANGE, trouble);
    }
}

fn switches(ui: &mut Ui, screen: &mut Screen<'_>, card: &PluginCard) {
    let mut on = card.enabled;
    let switch = Checkbox::new(&mut on, text::ENABLED);
    if ui.add_enabled(!card.busy, switch).changed() {
        screen.state.switch_plugin(&card.package.state_key, on);
    }
    let removable = card.package.origin == Origin::External && !card.enabled && !card.busy;
    if removable && ui.button(text::REMOVE).clicked() {
        screen.view.dialog = Some(Dialog::Uninstall {
            key: card.package.state_key.clone(),
            name: card.package.display_name().to_owned(),
        });
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, card: &PluginCard) {
    ui.group(|ui| {
        about(ui, screen, card);
        running(ui, screen, card);
        switches(ui, screen, card);
        // Also while the plugin is off, as in the original.
        if card.package.display_name() == stopwatch::PACKAGE {
            ui.add_enabled_ui(!card.busy, |ui| stopwatch::show(ui, screen));
        }
        if !card.enabled {
            ui.weak(text::NOT_LOADED);
            return;
        }
        // `ControlEnabled` of the original: the whole card waits.
        ui.add_enabled_ui(!card.busy, |ui| {
            for module in &card.modules {
                let id = module.id.clone();
                ui.push_id(id, |ui| {
                    module::show(ui, screen, &card.package.state_key, module);
                });
            }
        });
    });
}
