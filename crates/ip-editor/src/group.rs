//! Dissolving a group, which the C# program does not offer. The positions of the items
//! are those on the canvas, in a group or out of it, so nothing moves on screen.

use crate::node::ItemId;
use crate::session::EditSession;

impl EditSession {
    /// Puts the items of a group in its place and selects them; false for an item or a
    /// locked group, out of which nothing goes.
    pub fn dissolve(&mut self, id: ItemId) -> bool {
        let found = self.tree.find(id);
        let Some(group) = found.filter(|node| node.is_group() && !node.is_locked()) else {
            return false;
        };
        let inside: Vec<_> = group.children.iter().map(|child| child.id).collect();
        self.change(None, |tree, _| {
            let Some((parent, index)) = tree.locate(id) else {
                return;
            };
            let mut group = tree.container_mut(parent).remove(index);
            if group.is_hidden() {
                for child in &mut group.children {
                    let base = crate::base_mut(&mut child.item);
                    base.into_iter().for_each(|base| base.hidden = true);
                }
            }
            let rows = tree.container_mut(parent);
            rows.splice(index..index, group.children);
        });
        self.select_all_of(&inside);
        true
    }
}
