//! Which item is under a point (`DisplayWindow.Window_MouseDown`).

use crate::geometry::{Measure, Point, contains};
use crate::node::{ItemId, Node};
use crate::session::EditSession;

fn covers(node: &Node, point: Point, measure: Measure) -> bool {
    let rotation = node.item.base().map_or(0, |base| base.rotation);
    measure(&node.item).is_some_and(|bounds| contains(bounds, rotation, point))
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

    /// Whether the point is on a selected item that is not hidden, which is where a drag
    /// of the selection can start, whatever is drawn above it.
    pub(crate) fn on_selection(&self, point: Point, measure: Measure) -> bool {
        let mut selected = self.selected_ids().into_iter();
        selected.any(|id| {
            let node = self.tree.find(id).filter(|node| !node.is_hidden());
            node.is_some_and(|node| covers(node, point, measure))
        })
    }

    /// Deselects what is visible, as a click outside the selection does.
    pub(crate) fn deselect_visible(&mut self) {
        let tree = &self.tree;
        self.selection
            .retain(|id| tree.find(*id).is_some_and(Node::is_hidden));
        self.anchor = None;
    }
}
