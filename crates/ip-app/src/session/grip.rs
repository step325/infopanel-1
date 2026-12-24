//! Where a left press on an overlay window takes the selected elements instead of the
//! window. The program writes it and the window thread reads it: it answers a press at
//! once, without waiting for the program.

use std::sync::{Arc, Mutex, PoisonError};

use ip_editor::{Bounds, contains};
use ip_model::Guid;
use ip_overlay::Point;

/// The profile being edited and the rectangles of its selected elements, each with its
/// rotation.
pub(crate) type Held = Option<(Guid, Vec<(Bounds, i32)>)>;

/// The grip shared by the two threads; clones share it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Grip(Arc<Mutex<Held>>);

impl Grip {
    pub(crate) fn set(&self, held: Held) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = held;
    }

    /// Whether a point of the window of `profile` is on a selected element.
    pub(crate) fn holds(&self, profile: Guid, at: Point) -> bool {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let point = ip_editor::Point::new(f64::from(at.x), f64::from(at.y));
        held.as_ref().is_some_and(|(of, areas)| {
            let under = |&(bounds, rotation): &(Bounds, i32)| contains(bounds, rotation, point);
            *of == profile && areas.iter().any(under)
        })
    }
}
