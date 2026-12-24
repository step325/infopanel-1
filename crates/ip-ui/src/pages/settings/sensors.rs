//! LibreHardwareMonitor, the PawnIO driver and the rates.

use eframe::egui::{Color32, Slider, SliderClamping, Ui};

use crate::Notice;
use crate::dialog::Dialog;
use crate::number::{Rule, Target, field, line_to};
use crate::pages::Screen;
use crate::text::{dialogs, settings as text};
use crate::widgets::{help, section, switch};

/// The web server of LibreHardwareMonitor on this computer.
const DEFAULT_ADDRESS: &str = "127.0.0.1:8085";

/// Reads the driver again; a missing or old one opens the question about its site.
fn check_pawnio(screen: &mut Screen<'_>) {
    let status = screen.backend.pawnio_status();
    screen.view.pawnio = Some(status);
    if !status.is_installed() || status.needs_update() {
        screen.view.dialog = Some(Dialog::PawnIo(status));
        return;
    }
    let message = dialogs::pawnio_current(status);
    screen
        .state
        .notify(Notice::info(dialogs::PAWNIO_STATUS_TITLE, message));
}

fn pawnio(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.label(text::PAWNIO);
    let status = screen.view.pawnio.map(|status| status.to_string());
    ui.horizontal(|ui| {
        ui.label(status.as_deref().unwrap_or(text::PAWNIO_UNCHECKED));
        if ui.button(text::CHECK_STATUS).clicked() {
            check_pawnio(screen);
        }
    });
    help(ui, text::PAWNIO_HELP);
}

/// The mode that reads another LibreHardwareMonitor; `true` while it is chosen, and the
/// rows of the helper do not apply.
fn external(ui: &mut Ui, screen: &mut Screen<'_>) -> bool {
    let address = &mut screen
        .state
        .settings
        .sensors
        .libre_hardware_monitor_external;
    let mut chosen = address.is_some();
    if ui.checkbox(&mut chosen, text::EXTERNAL_LIBRE).changed() {
        *address = chosen.then(|| DEFAULT_ADDRESS.to_owned());
    }
    help(ui, text::EXTERNAL_LIBRE_HELP);
    let Some(address) = address.clone() else {
        return false;
    };
    let target = Target::SettingsLine(|settings, typed| {
        let written = &mut settings.sensors.libre_hardware_monitor_external;
        // Switched off meanwhile: what was being typed goes with the box.
        if written.is_some() {
            *written = Some(typed.trim().to_owned());
        }
    });
    ui.horizontal(|ui| line_to(ui, text::EXTERNAL_ADDRESS, &address, target));
    true
}

fn libre(ui: &mut Ui, screen: &mut Screen<'_>) {
    let sensors = &mut screen.state.settings.sensors;
    switch(
        ui,
        &mut sensors.libre_hardware_monitor,
        text::LIBRE,
        text::LIBRE_HELP,
    );
    if !sensors.libre_hardware_monitor {
        return;
    }
    if let Some(note) = &screen.state.sensors.libre_note {
        ui.colored_label(Color32::ORANGE, note);
    }
    if external(ui, screen) {
        return;
    }
    pawnio(ui, screen);
    let sensors = &mut screen.state.settings.sensors;
    switch(
        ui,
        &mut sensors.libre_hardware_monitor_storage,
        text::STORAGE,
        text::STORAGE_HELP,
    );
    if sensors.libre_hardware_monitor_storage {
        let interval = sensors.libre_hardware_monitor_storage_interval;
        let target = Target::Settings(|settings, v| {
            settings.sensors.libre_hardware_monitor_storage_interval = v as i32;
        });
        let rule = Rule::whole(1, 300).step(5.0);
        field(ui, text::STORAGE_INTERVAL, rule, interval.into(), target);
        help(ui, text::STORAGE_INTERVAL_HELP);
    }
}

fn performance(ui: &mut Ui, screen: &mut Screen<'_>) {
    let settings = &mut screen.state.settings;
    let frames = Slider::new(&mut settings.target_frame_rate, 1..=60)
        .clamping(SliderClamping::Edits)
        .text(text::FRAME_RATE);
    ui.add(frames);
    help(ui, text::FRAME_RATE_HELP);
    let graphs = Slider::new(&mut settings.target_graph_update_rate, 100..=3000)
        .step_by(100.0)
        .clamping(SliderClamping::Edits)
        .text(text::GRAPH_RATE);
    ui.add(graphs);
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    section(ui, text::LIBRE_SECTION);
    libre(ui, screen);
    section(ui, text::PERFORMANCE);
    performance(ui, screen);
}
