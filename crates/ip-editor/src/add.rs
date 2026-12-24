//! Adding items (`SharedModel.AddDisplayItem`).

use ip_model::DisplayItem;

use crate::EditorError;
use crate::creation::NewItem;
use crate::node::{ItemId, Node};
use crate::session::EditSession;
use crate::tree::Tree;

/// Where new items go: the selected group, or the group of the selected item, unless it
/// is locked; otherwise the top level.
pub(crate) fn target_group(tree: &Tree, selected: Option<ItemId>) -> Option<ItemId> {
    let node = selected.and_then(|id| tree.find(id))?;
    let open = |group: &&Node| !group.is_locked();
    if node.is_group() && !node.is_locked() {
        return Some(node.id);
    }
    tree.parent(node.id).filter(open).map(|group| group.id)
}

/// Adds a node where new items go. A group never enters another: it goes to the top
/// level, right after the selected row if that is there too.
fn place(tree: &mut Tree, node: Node, selected: Option<ItemId>) {
    if node.is_group() {
        let after = selected.and_then(|id| tree.0.iter().position(|row| row.id == id));
        let index = after.map_or(tree.0.len(), |index| index + 1);
        tree.0.insert(index, node);
        return;
    }
    let group = target_group(tree, selected);
    tree.container_mut(group).push(node);
    group.into_iter().for_each(|id| tree.expand(id));
}

impl EditSession {
    /// Adds an item of a button and leaves it the only one selected.
    pub fn add(&mut self, new: &NewItem) -> Result<ItemId, EditorError> {
        let item = new.build(&self.profile)?;
        Ok(self.add_item(item))
    }

    /// Adds an item already built, in one step of the history.
    pub fn add_item(&mut self, item: DisplayItem) -> ItemId {
        let selected = self.first_selected();
        let id = self.change(None, |tree, ids| {
            let node = Node::new(item, ids);
            let id = node.id;
            place(tree, node, selected);
            id
        });
        self.select(id);
        id
    }
}
