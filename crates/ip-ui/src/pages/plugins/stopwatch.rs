//! The hotkeys of the bundled stopwatch (`PluginProperties.xaml.cs:52-151`).

use eframe::egui::Ui;
use ip_model::{Shortcut, StopwatchHotkeys};

use crate::hotkeys::{capture_box, chord_text, meaning};
use crate::pages::Screen;
use crate::text::hotkeys as text;
use crate::widgets::help;
use crate::{Change, Notice};

/// `Name` of the manifest of the package that has them.
pub(super) const PACKAGE: &str = "InfoPanel.StopWatch";

type Slot = fn(&mut StopwatchHotkeys) -> &mut Shortcut;

const SLOTS: [(&str, Slot); 3] = [
    (text::START, |all| &mut all.start),
    (text::STOP, |all| &mut all.stop),
    (text::RESET, |all| &mut all.reset),
];

fn set(screen: &mut Screen<'_>, slot: Slot, value: Shortcut) {
    let saved = slot(&mut screen.state.settings.stopwatch);
    if *saved != value {
        *saved = value;
        screen.state.record(Change::Settings);
    }
}

fn row(ui: &mut Ui, screen: &mut Screen<'_>, label: &str, slot: Slot) {
    let saved = chord_text(slot(&mut screen.state.settings.stopwatch));
    let shown = saved.unwrap_or_else(|| text::STOPWATCH_EMPTY.to_owned());
    let backend = &mut *screen.backend;
    let capture = capture_box(ui, label, &shown, || backend.windows_key_down());
    match capture.pressed {
        Some(pressed) if meaning(&pressed).0 == Default::default() => {
            let notice = Notice::error(text::ERROR, text::NEEDS_MODIFIER);
            screen.state.notify(notice);
        }
        Some(pressed) => set(screen, slot, pressed),
        None => {}
    }
    if ui.button(text::CLEAR).clicked() {
        set(screen, slot, Shortcut::default());
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.add_space(8.0);
    ui.strong(text::STOPWATCH_HEADING);
    help(ui, text::STOPWATCH_HELP);
    help(ui, text::STOPWATCH_INFO);
    for (label, slot) in SLOTS {
        ui.push_id(label, |ui| row(ui, screen, label, slot));
    }
}
