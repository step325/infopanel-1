//! Where the dragged items end up when the pointer is let go.

use std::sync::atomic::{AtomicU64, Ordering};

use super::UnderWay;
use crate::geometry::{Bounds, Measure};
use crate::node::{ItemId, Node};
use crate::session::EditSession;
use crate::tree::Tree;

fn union(all: impl Iterator<Item = Bounds>) -> Option<Bounds> {
    all.reduce(Bounds::union)
}

/// What the visible items of a group cover, without the excluded ones.
fn group_bounds(group: &Node, excluded: &[ItemId], measure: Measure) -> Option<Bounds> {
    let counted = |child: &&Node| !child.is_hidden() && !excluded.contains(&child.id);
    let children = group.children.iter().filter(counted);
    union(children.filter_map(|child| measure(&child.item)))
}

impl EditSession {
    /// Starts a drag: what follows, up to [`EditSession::end_drag`], is one step.
    pub fn begin_drag(&mut self) {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        self.history.begin_gesture();
        self.under_way = Some(UnderWay {
            number: NEXT.fetch_add(1, Ordering::Relaxed),
            origin: self.tree.clone(),
            stopped: false,
            hovered: None,
        });
    }

    /// The selected items that can change group: not those of a selected group, which
    /// moves as a whole.
    fn dragged(&self) -> Vec<ItemId> {
        let free = |id: &ItemId| {
            let node = self.tree.find(*id);
            let movable =
                node.is_some_and(|node| !node.is_group() && !node.is_locked() && !node.is_hidden());
            let group = self.tree.parent(*id);
            movable && !group.is_some_and(|group| self.is_selected(group.id))
        };
        self.selected_ids().into_iter().filter(free).collect()
    }

    /// The dragged items that were there at the start: one added meanwhile was not
    /// dragged anywhere.
    fn carried(&self, origin: &Tree) -> Vec<ItemId> {
        let dragged = self.dragged().into_iter();
        dragged.filter(|id| origin.find(*id).is_some()).collect()
    }

    /// Remembers the group under the dragged items; to be called after each movement of
    /// the pointer, never after an arrow, as the C# program does (`DragHoverGroup`).
    pub fn hover(&mut self, measure: Measure) {
        let found = self.group_under(measure);
        if let Some(gesture) = &mut self.under_way {
            gesture.hovered = found;
        }
    }

    /// The group the drag would enter, to be highlighted: the one found at the last
    /// movement of the pointer, unless it has been removed since.
    pub fn drop_target(&self) -> Option<ItemId> {
        let hovered = self.under_way.as_ref()?.hovered;
        hovered.filter(|id| self.tree.find(*id).is_some_and(Node::is_group))
    }

    /// The topmost visible and unlocked group whose other items the dragged ones overlap.
    fn group_under(&self, measure: Measure) -> Option<ItemId> {
        let dragged = self.dragged();
        let items = dragged.iter().filter_map(|id| self.tree.find(*id));
        let covered = union(items.filter_map(|node| measure(&node.item)))?;
        let open = |row: &&Node| row.is_group() && !row.is_hidden() && !row.is_locked();
        let mut groups = self.tree.0.iter().rev().filter(open);
        let hit = |group: &&Node| {
            group_bounds(group, &dragged, measure).is_some_and(|area| area.intersects(covered))
        };
        groups.find(hit).map(|group| group.id)
    }

    /// Whether an item still touches its group. If the drag took everything the group
    /// shows, where it was at the start counts: the original empties the group for any
    /// movement.
    fn stays(&self, id: ItemId, group: &Node, origin: &Tree, measure: Measure) -> bool {
        let rest = group_bounds(group, &self.dragged(), measure);
        let area = rest.or_else(|| {
            let before = origin.find(group.id)?;
            group_bounds(before, &[], measure)
        });
        let item = self.tree.find(id).and_then(|node| measure(&node.item));
        area.zip(item)
            .is_some_and(|(area, item)| area.intersects(item))
    }

    /// The items that change group, each with its new one.
    fn regrouped(
        &self,
        origin: &Tree,
        target: Option<ItemId>,
        measure: Measure,
    ) -> Vec<(ItemId, Option<ItemId>)> {
        let mut moves = Vec::new();
        for id in self.carried(origin) {
            let group = self.tree.parent(id);
            if group.is_some_and(Node::is_locked) {
                continue;
            }
            let current = group.map(|group| group.id);
            let kept = || group.filter(|group| self.stays(id, group, origin, measure));
            let next = target.or_else(|| kept().map(|group| group.id));
            if next != current {
                moves.push((id, next));
            }
        }
        moves
    }

    fn moved(&self, origin: &Tree) -> bool {
        let place = |tree: &Tree, id| {
            let base = tree.find(id).and_then(|node| node.item.base());
            base.map(|base| (base.x, base.y))
        };
        let carried = self.carried(origin);
        carried
            .iter()
            .any(|id| place(&self.tree, *id) != place(origin, *id))
    }

    /// Ends a drag: the items enter the group found at the last movement of the
    /// pointer, or leave the one they no longer touch. With no such group, a drag that
    /// left every item where it was changes nothing.
    pub fn end_drag(&mut self, measure: Measure) {
        let target = self.drop_target();
        if let Some(gesture) = self.under_way.take()
            && (target.is_some() || self.moved(&gesture.origin))
        {
            let moves = self.regrouped(&gesture.origin, target, measure);
            if gesture.stopped {
                // The groups are part of the step of what stopped the drag.
                self.history.join_last();
            }
            self.change(None, |tree, _| {
                for (id, group) in moves {
                    let Some(node) = tree.remove(id) else {
                        continue;
                    };
                    tree.container_mut(group).push(node);
                    group.into_iter().for_each(|group| tree.expand(group));
                }
            });
        }
        self.history.end_gesture();
    }
}
