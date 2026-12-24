//! What the interface has the drawing thread make besides the frames of the windows,
//! the previews of the cards, the pictures of the panels and the rectangles of the
//! canvas, and where they come back.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_frame::Frame;
use ip_model::{DisplayItem, Guid, ItemId};
use ip_render::ItemBounds;
use ip_ui::{Bounds, Thumbnail};

use crate::drawing::Marks;

/// Where the elements of the profile on the canvas are, as whoever draws them knows.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Measured(HashMap<ItemId, (ItemBounds, i32, i32)>);

impl Measured {
    /// `bounds` of the renderer, with the position each element was measured at.
    pub(crate) fn new(bounds: &HashMap<ItemId, ItemBounds>, items: &[DisplayItem]) -> Self {
        let mut found = HashMap::new();
        let mut left: Vec<&DisplayItem> = items.iter().collect();
        while let Some(item) = left.pop() {
            if let DisplayItem::Group(group) = item {
                left.extend(&group.items);
                continue;
            }
            let measured = item.base().and_then(|base| {
                let rect = bounds.get(&base.id)?;
                Some((base.id, (*rect, base.x, base.y)))
            });
            found.extend(measured);
        }
        Self(found)
    }

    /// The rectangle of an element, moved with it since it was measured; `None` for a
    /// group and for what has not been drawn yet or covers nothing.
    pub(crate) fn bounds(&self, item: &DisplayItem) -> Option<Bounds> {
        let base = item.base()?;
        let (rect, x, y) = self.0.get(&base.id)?;
        let across = (i64::from(base.x) - i64::from(*x)) as f32;
        let down = (i64::from(base.y) - i64::from(*y)) as f32;
        let covers = rect.right > rect.left && rect.bottom > rect.top;
        covers.then(|| {
            Bounds::new(
                rect.left + across,
                rect.top + down,
                rect.right + across,
                rect.bottom + down,
            )
        })
    }
}

/// What is asked and what is made.
#[derive(Default)]
pub(crate) struct Desk {
    /// The cards on the screen.
    pub(crate) previews: Vec<Guid>,
    /// The profile of the canvas of the Design page.
    pub(crate) canvas: Option<Guid>,
    /// The profile being edited, whose elements are measured.
    pub(crate) edited: Option<Guid>,
    /// What its overlay window shows of the editing.
    pub(crate) marks: Option<Marks>,
    /// The pictures of the panels on the screen.
    pub(crate) thumbnails: Vec<Thumbnail>,
    /// Files and addresses to be read again.
    pub(crate) stale: Vec<String>,
    /// Previews drawn and not yet taken.
    pub(crate) made_previews: HashMap<Guid, Frame>,
    /// Pictures drawn and not yet taken.
    pub(crate) made_thumbnails: HashMap<Thumbnail, Frame>,
    /// The rectangles of the profile being edited.
    pub(crate) measured: Measured,
    /// Why no video can be played, found out and not yet taken.
    pub(crate) no_videos: Option<String>,
}

/// The desk shared by the two threads.
#[derive(Clone, Default)]
pub(crate) struct Studio(Arc<Mutex<Desk>>);

impl Studio {
    pub(crate) fn lock(&self) -> MutexGuard<'_, Desk> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use ip_model::{DisplayItem, ShapeItem};
    use ip_render::ItemBounds;
    use ip_ui::Bounds;

    use super::Measured;

    #[test]
    fn a_rectangle_follows_its_element_until_it_is_measured_again() {
        let mut shape = ShapeItem::default();
        (shape.base.x, shape.base.y) = (10, 20);
        let item = DisplayItem::Shape(shape.clone());
        let rect = ItemBounds {
            left: 10.0,
            top: 20.0,
            right: 40.0,
            bottom: 60.0,
            rotation: 0,
        };
        let measured = Measured::new(
            &HashMap::from([(shape.base.id, rect)]),
            std::slice::from_ref(&item),
        );
        assert_eq!(
            measured.bounds(&item),
            Some(Bounds::new(10.0, 20.0, 40.0, 60.0))
        );
        (shape.base.x, shape.base.y) = (15, 0);
        let moved = measured.bounds(&DisplayItem::Shape(shape));
        assert_eq!(moved, Some(Bounds::new(15.0, 0.0, 45.0, 40.0)));
        let other = DisplayItem::Shape(ShapeItem::default());
        assert_eq!(measured.bounds(&other), None);
    }
}
