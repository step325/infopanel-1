//! Where the elements of the profile being edited are, for the hit test of the editor:
//! that of the canvas and that of the overlay window.

use std::time::Duration;

use ip_model::Guid;
use ip_render::{FrameContext, Renderer};

use super::Painting;
use crate::scenes::Scene;
use crate::studio::Measured;

/// The rectangles are measured again this often, as texts change.
const MEASURED_EVERY: Duration = Duration::from_millis(200);

/// When the profile being edited was last measured.
pub(super) type LastMeasure = Option<(Guid, Duration)>;

impl Painting {
    /// Measures the elements, if it is time to, and tells the interface when they are
    /// not where they were.
    pub(super) fn measure(
        &self,
        renderer: &mut Renderer,
        scene: &Scene,
        context: &FrameContext<'_>,
        measured: &mut LastMeasure,
    ) {
        let (guid, now) = (scene.profile.guid, context.charts.now);
        let recent = |&(of, at): &(Guid, Duration)| of == guid && now < at + MEASURED_EVERY;
        if measured.as_ref().is_some_and(recent) {
            return;
        }
        *measured = Some((guid, now));
        let Ok(bounds) = renderer.measure(&scene.profile, &scene.items, context) else {
            return;
        };
        let found = Measured::new(&bounds, &scene.items);
        let mut desk = self.studio.lock();
        if desk.measured != found {
            desk.measured = found;
            drop(desk);
            self.mail.wake();
        }
    }
}
