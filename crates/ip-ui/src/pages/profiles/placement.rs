//! Name, monitor, window and the programs that make the profile appear.

use eframe::egui::{ComboBox, TextEdit, Ui};
use ip_model::Profile;
use ip_platform::{
    Monitor, assign, choose, current_entry, monitor_at, pick, picker_order, primary,
};

use crate::dialog::Dialog;
use crate::dialog::processes::Picker;
use crate::library::NAME_LIMIT;
use crate::pages::Screen;
use crate::text::profiles as text;
use crate::widgets::{help, number, section, size_on_leaving};

/// What the list shows for the saved monitor.
fn saved_monitor(monitors: &[Monitor], profile: &Profile) -> String {
    let target = profile.target_window.as_ref();
    if let Some(found) = current_entry(monitors, target) {
        return found.label();
    }
    let name = target.and_then(|target| target.device_name.as_deref());
    name.map_or_else(String::new, |name| {
        format!("{name} {}", text::NOT_CONNECTED)
    })
}

fn display(ui: &mut Ui, monitors: &[Monitor], profile: &mut Profile) {
    let current = current_entry(monitors, profile.target_window.as_ref())
        .map(|monitor| monitor.device_name.clone());
    ComboBox::from_label(text::DISPLAY)
        .selected_text(saved_monitor(monitors, profile))
        .show_ui(ui, |ui| {
            for monitor in picker_order(monitors) {
                let chosen = current.as_deref() == Some(monitor.device_name.as_str());
                if ui.selectable_label(chosen, monitor.label()).clicked() {
                    pick(profile, monitor);
                }
            }
        })
        .response
        .on_hover_text(text::DISPLAY_HINT);
}

/// The size of the monitor the window is on, from its corner
/// (`DisplayWindow.xaml.cs:596-609`).
fn fill_screen(monitors: &[Monitor], profile: &mut Profile) {
    let target = profile.target_window.as_ref();
    let Some(home) = choose(monitors, target, false) else {
        return;
    };
    let x = home.bounds.x.saturating_add(profile.window_x);
    let y = home.bounds.y.saturating_add(profile.window_y);
    if let Some(found) = monitor_at(monitors, x, y) {
        (profile.window_x, profile.window_y) = (0, 0);
        (profile.width, profile.height) = (found.bounds.width, found.bounds.height);
    }
}

fn window(ui: &mut Ui, monitors: &[Monitor], profile: &mut Profile) {
    for (value, label, hint) in [
        (
            &mut profile.strict_window_matching,
            text::STRICT,
            text::STRICT_HINT,
        ),
        (&mut profile.topmost, text::TOPMOST, text::TOPMOST_HINT),
        (&mut profile.drag, text::DRAG, text::DRAG_HINT),
        (&mut profile.resize, text::RESIZE, text::RESIZE_HINT),
    ] {
        ui.checkbox(value, label).on_hover_text(hint);
    }
    size_on_leaving(ui, text::WIDTH, &mut profile.width, 10_000);
    size_on_leaving(ui, text::HEIGHT, &mut profile.height, 10_000);
    if ui.button(text::FILL_SCREEN).clicked() {
        fill_screen(monitors, profile);
    }
    number(ui, text::X, &mut profile.window_x, i32::MIN..=i32::MAX);
    number(ui, text::Y, &mut profile.window_y, i32::MIN..=i32::MAX);
    if ui.button(text::RESET_POSITION).clicked()
        && let Some(main) = primary(monitors)
    {
        assign(profile, main);
    }
}

fn triggers(ui: &mut Ui, screen: &mut Screen<'_>, profile: &mut Profile) {
    let label = ui.label(text::TRIGGERS).id;
    let mut names = profile.trigger_process_names.clone().unwrap_or_default();
    let edit = TextEdit::singleline(&mut names).hint_text(text::TRIGGERS_HINT);
    if ui.add(edit).labelled_by(label).changed() {
        profile.trigger_process_names = Some(names);
    }
    if ui.button(text::SELECT_PROCESS).clicked() {
        let running = screen.backend.processes();
        let picker = Picker::new(profile.guid, running);
        screen.view.dialog = Some(Dialog::Processes(picker));
    }
    help(ui, text::TRIGGERS_HELP);
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>, profile: &mut Profile) {
    section(ui, text::GENERAL);
    let label = ui.label(text::NAME).id;
    let name = TextEdit::singleline(&mut profile.name).char_limit(NAME_LIMIT);
    ui.add(name).labelled_by(label);
    // As the original, the window of a profile switched off is not set
    // (`ProfilesPage.xaml:238,327`).
    ui.add_enabled_ui(profile.active, |ui| {
        display(ui, &screen.view.monitors, profile);
        window(ui, &screen.view.monitors, profile);
    });
    triggers(ui, screen, profile);
}
