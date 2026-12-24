//! The list of the items (`DisplayItems.xaml`): the first row is drawn at the bottom.
//! Rows are read from the session, drawn, and what the user did is applied afterwards.

mod actions;
mod drop;
mod follow;
mod rows;

use eframe::egui::{ScrollArea, TextEdit, Ui};
use ip_editor::{EditSession, ItemId};
use ip_model::Guid;

use crate::pages::Screen;
use crate::pages::design::view::Found;
use crate::text::design as text;

pub(super) use follow::Followed;

/// The top rows to show for what is typed. It is looked again only when the search or
/// the top rows change, so that a group closed meanwhile stays closed.
fn shown(session: &mut EditSession, query: &str, found: &mut Option<Found>) -> Vec<ItemId> {
    let rows: Vec<ItemId> = session.nodes().iter().map(|node| node.id()).collect();
    if query.trim().is_empty() {
        *found = None;
        return rows;
    }
    let same = |last: &&Found| last.query == query && last.rows == rows;
    if let Some(last) = found.as_ref().filter(same) {
        return last.shown.clone();
    }
    let shown = session.search(query);
    *found = Some(Found {
        query: query.to_owned(),
        rows,
        shown: shown.clone(),
    });
    shown
}

fn search_box(ui: &mut Ui, query: &mut String) {
    ui.horizontal(|ui| {
        let name = ui.label(text::SEARCH).id;
        ui.add(TextEdit::singleline(query).desired_width(180.0))
            .labelled_by(name);
    });
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid) {
    search_box(ui, &mut screen.view.design.search);
    actions::switches(ui, screen, guid);
    actions::order(ui, screen, guid);
    actions::saving(ui, screen, guid);
    ui.separator();
    let design = &mut screen.view.design;
    let Some(session) = screen.state.sessions.get_mut(&guid) else {
        return;
    };
    let no_videos = screen.state.videos_unavailable.as_deref();
    let reveal = follow::follow(session, guid, &mut design.followed);
    let top = shown(session, &design.search, &mut design.found);
    ScrollArea::both().auto_shrink(false).show(ui, |ui| {
        let drawn = rows::show(ui, session, &top, (reveal, no_videos));
        drop::handle(ui, session, &drawn);
    });
}
