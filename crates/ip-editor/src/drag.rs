//! A drag of the selection under way.

use std::time::Instant;

use crate::arrows::MoveStep;
use crate::base_mut;
use crate::geometry::Point;
use crate::node::{ItemId, Node};
use crate::session::EditSession;
use crate::snap::{Axis, locked, to_guides, to_step};

#[derive(Debug)]
pub(crate) struct Drag {
    /// Where the pointer was pressed.
    origin: Point,
    /// How far from each dragged item that was.
    offsets: Vec<(ItemId, f64, f64)>,
    lock: Option<Axis>,
    /// Whether the pointer moved at all.
    pub(crate) moved: bool,
}

impl Drag {
    /// Starts dragging what is selected and visible; the whole drag is one step.
    pub(crate) fn begin(session: &mut EditSession, at: Point) -> Self {
        session.begin_drag();
        let offset = |id| {
            let node = session.tree.find(id).filter(|node| !node.is_hidden())?;
            let base = node.item.base()?;
            Some((id, at.x - f64::from(base.x), at.y - f64::from(base.y)))
        };
        Self {
            origin: at,
            offsets: session
                .selected_ids()
                .into_iter()
                .filter_map(offset)
                .collect(),
            lock: None,
            moved: false,
        }
    }

    /// Puts the items where the pointer takes them. Each one snaps on its own, and
    /// sees the guides dragged before it where they are now.
    pub(crate) fn follow(
        &mut self,
        session: &mut EditSession,
        point: Point,
        shift: bool,
        step: MoveStep,
        now: Instant,
    ) {
        let point = locked(&mut self.lock, shift, self.origin, point);
        let selected = session.selected_ids();
        let offsets = &self.offsets;
        self.moved = true;
        session.change(Some(now), |tree, _| {
            for &(id, dx, dy) in offsets {
                let free = |node: &&Node| !node.is_locked() && !node.is_hidden();
                if !selected.contains(&id) || tree.find(id).filter(free).is_none() {
                    continue;
                }
                let stepped = (
                    to_step(point.x - dx, step.pixels()),
                    to_step(point.y - dy, step.pixels()),
                );
                let (x, y) = to_guides(&tree.0, id, stepped);
                let base = tree.find_mut(id).and_then(|node| base_mut(&mut node.item));
                if let Some(base) = base {
                    (base.x, base.y) = (x, y);
                }
            }
        });
    }
}
