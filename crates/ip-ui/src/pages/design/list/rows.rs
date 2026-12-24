//! One row of the list for each item (`DisplayItemView.xaml`): its kind, name, source,
//! position, lock and visibility.

mod facts;
mod row;

use std::time::Instant;

use eframe::egui::{Rect, Ui};
use ip_editor::{EditSession, ItemId};

pub(super) use row::Row;

/// What the user did on a row.
pub(super) enum Action {
    Click(ItemId),
    Expand(ItemId, bool),
    Hide(ItemId, bool),
    Lock(ItemId, bool),
    Ungroup(ItemId),
    Delete(ItemId),
    Drag(ItemId),
}

/// A row as it was drawn, for a drag to be let go on it.
pub(super) struct Drawn {
    pub rect: Rect,
    pub row: Row,
}

fn apply(ui: &Ui, session: &mut EditSession, action: Action) {
    let now = Instant::now();
    match action {
        Action::Click(id) => {
            let held = ui.input(|input| input.modifiers);
            if held.command {
                session.toggle(id);
            } else if held.shift {
                session.select_range(id);
            } else {
                session.select(id);
            }
        }
        Action::Expand(id, open) => session.set_expanded(id, open),
        Action::Hide(id, hidden) => session.set_hidden(id, hidden, now),
        Action::Lock(id, locked) => session.set_locked(id, locked, now),
        Action::Ungroup(id) => drop(session.dissolve(id)),
        Action::Delete(id) => session.delete_item(id),
        // A row dragged without being selected is the only one selected.
        Action::Drag(id) => {
            if !session.is_selected(id) {
                session.select(id);
            }
        }
    }
}

/// Draws the rows of the items in `top` and, under an open group, of its items. The row
/// of `reveal` is scrolled into view. `no_videos` is why no video can be played, if so.
pub(super) fn show(
    ui: &mut Ui,
    session: &mut EditSession,
    top: &[ItemId],
    (reveal, no_videos): (Option<ItemId>, Option<&str>),
) -> Vec<Drawn> {
    let mut actions = Vec::new();
    let drawn = row::collect(session, top)
        .into_iter()
        .map(|row| {
            let rect = row.show(ui, &mut actions, reveal == Some(row.id));
            row.say_why(ui, no_videos);
            Drawn { rect, row }
        })
        .collect();
    for action in actions {
        apply(ui, session, action);
    }
    drawn
}
