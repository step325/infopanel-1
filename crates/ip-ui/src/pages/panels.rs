//! The USB panels page (`UsbPanelsPage.xaml`): the same component for every family.

mod advanced;
mod card;
mod form;
mod hotkeys;
mod targets;

use std::time::Duration;

use eframe::egui::{Button, Ui};
use ip_editor::same_value;
use ip_model::Listed;

use crate::pages::Screen;
use crate::panels::family::{Family, with_family};
use crate::panels::rules::is_lian_li;
use crate::text::panels as text;
use crate::widgets::help;
use crate::{Change, PanelFamily};

pub(crate) use form::HotkeyForm;

const FAMILIES: [PanelFamily; 8] = [
    PanelFamily::Beada,
    PanelFamily::Turing,
    PanelFamily::LianLi,
    PanelFamily::Thermalright,
    PanelFamily::Thermaltake,
    PanelFamily::Jl,
    PanelFamily::Jonsbo,
    PanelFamily::Vmax,
];

/// The name of a panel: the original puts its own before that of a `BeadaPanel`.
fn shown_name(family: PanelFamily, model: &str) -> String {
    match family {
        PanelFamily::Beada => format!("BeadaPanel {model}"),
        _ => model.to_owned(),
    }
}

/// The switch of the family, and the search while it is on.
fn header<M: Family>(ui: &mut Ui, screen: &mut Screen<'_>) {
    let on = M::switch(&mut screen.state.settings.multi_device);
    ui.checkbox(on, text::title(M::FAMILY));
    let on = *on;
    help(ui, text::subtitle(M::FAMILY));
    if M::FAMILY == PanelFamily::Beada && ui.link(text::BEADA_TOOLS).clicked() {
        screen.backend.open_link(text::BEADA_TOOLS_URL);
    }
    if !on {
        return;
    }
    let idle = !screen.state.panels.searching.contains(&M::FAMILY);
    if ui.add_enabled(idle, Button::new(text::DISCOVER)).clicked() {
        screen.state.search_panels(M::FAMILY);
    }
}

/// The saved entries the user has to give a panel to.
fn choices(ui: &mut Ui, screen: &mut Screen<'_>, family: PanelFamily) {
    let mut chosen = None;
    let open = screen.state.panels.choices.iter().enumerate();
    for (at, choice) in open.filter(|(_, choice)| choice.family == family) {
        ui.label(text::several(&choice.saved_id));
        for (which, panel) in choice.candidates.iter().enumerate() {
            let label = text::use_panel(&panel.device_id, &panel.location);
            if ui.button(label).clicked() {
                chosen = Some((at, which));
            }
        }
    }
    if let Some((at, which)) = chosen {
        screen.state.choose_panel(at, which);
    }
}

fn devices<M: Family>(ui: &mut Ui, screen: &mut Screen<'_>) {
    // Taken out while their cards are drawn, which need the rest of the state.
    let mut devices = std::mem::take(M::devices(&mut screen.state.settings.devices));
    let mut removed = None;
    for (at, listed) in devices.iter_mut().enumerate() {
        let Listed::Known(device) = listed else {
            continue;
        };
        let (id, place) = (&device.base.device_id, &device.base.device_location);
        if M::FAMILY == PanelFamily::Turing && is_lian_li(id) {
            continue;
        }
        let key = (at, id.clone(), place.clone());
        if ui.push_id(key, |ui| card::show(ui, screen, device)).inner {
            removed = Some(at);
        }
    }
    if let Some(at) = removed {
        devices.remove(at);
    }
    *M::devices(&mut screen.state.settings.devices) = devices;
}

fn family<M: Family>(ui: &mut Ui, screen: &mut Screen<'_>) {
    header::<M>(ui, screen);
    choices(ui, screen, M::FAMILY);
    devices::<M>(ui, screen);
    screen.state.settle_choices::<M>();
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    // The program refreshes the state of the panels as they run.
    ui.ctx().request_repaint_after(Duration::from_secs(1));
    ui.heading(text::HEADING);
    let before = screen.state.settings.clone();
    for of in FAMILIES {
        ui.push_id(of, |ui| {
            ui.add_space(14.0);
            ui.separator();
            with_family!(of, M => family::<M>(ui, screen));
        });
    }
    hotkeys::show(ui, screen);
    if !same_value(&screen.state.settings, &before) {
        screen.state.record(Change::Settings);
    }
}
