//! A profile drawn once, for a file: unlike a window, it cannot wait for the next frame
//! to show what is still loading.

use std::path::Path;
use std::time::{Duration, Instant};

use ip_model::{DisplayItem, Profile};

use crate::{Decorations, FrameContext, ItemFailure, Pixels, RenderError, Renderer};

/// The frames it takes at most: one asks for the pictures, the next may ask for others,
/// as a gauge does once its needle is in place.
const ROUNDS: usize = 4;

impl Renderer {
    /// Draws the profile and saves it as PNG at `path`, after waiting up to `timeout`
    /// for its pictures; what has not arrived by then shows as while loading. Returns
    /// the elements left out. Loads that failed are in
    /// [`take_image_errors`](Renderer::take_image_errors).
    pub fn save_png(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
        decorations: &Decorations<'_>,
        path: &Path,
        timeout: Duration,
    ) -> Result<Vec<ItemFailure>, RenderError> {
        let started = Instant::now();
        let mut rendered = self.render_decorated(profile, items, context, decorations)?;
        for _ in 1..ROUNDS {
            let left = timeout.saturating_sub(started.elapsed());
            if !self.images_pending() || !self.wait_for_images(left) {
                break;
            }
            rendered = self.render_decorated(profile, items, context, decorations)?;
        }
        let png = Pixels::from_frame(&rendered.frame)?.to_png()?;
        std::fs::write(path, png).map_err(|error| RenderError::Save(error.to_string()))?;
        Ok(rendered.failures)
    }
}
