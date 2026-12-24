//! The log viewer: read only, scrolled to its end.

use eframe::egui::{ScrollArea, TextEdit, Ui};

use crate::logs::load;
use crate::pages::Screen;
use crate::text::logs as text;

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    ui.heading(text::HEADING);
    let folder = screen.state.log_folder();
    let started = screen.state.started;
    let mut refresh = false;
    ui.horizontal(|ui| {
        refresh = ui.button(text::REFRESH).clicked();
        if ui.button(text::COPY).clicked()
            && let Some(log) = &screen.view.log
        {
            ui.ctx().copy_text(log.clone());
        }
        if ui.button(text::OPEN_FOLDER).clicked() {
            screen.backend.open_folder(&folder);
        }
    });
    if refresh {
        screen.view.log = None;
    }
    let log = screen
        .view
        .log
        .get_or_insert_with(|| load(&folder, started));
    ScrollArea::vertical()
        .auto_shrink(false)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            let name = ui.label(text::LOG).id;
            let mut shown = log.as_str();
            let edit = TextEdit::multiline(&mut shown).desired_width(f32::INFINITY);
            ui.add(edit).labelled_by(name);
        });
}
