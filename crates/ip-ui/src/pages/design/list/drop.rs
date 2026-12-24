//! Rows dragged within the list (`DisplayItems.xaml.cs:742-944`). The rules of what may
//! go where are those of `EditSession::can_drop`.

use eframe::egui::{DragAndDrop, Pos2, Rect, Sense, Stroke, StrokeKind, Ui};
use ip_editor::{DropAt, EditSession, ItemId};

use super::rows::{Drawn, Row};
use crate::text::design as text;

/// The row being dragged; with it goes the rest of the selection.
pub(super) struct Dragged(pub ItemId);

/// Where letting go at `at` over a row would put what is dragged. The middle of the row
/// of a group enters it; the upper part goes before a row, the lower after it.
fn target(row: &Row, rect: Rect, at: Pos2, enters: bool) -> DropAt {
    let part = (at.y - rect.top()) / rect.height();
    if row.group.is_some() && enters && (0.25..0.75).contains(&part) {
        return DropAt::Group(row.id);
    }
    let after = usize::from(part >= 0.5);
    DropAt::Position {
        parent: row.parent,
        index: row.index + after,
    }
}

/// The line or the box that shows where the rows would go.
fn show_target(ui: &Ui, rect: Rect, drop: DropAt, at: Pos2) {
    let stroke = Stroke::new(2.0, ui.visuals().selection.bg_fill);
    match drop {
        DropAt::Group(_) => {
            ui.painter()
                .rect_stroke(rect, 2.0, stroke, StrokeKind::Outside);
        }
        DropAt::Position { .. } => {
            let y = if at.y < rect.center().y {
                rect.top()
            } else {
                rect.bottom()
            };
            ui.painter().hline(rect.x_range(), y, stroke);
        }
    }
}

/// The place under the pointer, if it is on a row or on the end of the list.
fn under(
    session: &EditSession,
    drawn: &[Drawn],
    end: Rect,
    at: Pos2,
    moving: &[ItemId],
) -> Option<(Rect, DropAt)> {
    let last = DropAt::Position {
        parent: None,
        index: session.nodes().len(),
    };
    if end.contains(at) {
        return Some((end, last));
    }
    // A group alone never enters another.
    let group = |id: &ItemId| {
        drawn
            .iter()
            .any(|d| d.row.id == *id && d.row.group.is_some())
    };
    let enters = !moving.iter().any(group);
    let gap = 2.0;
    let found = drawn.iter().find(|d| d.rect.expand(gap).contains(at))?;
    Some((found.rect, target(&found.row, found.rect, at, enters)))
}

/// Shows where a drag would go and moves the rows when it is let go.
pub(super) fn handle(ui: &mut Ui, session: &mut EditSession, drawn: &[Drawn]) {
    let end = ui.add(eframe::egui::Label::new(text::LIST_END).sense(Sense::hover()));
    let Some(dragged) = DragAndDrop::payload::<Dragged>(ui.ctx()) else {
        return;
    };
    let (at, released) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_released()));
    let Some(at) = at else {
        return;
    };
    let moving = if session.is_selected(dragged.0) {
        session.selected_roots()
    } else {
        vec![dragged.0]
    };
    let Some((rect, drop)) = under(session, drawn, end.rect, at, &moving) else {
        return;
    };
    if !session.can_drop(&moving, drop) {
        return;
    }
    show_target(ui, rect, drop, at);
    if released {
        session.drop_items(&moving, drop);
        DragAndDrop::clear_payload(ui.ctx());
    }
}
