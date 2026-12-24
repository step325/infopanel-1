//! Resizing the selected item with eight handles on the internal canvas. The Windows
//! program has no such handles.

mod frame;
mod size;

use std::time::Instant;

use ip_dotnet::math::{round_even, to_i32};
use ip_model::DisplayItem;

use crate::base_mut;
use crate::geometry::{Measure, Point, local};
use crate::node::{ItemId, Node};
use crate::session::EditSession;
use frame::Frame;
pub use frame::Handle;
use size::{Axes, axes, is_centered, set_size};

/// Shortest side a handle leaves, the limit of the property panels.
const MIN_SIDE: f64 = 1.0;

/// A resize under way.
#[derive(Debug)]
pub(crate) struct Resize {
    id: ItemId,
    handle: Handle,
    /// The item and its frame when the handle was taken.
    start: DisplayItem,
    frame: Frame,
    from: Point,
}

/// The one item that can be resized now, and which of its sides.
fn target(session: &EditSession) -> Option<(&Node, Axes)> {
    let [id] = session.selected_ids()[..] else {
        return None;
    };
    let node = session.tree.find(id)?;
    let free = !node.is_locked() && !node.is_hidden();
    Some((node, axes(&node.item).filter(|_| free)?))
}

impl Resize {
    pub(crate) fn begin(
        session: &mut EditSession,
        handle: Handle,
        from: Point,
        measure: Measure,
    ) -> Option<Self> {
        let (node, _) = target(session)?;
        let resize = Self {
            id: node.id,
            handle,
            start: node.item.clone(),
            frame: Frame::of(&node.item, measure)?,
            from,
        };
        session.begin_drag();
        Some(resize)
    }

    /// Gives the item the size the pointer asks for, always starting from how it was.
    pub(crate) fn follow(&self, session: &mut EditSession, to: Point, now: Instant) {
        let item = self.resized(to);
        session.change(Some(now), |tree, _| {
            if let Some(node) = tree.find_mut(self.id) {
                node.item = item;
            }
        });
    }

    fn resized(&self, to: Point) -> DisplayItem {
        let frame = self.frame;
        let moved = local(to, self.from, frame.rotation);
        let (sx, sy) = self.handle.direction();
        let (sx, sy) = (f64::from(sx), f64::from(sy));
        let wanted = |side: f64, along: f64| {
            if along == 0.0 {
                return (side, false);
            }
            let length = round_even((side + along).max(MIN_SIDE));
            (length, length != round_even(side))
        };
        let (width, wider) = wanted(frame.width, sx * moved.x);
        let (height, taller) = wanted(frame.height, sy * moved.y);
        let mut item = self.start.clone();
        if wider || taller {
            let shown = set_size(&mut item, (width, height), (wider, taller));
            place(&mut item, frame, (sx, sy), shown);
        }
        item
    }
}

/// Puts the item so that the side or corner opposite to the handle stays where it was.
fn place(item: &mut DisplayItem, frame: Frame, (sx, sy): (f64, f64), (width, height): (f64, f64)) {
    let resized = Frame {
        center: frame.at(-sx / 2.0, -sy / 2.0),
        width,
        height,
        ..frame
    };
    let center = resized.at(sx / 2.0, sy / 2.0);
    let (x, y) = if is_centered(item) {
        (center.x, center.y)
    } else {
        (center.x - width / 2.0, center.y - height / 2.0)
    };
    if let Some(base) = base_mut(item) {
        (base.x, base.y) = (to_i32(round_even(x)), to_i32(round_even(y)));
    }
}

impl EditSession {
    /// The handles to draw: those of the only selected item, if it is visible, not
    /// locked and of a kind whose size can change.
    pub fn handles(&self, measure: Measure) -> Vec<(Handle, Point)> {
        let found = target(self)
            .and_then(|(node, axes)| Frame::of(&node.item, measure).map(|frame| (frame, axes)));
        let Some((frame, axes)) = found else {
            return Vec::new();
        };
        let offered = Handle::ALL.iter().filter(|handle| axes.offers(**handle));
        offered
            .map(|handle| (*handle, frame.handle(*handle)))
            .collect()
    }

    /// The handle nearest to the point, within `reach` of it along the sides of the item.
    pub fn handle_at(&self, point: Point, reach: f64, measure: Measure) -> Option<Handle> {
        let (node, _) = target(self)?;
        let rotation = node.item.base()?.rotation;
        let distance = |(handle, at): (Handle, Point)| {
            let off = local(point, at, rotation);
            let far = off.x.abs().max(off.y.abs());
            (far <= reach).then_some((handle, off.x.hypot(off.y)))
        };
        let near = self.handles(measure).into_iter().filter_map(distance);
        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|found| found.0)
    }
}
