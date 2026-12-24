//! "Global Hotkeys": the bindings saved and, under them, the form that adds or edits one.

use eframe::egui::{CollapsingHeader, Color32, Ui};
use ip_model::{Guid, HotkeyBinding, Listed, Shortcut};

use super::form::{self, shortcut_of};
use super::targets::{self, Target};
use crate::hotkeys::display;
use crate::pages::Screen;
use crate::text::hotkeys as text;
use crate::widgets::help;

#[derive(Clone, Copy)]
enum Asked {
    Edit(usize),
    Remove(usize),
}

/// `ProfileDisplayName`: the name, else the start of the identifier.
fn profile_name(screen: &Screen<'_>, guid: &Guid) -> String {
    let named = screen.state.profile(guid);
    named.map_or_else(
        || guid.to_string().chars().take(8).collect(),
        |profile| profile.name.clone(),
    )
}

fn panel_of<'a>(targets: &'a [Target], binding: &HotkeyBinding) -> Option<&'a Target> {
    targets::find(
        targets,
        &binding.device_type,
        &binding.device_id,
        &binding.device_location,
    )
}

fn row(
    ui: &mut Ui,
    screen: &Screen<'_>,
    targets: &[Target],
    at: usize,
    binding: &HotkeyBinding,
) -> Option<Asked> {
    let found = panel_of(targets, binding);
    let panel = found.map_or(binding.device_id.as_str(), |t| t.label.as_str());
    let chord: Shortcut = shortcut_of(binding);
    let mut asked = None;
    ui.group(|ui| {
        ui.strong(display(&chord));
        let profile = profile_name(screen, &binding.profile_guid);
        ui.label(text::switches(panel, &profile));
        ui.weak(&binding.device_id);
        if screen.state.hotkeys.refused(&chord) {
            ui.colored_label(Color32::ORANGE, text::NOT_REGISTERED);
        }
        ui.horizontal(|ui| {
            if ui.button(text::EDIT).clicked() {
                asked = Some(Asked::Edit(at));
            }
            if ui.button(text::REMOVE).clicked() {
                asked = Some(Asked::Remove(at));
            }
        });
    });
    asked
}

fn list(ui: &mut Ui, screen: &Screen<'_>, targets: &[Target]) -> Option<Asked> {
    let mut asked = None;
    let bindings = &screen.state.settings.hotkey_bindings;
    for (at, listed) in bindings.iter().enumerate() {
        let Listed::Known(binding) = listed else {
            continue;
        };
        let of_row = ui.push_id(at, |ui| row(ui, screen, targets, at, binding));
        asked = of_row.inner.or(asked);
    }
    asked
}

fn edit(screen: &mut Screen<'_>, targets: &[Target], at: usize) {
    let bindings = &screen.state.settings.hotkey_bindings;
    let Some(binding) = bindings.get(at).and_then(Listed::known) else {
        return;
    };
    let known = screen.state.profile(&binding.profile_guid);
    screen.view.hotkey = form::HotkeyForm {
        chord: Some(shortcut_of(binding)),
        panel: panel_of(targets, binding).cloned(),
        profile: known.map(|profile| profile.guid),
        editing: Some(at),
    };
}

fn remove(screen: &mut Screen<'_>, at: usize) {
    screen.state.settings.hotkey_bindings.remove(at);
    let form = &mut screen.view.hotkey;
    match form.editing {
        Some(editing) if editing == at => *form = Default::default(),
        Some(editing) if editing > at => form.editing = Some(editing - 1),
        _ => {}
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.add_space(14.0);
    ui.separator();
    CollapsingHeader::new(text::HEADING).show(ui, |ui| {
        help(ui, text::SUBTITLE);
        ui.colored_label(Color32::ORANGE, text::SYSTEM_WIDE);
        let targets = targets::targets(screen);
        match list(ui, screen, &targets) {
            Some(Asked::Edit(at)) => edit(screen, &targets, at),
            Some(Asked::Remove(at)) => remove(screen, at),
            None => {}
        }
        ui.add_space(10.0);
        form::show(ui, screen, targets);
    });
}
