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

    /// The group the dragged items would enter, to be highlighted: the topmost visible
    /// and unlocked one whose other items they overlap.
    pub fn drop_target(&self, measure: Measure) -> Option<ItemId> {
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
    fn regrouped(&self, origin: &Tree, measure: Measure) -> Vec<(ItemId, Option<ItemId>)> {
        let target = self.drop_target(measure);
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

    /// Ends a drag: items that moved enter the group they are let go on, or leave the
    /// one they no longer touch. A click that moved nothing changes no group.
    pub fn end_drag(&mut self, measure: Measure) {
        if let Some(gesture) = self.under_way.take()
            && self.moved(&gesture.origin)
        {
            let moves = self.regrouped(&gesture.origin, measure);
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
