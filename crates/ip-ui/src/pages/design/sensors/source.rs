//! The tree of the chosen source, or what to do when the source gives nothing
//! (`DesignPage.xaml:50-180`). The trees are built anew at every round, so that sensors
//! that appear, vanish or swap places are always seen (`HwInfoSensors.xaml.cs:113` only
//! looks at their number).

use eframe::egui::Ui;
use ip_editor::{TreeNode, choose_connection, hwinfo_tree, libre_tree, plugin_tree};

use crate::pages::Screen;
use crate::pages::design::view::Source;
use crate::text::design as text;
use crate::widgets::choice;
use crate::{Page, pages::design};

fn hwinfo(ui: &mut Ui, screen: &mut Screen<'_>) -> Option<Vec<TreeNode>> {
    let sensors = &screen.state.sensors;
    if !sensors.readings.hwinfo_available() {
        ui.label(text::HWINFO_HELP);
        if ui.link(text::HWINFO_LINK).clicked() {
            screen.backend.open_link(text::HWINFO_LINK);
        }
        return None;
    }
    let remotes: Vec<i32> = sensors.connections.iter().map(|c| c.remote).collect();
    let view: &mut design::DesignView = &mut screen.view.design;
    let mut remote = choose_connection(view.connection, &remotes).unwrap_or(-1);
    let named = |remote: i32| {
        let found = sensors.connections.iter().find(|c| c.remote == remote);
        found.map(|c| c.name.clone()).unwrap_or_default()
    };
    if !remotes.is_empty() {
        let options = remotes.iter().map(|&r| (r, named(r)));
        let shown = named(remote);
        choice(ui, text::CONNECTION, &mut remote, shown, options);
    }
    view.connection = Some(remote);
    Some(hwinfo_tree(&sensors.hwinfo, remote))
}

fn libre(ui: &mut Ui, screen: &mut Screen<'_>) -> Option<Vec<TreeNode>> {
    if screen.state.settings.sensors.libre_hardware_monitor {
        if let Some(note) = &screen.state.sensors.libre_note {
            ui.label(note);
        }
        return Some(libre_tree(&screen.state.sensors.libre));
    }
    ui.label(text::LIBRE_HELP);
    if ui.button(text::LIBRE_SETTINGS).clicked() {
        screen.state.go_to(Page::Settings);
    }
    None
}

pub(super) fn roots(ui: &mut Ui, screen: &mut Screen<'_>) -> Option<Vec<TreeNode>> {
    match screen.view.design.source {
        Source::HwInfo => hwinfo(ui, screen),
        Source::Libre => libre(ui, screen),
        Source::Plugins => {
            let roots = plugin_tree(&screen.state.sensors.plugins);
            if roots.is_empty() {
                ui.label(text::NO_PLUGIN_SENSORS);
            }
            Some(roots)
        }
    }
}
