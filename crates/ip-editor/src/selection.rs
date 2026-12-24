//! Which items are selected. The selection is not part of the list, nor of its history.
//!
//! Undo and redo keep it on the same items, where the original keeps the same row
//! numbers (`SharedModel.cs:306-340`); what a step brings back becomes the selection, so
//! that deleting again removes the same items.

use crate::node::{ItemId, Node};
use crate::session::EditSession;

fn with_inside(node: &Node) -> Vec<ItemId> {
    let mut all = Vec::new();
    node.walk(&mut all);
    all.iter().map(|node| node.id).collect()
}

impl EditSession {
    /// The item and, for a group, everything inside it.
    fn family(&self, id: ItemId) -> Vec<ItemId> {
        self.tree.find(id).map_or_else(Vec::new, with_inside)
    }

    /// Selects this item only, as a plain click does.
    pub fn select(&mut self, id: ItemId) {
        self.selection = self.family(id).into_iter().collect();
        self.anchor = Some(id);
    }

    /// Adds the item, as a click with Ctrl or Shift on the canvas does.
    pub fn add_to_selection(&mut self, id: ItemId) {
        let family = self.family(id);
        self.selection.extend(family);
        self.anchor = Some(id);
    }

    /// Adds the item or takes it away, as a click with Ctrl in the list does.
    pub fn toggle(&mut self, id: ItemId) {
        if !self.selection.contains(&id) {
            self.add_to_selection(id);
            return;
        }
        for member in self.family(id) {
            self.selection.remove(&member);
        }
        self.anchor = Some(id);
    }

    /// Selects the rows from the last clicked one to this one, as a click with Shift in
    /// the list does; only this one if they are not in the same list.
    pub fn select_range(&mut self, id: ItemId) {
        let start = self.anchor.and_then(|anchor| self.tree.locate(anchor));
        let end = self.tree.locate(id);
        let Some(((parent, from), (same, to))) = start.zip(end) else {
            self.select(id);
            return;
        };
        if parent != same {
            self.select(id);
            return;
        }
        let rows = &self.tree.container(parent)[from.min(to)..=from.max(to)];
        self.selection = rows.iter().flat_map(with_inside).collect();
    }

    /// Selects exactly these items, a group with what is inside.
    pub(crate) fn select_all_of(&mut self, ids: &[ItemId]) {
        self.clear_selection();
        for id in ids {
            self.add_to_selection(*id);
        }
    }

    /// Selects nothing.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
        self.anchor = None;
    }

    /// Whether the item is selected.
    pub fn is_selected(&self, id: ItemId) -> bool {
        self.selection.contains(&id)
    }

    /// The selected items in the order of the list, a group before its items.
    pub fn selected_ids(&self) -> Vec<ItemId> {
        let flat = self.tree.flat();
        let ids = flat.iter().map(|node| node.id);
        ids.filter(|id| self.selection.contains(id)).collect()
    }

    /// The first selected item, the one the property panels show.
    pub fn first_selected(&self) -> Option<ItemId> {
        self.selected_ids().first().copied()
    }

    /// What an operation on the selection acts on: a selected group stands for its
    /// items too.
    pub fn selected_roots(&self) -> Vec<ItemId> {
        self.roots_of(&self.selected_ids())
    }

    /// The given items without those inside another of them, in the order of the list.
    pub(crate) fn roots_of(&self, ids: &[ItemId]) -> Vec<ItemId> {
        let mut roots = Vec::new();
        let mut covered = Vec::new();
        for node in self.tree.flat() {
            if ids.contains(&node.id) && !covered.contains(&node.id) {
                roots.push(node.id);
                covered.extend(with_inside(node));
            }
        }
        roots
    }
}
