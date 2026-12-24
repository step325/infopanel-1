//! The About page: version, license, the people and the software.

use eframe::egui::Ui;

use crate::pages::Screen;
use crate::text::about as text;
use crate::text::menu::APP_NAME;
use crate::widgets::{help, section};

/// A button that opens a page in the browser.
fn link(ui: &mut Ui, screen: &mut Screen<'_>, label: &str, url: &str) {
    if ui.link(label).clicked() {
        screen.backend.open_link(url);
    }
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.heading(text::HEADING);
    ui.strong(format!("{APP_NAME} v{}", screen.state.version));
    ui.label(text::LICENSE);
    ui.label(text::FORK);
    link(ui, screen, text::ORIGINAL, text::ORIGINAL_URL);
    link(ui, screen, text::THIS_FORK, text::FORK_URL);
    link(ui, screen, text::HWINFO, text::HWINFO_URL);
    section(ui, text::PEOPLE_TITLE);
    help(ui, text::PEOPLE_HELP);
    for (name, what) in text::PEOPLE {
        ui.strong(name);
        ui.label(what);
    }
    section(ui, text::LICENSES_TITLE);
    help(ui, text::LICENSES_HELP);
    for entry in text::LICENSES {
        ui.horizontal_wrapped(|ui| {
            ui.strong(entry.name);
            ui.label(entry.license);
            ui.push_id(entry.name, |ui| link(ui, screen, entry.url, entry.url));
        });
    }
}
