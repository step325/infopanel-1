//! The interface without a window, and the few gestures the tests need.

use eframe::egui::{Event, Key, Modifiers, PointerButton, RawInput};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ip_ui::{AppState, Change, Page, UiApp};

use super::Fake;

pub type Ui = Harness<'static, UiApp<Fake>>;

/// The interface over a state, on a window tall enough for a whole page.
pub fn harness(state: AppState, backend: Fake) -> Ui {
    let app = UiApp::new(state, backend);
    let mut harness = Harness::builder()
        .with_size([1300.0, 2400.0])
        .build_ui_state(
            |ui, app: &mut UiApp<Fake>| {
                app.logic(ui.ctx());
                app.show(ui);
            },
            app,
        );
    harness.run();
    harness
}

/// The interface on one page.
pub fn on_page(mut state: AppState, page: Page, backend: Fake) -> Ui {
    state.go_to(page);
    harness(state, backend)
}

pub fn click(ui: &mut Ui, label: &str) {
    ui.get_by_label(label).click();
    ui.run();
}

/// The entry of the side menu, the first node with its name.
pub fn menu(ui: &mut Ui, label: &str) {
    ui.get_all_by_label(label).next().unwrap().click();
    ui.run();
}

/// The last node with this label: the one of the dialog, drawn over the page.
pub fn click_last(ui: &mut Ui, label: &str) {
    let found = ui.get_all_by_label(label).last().unwrap();
    found.click();
    ui.run();
}

pub fn shows(ui: &Ui, label: &str) -> bool {
    ui.query_all_by_label(label).next().is_some()
}

/// Whether a text of the interface holds `part`.
pub fn says(ui: &Ui, part: &str) -> bool {
    ui.query_all_by_label_contains(part).next().is_some()
}

/// Opens a list and takes one of its entries.
pub fn choose(ui: &mut Ui, list: &str, entry: &str) {
    ui.get_by_role_and_label(eframe::egui::accesskit::Role::ComboBox, list)
        .click();
    ui.run();
    click(ui, entry);
}

/// Writes `text` in the place of what a text box holds, and leaves the box with Tab.
pub fn write(ui: &mut Ui, label: &str, text: &str) {
    type_in(ui, label, text);
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
}

/// Writes `text` in the place of what a text box holds, and stays in it.
pub fn type_in(ui: &mut Ui, label: &str, text: &str) {
    use eframe::egui::{Key, Modifiers, accesskit::Role};

    ui.get_by_role_and_label(Role::TextInput, label).focus();
    ui.run();
    ui.key_press_modifiers(Modifiers::COMMAND, Key::A);
    ui.run();
    ui.get_by_role_and_label(Role::TextInput, label)
        .type_text(text);
    ui.run();
}

/// Clicks into a numeric field and leaves it without typing.
pub fn enter_and_leave(ui: &mut Ui, label: &str) {
    enter(ui, label);
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
}

/// Types a number into a numeric field, as a user does after a click on it, and leaves
/// it with Tab.
pub fn write_number(ui: &mut Ui, label: &str, text: &str) {
    type_number(ui, label, text);
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
}

/// Writes `text` in the place of what a numeric field holds, and stays in it.
pub fn type_number(ui: &mut Ui, label: &str, text: &str) {
    use eframe::egui::{Event, Key, Modifiers};

    enter(ui, label);
    ui.key_press_modifiers(Modifiers::COMMAND, Key::A);
    ui.run();
    ui.event(Event::Text(text.to_owned()));
    ui.run();
}

/// Clicks into a numeric field.
pub fn enter(ui: &mut Ui, label: &str) {
    use eframe::egui::accesskit::Role;

    ui.get_by_role_and_label(Role::SpinButton, label).click();
    ui.run();
}

/// The changes the backend has been told of.
pub fn told(ui: &Ui) -> &[Change] {
    &ui.state().backend().changes
}

/// One frame of the window: what arrived since the last one goes through the hook of
/// `eframe`. False if there is nothing to draw.
pub fn frame(ui: &mut Ui, events: Vec<Event>) -> bool {
    let ctx = ui.ctx.clone();
    let mut raw = RawInput {
        events,
        ..RawInput::default()
    };
    eframe::App::raw_input_hook(ui.state_mut(), &ctx, &mut raw);
    if raw.events.is_empty() {
        return false;
    }
    ui.input_mut().events = raw.events;
    ui.step();
    true
}

/// Gives the interface several events at once, as the window does when they arrive
/// between two frames, and draws until none is left.
pub fn same_frame(ui: &mut Ui, events: Vec<Event>) {
    let mut more = frame(ui, events);
    while more {
        more = frame(ui, Vec::new());
        if more {
            // egui asks for a frame after any input, so only the cause tells who did:
            // here, those of the frame before this one.
            let causes = ui.ctx.repaint_causes();
            let asked = causes.iter().any(|cause| cause.file.ends_with("frames.rs"));
            assert!(asked, "events wait and no frame was asked for: {causes:?}");
        }
    }
    ui.run();
}

pub fn key_pressed(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// The events of a click on the middle of the first node with this label.
pub fn clicking(ui: &Ui, label: &str) -> [Event; 3] {
    let pos = ui.get_all_by_label(label).next().unwrap().rect().center();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    [Event::PointerMoved(pos), button(true), button(false)]
}
