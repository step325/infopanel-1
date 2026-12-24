//! The profiles page (`ProfilesPage.xaml`): the cards and, beside them, the properties
//! of the selected profile.

mod appearance;
mod card;
mod detail;
mod placement;

use eframe::egui::{CentralPanel, Panel, ScrollArea, Ui};

use crate::Notice;
use crate::pages::Screen;
use crate::text::profiles as text;

/// Imports a chosen archive. The original said it had, also when it had not.
fn import(screen: &mut Screen<'_>) {
    let Some(path) = screen.backend.pick_file(&["infopanel"]) else {
        return;
    };
    match screen.state.import_profile(&path) {
        Ok(_) => {
            let message = path.display().to_string();
            screen
                .state
                .notify(Notice::success(text::IMPORTED, message));
        }
        Err(error) => screen.fail(text::IMPORT_FAILED, &error),
    }
}

fn header(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.horizontal(|ui| {
        ui.heading(text::HEADING);
        if ui.button(text::IMPORT).clicked() {
            import(screen);
        }
        if ui.button(text::NEW).clicked() {
            let font = screen.view.fonts.first().cloned().unwrap_or_default();
            if let Err(error) = screen.state.create_profile(&font) {
                screen.fail(crate::text::dialogs::SAVE_FAILED, &error);
            }
        }
    });
    ui.separator();
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    header(ui, screen);
    let open = screen.view.detail_open;
    if let Some(guid) = screen.state.selected().filter(|_| open) {
        Panel::right("profile properties")
            .resizable(true)
            .default_size(440.0)
            .show(ui, |ui| detail::show(ui, screen, guid));
    }
    CentralPanel::default().show(ui, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if !screen.view.detail_open {
                ui.label(text::GUIDE);
                ui.add_space(8.0);
            }
            card::list(ui, screen);
        });
    });
}
