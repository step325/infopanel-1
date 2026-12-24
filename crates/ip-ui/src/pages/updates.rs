//! The updates page: a link to the releases instead of the download of the original.

use eframe::egui::{Button, CollapsingHeader, Ui};
use ip_plugins::Release;

use crate::RELEASES_URL;
use crate::pages::Screen;
use crate::text::updates as text;
use crate::updates::notes;
use crate::widgets::section;

/// What the last check says.
fn outcome(ui: &mut Ui, screen: &Screen<'_>) {
    let updates = &screen.state.updates;
    let line = if updates.checking {
        text::CHECKING.to_owned()
    } else if let Some(reason) = &updates.error {
        text::failed(reason)
    } else if let Some(version) = screen.state.available_update() {
        text::available(version)
    } else if updates.releases.is_some() {
        text::NONE.to_owned()
    } else {
        return;
    };
    ui.label(line);
}

/// The notes of one release, the newest one open.
fn release(ui: &mut Ui, release: &Release, open: bool) {
    ui.add_space(8.0);
    ui.strong(text::title(&release.version));
    let (summary, details) = notes::split_summary(&release.changelog);
    let Some(summary) = summary else {
        notes::show(ui, &details);
        return;
    };
    notes::show(ui, &summary);
    let header = CollapsingHeader::new(text::DETAILS).default_open(open);
    header.show(ui, |ui| notes::show(ui, &details));
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.heading(text::HEADING);
    ui.label(text::using(&screen.state.version));
    outcome(ui, screen);
    ui.horizontal(|ui| {
        if screen.state.available_update().is_some() && ui.button(text::VIEW).clicked() {
            screen.backend.open_link(RELEASES_URL);
        }
        let idle = !screen.state.updates.checking;
        if ui.add_enabled(idle, Button::new(text::CHECK)).clicked() {
            screen.state.check_updates();
        }
    });
    section(ui, text::WHATS_NEW);
    let releases = screen.state.updates.releases.iter().flatten();
    for (at, found) in releases.enumerate() {
        ui.push_id(&found.tag, |ui| release(ui, found, at == 0));
    }
}
