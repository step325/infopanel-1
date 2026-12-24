//! Rows dragged within the list (`DisplayItems.xaml.cs`, `IDropTarget`).

use crate::node::ItemId;
use crate::session::EditSession;

/// Where dragged rows are let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropAt {
    /// On the row of a group: they go to its end.
    Group(ItemId),
    /// Before the row now at `index` of a list, or at its end.
    Position {
        /// The group of the list, `None` for the top level.
        parent: Option<ItemId>,
        /// The place in it.
        index: usize,
    },
}

impl DropAt {
    fn list(self) -> Option<ItemId> {
        match self {
            Self::Group(group) => Some(group),
            Self::Position { parent, .. } => parent,
        }
    }
}

impl EditSession {
    /// Whether the rows can be let go there: nothing leaves or enters a locked group,
    /// which can only be reordered between its rows, not by a drop on its own row, and a
    /// group goes alone and only to the top level.
    pub fn can_drop(&self, ids: &[ItemId], at: DropAt) -> bool {
        let moving = self.roots_of(ids);
        let target = at.list();
        let node = |id| self.tree.find(id);
        let is_group = |id| node(id).is_some_and(crate::Node::is_group);
        let parent = |id| self.tree.parent(id).map(|group| group.id);
        let locked = |id| node(id).is_some_and(crate::Node::is_locked);
        if moving.is_empty() || target.is_some_and(|id| !is_group(id) || moving.contains(&id)) {
            return false;
        }
        if moving.iter().any(|id| is_group(*id)) {
            let alone = moving.len() == 1 && matches!(at, DropAt::Position { .. });
            return alone && target.is_none();
        }
        if moving.iter().any(|id| parent(*id).is_some_and(locked)) {
            // On the row of the group the original sees the list around it.
            let between = matches!(at, DropAt::Position { .. });
            return between && moving.iter().all(|id| parent(*id) == target);
        }
        !target.is_some_and(locked)
    }

    /// Moves the rows there, if [`EditSession::can_drop`] allows it.
    pub fn drop_items(&mut self, ids: &[ItemId], at: DropAt) -> bool {
        if !self.can_drop(ids, at) {
            return false;
        }
        let moving = self.roots_of(ids);
        let target = at.list();
        let before = match at {
            DropAt::Group(_) => None,
            DropAt::Position { index, .. } => {
                let rows = self.tree.container(target).iter().skip(index);
                rows.map(|row| row.id).find(|id| !moving.contains(id))
            }
        };
        self.change(None, |tree, _| {
            let nodes: Vec<_> = moving.iter().filter_map(|id| tree.remove(*id)).collect();
            let rows = tree.container_mut(target);
            let found = before.and_then(|id| rows.iter().position(|row| row.id == id));
            let index = found.unwrap_or(rows.len());
            rows.splice(index..index, nodes);
            if let DropAt::Group(group) = at {
                tree.expand(group);
            }
        });
        true
    }
}
