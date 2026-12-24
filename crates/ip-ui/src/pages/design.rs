//! The Design page (`DesignPage.xaml`): the sensor trees on the left, the items on the
//! right, the canvas between them and the properties below it.

mod bar;
mod canvas;
mod keys;
mod list;
pub(crate) mod properties;
mod sensors;
mod session;
mod view;

use std::sync::Arc;

use eframe::egui::{CentralPanel, Panel, Ui};
use ip_model::{DisplayItem, Guid};

use crate::Change;
use crate::pages::Screen;
use crate::text::design as text;

pub(crate) use session::{damaged_question, glow_question, restore_question};
pub(crate) use view::DesignView;

/// Tells the program when the items of the session are not the ones it was last told.
fn publish(screen: &mut Screen<'_>, guid: Guid) {
    let Some(session) = screen.state.sessions.get(&guid) else {
        return;
    };
    let items: Arc<[DisplayItem]> = session.items();
    let known = screen.view.design.published.as_ref();
    let changed = match known {
        Some((of, seen)) if *of == guid => !Arc::ptr_eq(seen, &items),
        // The first look at a session: its items are those of the file.
        _ => false,
    };
    screen.view.design.published = Some((guid, items));
    if changed {
        screen.state.record(Change::Items(guid));
    }
}

/// What ends with the page: a gesture of the pointer and, as in the original, the
/// selection (`DesignPage.xaml.cs:26-29`). Also used when the window is minimized.
pub(crate) fn leave(screen: &mut Screen<'_>) {
    canvas::release(screen);
    let selected = screen.state.selected();
    if let Some(session) = selected.and_then(|guid| screen.state.sessions.get_mut(&guid)) {
        session.clear_selection();
    }
    screen.view.design.shown = None;
}

pub(crate) fn show(ui: &mut Ui, screen: &mut Screen<'_>) {
    let Some(guid) = screen.state.selected() else {
        ui.label(text::NO_PROFILE);
        return;
    };
    Panel::top("design bar").show(ui, |ui| bar::show(ui, screen, guid));
    if !session::prepare(ui, screen, guid) {
        return;
    }
    // Before the panels: a key acts on what was on the screen when it was pressed.
    keys::handle(ui.ctx(), screen, guid);
    Panel::left("design sensors")
        .resizable(true)
        .default_size(320.0)
        .show(ui, |ui| sensors::show(ui, screen, guid));
    Panel::right("design items")
        .resizable(true)
        .default_size(420.0)
        .show(ui, |ui| list::show(ui, screen, guid));
    let height = ui.available_height() * 0.45;
    Panel::bottom("design properties")
        .resizable(true)
        .default_size(height)
        .show(ui, |ui| properties::show(ui, screen, guid));
    CentralPanel::default().show(ui, |ui| canvas::show(ui, screen, guid));
    publish(screen, guid);
}
