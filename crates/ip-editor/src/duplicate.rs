//! Duplicating (`SharedModel.DuplicateSelectedItems`). The copy of a group keeps its
//! state and its items move with it, which the original does not do.

use crate::node::{ItemId, Node};
use crate::session::EditSession;

/// How far a copy is from its original, so that it can be seen.
pub(crate) const COPY_OFFSET: i32 = 10;

/// Moves an item and everything inside it.
pub(crate) fn offset(node: &mut Node, dx: i32, dy: i32) {
    if let Some(base) = crate::base_mut(&mut node.item) {
        base.x = base.x.saturating_add(dx);
        base.y = base.y.saturating_add(dy);
    }
    node.children
        .iter_mut()
        .for_each(|child| offset(child, dx, dy));
}

impl EditSession {
    /// Copies what is selected, each copy right after its original, and selects the
    /// copies only.
    pub fn duplicate_selected(&mut self) {
        let roots = self.selected_roots();
        if roots.is_empty() {
            return;
        }
        let copies = self.change(None, |tree, ids| {
            let mut copies: Vec<ItemId> = Vec::new();
            for id in roots {
                let found = tree.locate(id).zip(tree.find(id));
                let Some(((parent, index), node)) = found else {
                    continue;
                };
                let mut copy = node.copy(ids);
                offset(&mut copy, COPY_OFFSET, COPY_OFFSET);
                copies.push(copy.id);
                tree.container_mut(parent).insert(index + 1, copy);
            }
            copies
        });
        self.select_all_of(&copies);
    }
}
