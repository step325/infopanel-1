//! The global hotkeys section of the USB panels page.

use eframe::egui::{Event, Key, Modifiers, PointerButton, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use ip_model::{Listed, Shortcut, ThermalrightPanelModel, TuringPanelModel};
use ip_plugins::{ConfigType, Origin};
use ip_ui::PressedKey;
use serde_json::json;

use super::{TempDir, Ui, card, click, device, module, panels_page, plugins_page, property};

pub fn ctrl_alt() -> Modifiers {
    Modifiers::CTRL | Modifiers::ALT
}

/// The page with a Turzx and a Thermalright panel saved and the section open.
pub fn hotkeys_page(dir: &TempDir) -> Ui {
    let mut ui = panels_page(dir, |state| {
        let turing = device(TuringPanelModel::Usb88Inch, "T1", "p1");
        state.settings.devices.turing.push(turing);
        let right = device(ThermalrightPanelModel::Unidentified, "R1", "p2");
        state.settings.devices.thermalright.push(right);
    });
    click(&mut ui, "Global Hotkeys");
    ui
}

/// What the system tells of a press with these modifiers held.
pub fn pressed(code: u8, held: Modifiers) -> PressedKey {
    let modifiers = ip_model::Modifiers {
        alt: held.alt,
        control: held.ctrl,
        shift: held.shift,
        windows: false,
    };
    PressedKey { code, modifiers }
}

/// Queues a press the system will tell at the next round.
pub fn tell(ui: &mut Ui, press: PressedKey) {
    ui.state_mut().backend_mut().pressed.push_back(press);
}

/// Clicks a capture box and presses a chord.
pub fn capture(ui: &mut Ui, label: &str, modifiers: Modifiers, key: Key) {
    ui.get_by_role_and_label(Role::TextInput, label).click();
    ui.run();
    ui.key_press_modifiers(modifiers, key);
    ui.run();
}

/// A frame with the modifiers held and these events, then their release.
pub fn strike(ui: &mut Ui, held: Modifiers, events: Vec<Event>) {
    let held_too = std::iter::once(Event::ModifiersChanged(held));
    ui.input_mut().events = held_too.chain(events).collect();
    ui.step();
    ui.input_mut().events = vec![Event::ModifiersChanged(Modifiers::NONE)];
    ui.step();
    ui.run();
}

/// A key event whose position may differ from what the layout writes on it.
pub fn key_event(modifiers: Modifiers, key: Key, physical: Key) -> Event {
    Event::Key {
        key,
        physical_key: Some(physical),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// Clicks a capture box.
pub fn focus(ui: &mut Ui, label: &str) {
    ui.get_by_role_and_label(Role::TextInput, label).click();
    ui.run();
}

/// What a capture box shows.
pub fn captured(ui: &Ui, label: &str) -> String {
    let found = ui.get_by_role_and_label(Role::TextInput, label);
    found.accesskit_node().value().unwrap_or_default()
}

/// The lists of the form are the last of their name: the cards are above.
pub fn pick_in_form(ui: &mut Ui, list: &str, entry: &str) {
    let lists = ui.get_all_by_role_and_label(Role::ComboBox, list);
    lists.last().unwrap().click();
    ui.run();
    ui.get_all_by_label(entry).last().unwrap().click();
    ui.run();
}

/// The bindings saved, as `modifiers|key|type|id|location`.
pub fn bindings(ui: &Ui) -> Vec<String> {
    let list = &ui.state().state().settings.hotkey_bindings;
    let known = list.iter().filter_map(Listed::known);
    let line = |b: &ip_model::HotkeyBinding| {
        let (mods, pressed) = (&b.modifier_keys, &b.key);
        let (kind, id) = (&b.device_type, &b.device_id);
        format!("{mods}|{pressed}|{kind}|{id}|{}", b.device_location)
    };
    known.map(line).collect()
}

/// The stopwatch, whose card also has a text box.
pub fn stopwatch(dir: &TempDir) -> Ui {
    let mut module = module("watch");
    module.config_properties = vec![property("City", ConfigType::String, json!("Roma"))];
    let watch = card("InfoPanel.StopWatch", Origin::Bundled, module);
    plugins_page(dir, vec![watch], |_| {})
}

/// The events of a click on the middle of a box.
pub fn click_on(ui: &Ui, role: Role, label: &str) -> Vec<Event> {
    let pos = ui.get_by_role_and_label(role, label).rect().center();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}

/// The press of a chord as `egui` says it, with the change of the modifiers around it.
pub fn chord(held: Modifiers, key: Key) -> [Event; 3] {
    [
        Event::ModifiersChanged(held),
        key_event(held, key, key),
        Event::ModifiersChanged(Modifiers::NONE),
    ]
}

/// The hotkeys saved for Start and Stop of the stopwatch.
pub fn saved(ui: &Ui) -> [Shortcut; 2] {
    let all = &ui.state().state().settings.stopwatch;
    [all.start.clone(), all.stop.clone()]
}
