//! Deleting items (`SharedModel.RemoveDisplayItem` and `RemoveSelectedItems`).

use crate::node::ItemId;
use crate::session::EditSession;

impl EditSession {
    /// Deletes what is selected, in one step. One item alone passes the selection to
    /// its neighbour; a selected group goes with its items.
    pub fn delete_selected(&mut self) {
        let selected = self.selected_ids();
        match selected[..] {
            [] => {}
            [only] => self.delete_item(only),
            _ => {
                let roots = self.selected_roots();
                self.change(None, |tree, _| {
                    for id in roots {
                        tree.remove(id);
                    }
                });
                self.clear_selection();
            }
        }
    }

    /// Deletes one item, a group with everything inside, and selects the row that took
    /// its place, or else the group it leaves empty.
    pub fn delete_item(&mut self, id: ItemId) {
        let Some((parent, index)) = self.tree.locate(id) else {
            return;
        };
        self.change(None, |tree, _| {
            tree.remove(id);
        });
        let rows = self.tree.container(parent);
        let neighbour = rows.get(index).or_else(|| rows.last()).map(|row| row.id);
        match neighbour.or(parent) {
            Some(next) => self.select(next),
            None => self.clear_selection(),
        }
    }
}
