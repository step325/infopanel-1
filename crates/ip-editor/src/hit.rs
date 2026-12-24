//! Which item is under a point (`DisplayWindow.Window_MouseDown`).

use crate::geometry::{Bounds, Measure, Point, contains};
use crate::node::{ItemId, Node};
use crate::session::EditSession;

/// The rectangle of an item and the degrees it is turned by.
fn area(node: &Node, measure: Measure) -> Option<(Bounds, i32)> {
    let rotation = node.item.base().map_or(0, |base| base.rotation);
    measure(&node.item).map(|bounds| (bounds, rotation))
}

fn covers(node: &Node, point: Point, measure: Measure) -> bool {
    area(node, measure).is_some_and(|(bounds, rotation)| contains(bounds, rotation, point))
}

/// The item drawn on top among those under the point. A hidden group hides its items; a
/// group itself covers nothing. Locked items are found too.
fn topmost(rows: &[Node], point: Point, measure: Measure) -> Option<ItemId> {
    let shown = rows.iter().rev().filter(|node| !node.is_hidden());
    let mut found = shown.filter_map(|node| {
        if node.is_group() {
            topmost(&node.children, point, measure)
        } else {
            covers(node, point, measure).then_some(node.id)
        }
    });
    found.next()
}

impl EditSession {
    /// The item a click at this point chooses.
    pub fn item_at(&self, point: Point, measure: Measure) -> Option<ItemId> {
        topmost(&self.tree.0, point, measure)
    }

    /// The rectangles, each with its rotation, of the selected items that are not
    /// hidden: a drag of the selection can start on any of them, whatever is drawn above.
    pub fn selected_areas(&self, measure: Measure) -> Vec<(Bounds, i32)> {
        let selected = self.selected_ids().into_iter();
        let shown = selected.filter_map(|id| self.tree.find(id).filter(|node| !node.is_hidden()));
        shown.filter_map(|node| area(node, measure)).collect()
    }

    /// Whether the point is on one of [`EditSession::selected_areas`].
    pub(crate) fn on_selection(&self, point: Point, measure: Measure) -> bool {
        let areas = self.selected_areas(measure);
        let under = |&(bounds, rotation): &(Bounds, i32)| contains(bounds, rotation, point);
        areas.iter().any(under)
    }

    /// Deselects what is visible, as a click outside the selection does.
    pub fn deselect_visible(&mut self) {
        let tree = &self.tree;
        self.selection
            .retain(|id| tree.find(*id).is_some_and(Node::is_hidden));
        self.anchor = None;
    }
}
