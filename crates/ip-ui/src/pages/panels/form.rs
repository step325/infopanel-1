//! The form of a hotkey (`ButtonAddHotkey_Click`): a combination, a panel and a profile.

use eframe::egui::Ui;
use ip_model::{Guid, HotkeyBinding, Listed, Shortcut};

use super::targets::Target;
use crate::hotkeys::{capture_box, display, meaning};
use crate::pages::Screen;
use crate::text::hotkeys as text;
use crate::widgets::choice;
use crate::{Change, Notice};

/// What the form holds until it is added or given up.
#[derive(Debug, Default)]
pub(crate) struct HotkeyForm {
    pub chord: Option<Shortcut>,
    pub panel: Option<Target>,
    pub profile: Option<Guid>,
    /// The place, in the list, of the binding being edited.
    pub editing: Option<usize>,
}

/// The combination of a binding.
pub(super) fn shortcut_of(binding: &HotkeyBinding) -> Shortcut {
    Shortcut {
        modifiers: binding.modifier_keys.clone(),
        key: binding.key.clone(),
    }
}

/// Whether another binding than the one being edited has this combination.
fn taken(screen: &Screen<'_>, chord: &Shortcut) -> bool {
    let wanted = meaning(chord);
    let editing = screen.view.hotkey.editing;
    let bindings = screen.state.settings.hotkey_bindings.iter().enumerate();
    let others = bindings.filter(|(at, _)| editing != Some(*at));
    let mut others = others.filter_map(|(_, listed)| listed.known());
    others.any(|binding| meaning(&shortcut_of(binding)) == wanted)
}

/// The binding the form describes, or why it cannot be saved.
fn filled(screen: &Screen<'_>) -> Result<HotkeyBinding, &'static str> {
    let form = &screen.view.hotkey;
    let chord = form.chord.as_ref().ok_or(text::CAPTURE_FIRST)?;
    if meaning(chord).0 == Default::default() {
        return Err(text::NEEDS_MODIFIER);
    }
    let panel = form.panel.as_ref().ok_or(text::SELECT_PANEL)?;
    let profile_guid = form.profile.ok_or(text::SELECT_PROFILE)?;
    if taken(screen, chord) {
        return Err(text::DUPLICATE);
    }
    Ok(HotkeyBinding {
        modifier_keys: chord.modifiers.clone(),
        key: chord.key.clone(),
        device_type: panel.device_type.to_owned(),
        device_id: panel.device_id.clone(),
        device_location: panel.location.clone(),
        profile_guid,
        ..HotkeyBinding::default()
    })
}

fn save(screen: &mut Screen<'_>) {
    let mut binding = match filled(screen) {
        Ok(binding) => binding,
        Err(why) => return screen.state.notify(Notice::error(text::ERROR, why)),
    };
    screen.state.hotkeys.saved = Some(shortcut_of(&binding));
    let bindings = &mut screen.state.settings.hotkey_bindings;
    let edited = screen.view.hotkey.editing;
    match edited.and_then(|at| bindings.get_mut(at)) {
        Some(Listed::Known(old)) => {
            // What the file held beyond these properties stays.
            binding.layout = std::mem::take(&mut old.layout);
            *old = binding;
        }
        _ => bindings.push(Listed::Known(binding)),
    }
    // Also a binding saved as it was: the original replaces the element and registers
    // everything again, so one refused before is tried once more.
    screen.state.record(Change::Settings);
    screen.view.hotkey = HotkeyForm::default();
}

fn selectors(ui: &mut Ui, screen: &mut Screen<'_>, targets: Vec<Target>) {
    let form = &mut screen.view.hotkey;
    let shown = form.panel.as_ref().map(|t| t.label.clone());
    let options = targets.into_iter().map(|target| {
        let label = target.label.clone();
        (Some(target), label)
    });
    let shown = shown.unwrap_or_default();
    choice(ui, text::PANEL, &mut form.panel, shown, options);
    let named = form.profile.and_then(|guid| screen.state.profile(&guid));
    let shown = named.map_or_else(String::new, |profile| profile.name.clone());
    let options = screen.state.known_profiles();
    let options = options.map(|profile| (Some(profile.guid), profile.name.clone()));
    choice(ui, text::PROFILE, &mut form.profile, shown, options);
}

/// The box of the combination.
fn capture(ui: &mut Ui, screen: &mut Screen<'_>) {
    let chord = screen.view.hotkey.chord.as_ref();
    let shown = chord.map_or_else(|| text::EMPTY.to_owned(), display);
    let capture = capture_box(ui, text::HOTKEY, &shown, screen.backend);
    // `GotFocus` of the original forgets the combination.
    if capture.entered {
        screen.view.hotkey.chord = None;
    }
    if let Some(pressed) = capture.pressed {
        screen.view.hotkey.chord = Some(pressed);
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, targets: Vec<Target>) {
    capture(ui, screen);
    selectors(ui, screen, targets);
    ui.horizontal(|ui| {
        let editing = screen.view.hotkey.editing.is_some();
        if editing && ui.button(text::CANCEL).clicked() {
            screen.view.hotkey = HotkeyForm::default();
        }
        let label = if editing { text::SAVE } else { text::ADD };
        if ui.button(label).clicked() {
            save(screen);
        }
    });
}
