//! The order of the list, which is the drawing order (`SharedModel.PushDisplayItem*`
//! and `MoveSelectedItemsBy`).

mod single;

use std::collections::HashSet;

use crate::node::ItemId;
use crate::session::EditSession;
use crate::tree::Tree;

/// One row towards the start of the list (drawn below) or towards its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListStep {
    /// Towards the first row.
    Up,
    /// Towards the last row.
    Down,
}

/// One of the two ends of the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListEnd {
    /// The first row, drawn at the bottom.
    First,
    /// The last row, drawn on top.
    Last,
}

/// Moves an item one row within its list, unless the row there is selected too.
fn swap(tree: &mut Tree, id: ItemId, step: ListStep, selected: &HashSet<ItemId>) {
    let Some((parent, index)) = tree.locate(id) else {
        return;
    };
    let rows = tree.container_mut(parent);
    let other = match step {
        ListStep::Up => index.checked_sub(1),
        ListStep::Down => Some(index + 1),
    };
    if let Some(other) = other
        && rows
            .get(other)
            .is_some_and(|row| !selected.contains(&row.id))
    {
        rows.swap(index, other);
    }
}

impl EditSession {
    /// Moves what is selected by one row. One item alone also leaves its group over an
    /// end of it, and enters a group it meets; several keep to their own lists.
    pub fn shift_selected(&mut self, step: ListStep) {
        let roots = self.selected_roots();
        if let [only] = roots[..] {
            self.change(None, |tree, _| single::shift(tree, only, step));
            return;
        }
        let selected = self.selection.clone();
        self.change(None, |tree, _| {
            let mut order = roots;
            if step == ListStep::Down {
                order.reverse();
            }
            for id in order {
                swap(tree, id, step, &selected);
            }
        });
    }

    /// Sends the selected item to an end of the list; nothing with more than one
    /// selected. An item leaves its group, unless the group is locked.
    pub fn send_selected_to(&mut self, end: ListEnd) {
        if let [only] = self.selected_roots()[..] {
            self.change(None, |tree, _| single::send(tree, only, end));
        }
    }
}
