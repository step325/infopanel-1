//! How the list is changed, and undone.

use std::sync::OnceLock;
use std::time::Instant;

use ip_model::DisplayItem;

use crate::item::base_mut;
use crate::node::{IdSource, ItemId};
use crate::session::EditSession;
use crate::tree::Tree;

impl EditSession {
    /// Changes the list. A change that leaves it as it was is not a step.
    pub(crate) fn change<R>(
        &mut self,
        joinable: Option<Instant>,
        edit: impl FnOnce(&mut Tree, &mut IdSource) -> R,
    ) -> R {
        let before = self.tree.clone();
        let result = edit(&mut self.tree, &mut self.ids);
        if self.tree != before {
            self.history.record(before, joinable);
            self.touch();
        }
        result
    }

    /// Marks the list as changed.
    pub(crate) fn touch(&mut self) {
        self.revision += 1;
        self.dirty = true;
        self.forget_missing();
    }

    /// Drops what is no longer in the list from the selection and the published copy.
    pub(crate) fn forget_missing(&mut self) {
        self.published = OnceLock::new();
        let tree = &self.tree;
        self.selection.retain(|id| tree.find(*id).is_some());
        self.anchor = self.anchor.filter(|id| tree.find(*id).is_some());
    }

    /// Changes one item through `edit`; false if nothing changed. Changes closer than
    /// 400 ms are one step of the history. The items of a group have identifiers of
    /// their own, and an item cannot be turned into another class.
    pub fn update_item(
        &mut self,
        id: ItemId,
        now: Instant,
        edit: impl FnOnce(&mut DisplayItem),
    ) -> bool {
        let revision = self.revision;
        self.change(Some(now), |tree, _| {
            let Some(node) = tree.find_mut(id) else {
                return;
            };
            let mut item = node.item.clone();
            edit(&mut item);
            if std::mem::discriminant(&item) != std::mem::discriminant(&node.item) {
                return;
            }
            if let DisplayItem::Group(group) = &mut item {
                group.items.clear();
            }
            node.item = item;
        });
        self.revision != revision
    }

    /// Shows or hides an item.
    pub fn set_hidden(&mut self, id: ItemId, hidden: bool, now: Instant) {
        self.update_item(id, now, |item| {
            let base = base_mut(item);
            base.into_iter().for_each(|base| base.hidden = hidden);
        });
    }

    /// Locks or unlocks an item or a group.
    pub fn set_locked(&mut self, id: ItemId, locked: bool, now: Instant) {
        self.update_item(id, now, |item| {
            let base = base_mut(item);
            base.into_iter().for_each(|base| base.is_locked = locked);
        });
    }

    /// Opens or closes a group in the list. It is written with the next save, but it is
    /// neither a step of the history nor a change to save.
    pub fn set_expanded(&mut self, id: ItemId, expanded: bool) {
        let item = self.tree.find_mut(id).map(|node| &mut node.item);
        if let Some(DisplayItem::Group(group)) = item {
            group.is_expanded = expanded;
            self.published = OnceLock::new();
        }
    }

    /// Whether there is a step to go back to.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Whether there is a step to go forward to.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Goes back one step; false if there is none.
    pub fn undo(&mut self) -> bool {
        self.travel(true)
    }

    /// Goes forward one step; false if there is none.
    pub fn redo(&mut self) -> bool {
        self.travel(false)
    }

    fn travel(&mut self, back: bool) -> bool {
        let open = self.open_groups();
        let moved = if back {
            self.history.undo(&mut self.tree)
        } else {
            self.history.redo(&mut self.tree)
        };
        if moved {
            // A drag under way is over: what it started from is no longer there.
            self.drag_origin = None;
            for (id, expanded) in open {
                self.set_expanded(id, expanded);
            }
            self.touch();
        }
        moved
    }

    /// Which groups are open, which the history does not decide.
    fn open_groups(&self) -> Vec<(ItemId, bool)> {
        let open = |node: &&crate::Node| match &node.item {
            DisplayItem::Group(group) => Some((node.id, group.is_expanded)),
            _ => None,
        };
        self.tree.flat().iter().filter_map(open).collect()
    }
}
