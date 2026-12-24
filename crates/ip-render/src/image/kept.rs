//! The pictures some frames asked for, kept while no frame asks for them, as
//! `TouchProfileImages` of the C# does for the previews of the profiles
//! (`ProfilePreviewCoordinator.cs:107-116`). Videos are not kept: only so many play at
//! once, and one of a preview would hold the place of one on a screen.

use std::collections::HashSet;
use std::time::Duration;

use crate::Renderer;

/// The pictures asked for by some frames, by their paths and addresses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AskedPictures(HashSet<String>);

impl Renderer {
    /// From now on the pictures the frames ask for are noted.
    pub fn start_noting(&mut self) {
        self.images.store.noted = Some(HashSet::new());
    }

    /// Those asked for since [`Renderer::start_noting`], which is over.
    pub fn take_noted(&mut self) -> AskedPictures {
        AskedPictures(self.images.store.noted.take().unwrap_or_default())
    }

    /// Keeps `pictures` as if a frame asked for them at `now`, the time of
    /// [`crate::ChartClock::now`]. One that is not in memory is not loaded.
    pub fn keep_pictures(&mut self, pictures: &AskedPictures, now: Duration) {
        self.images.store.keep(&pictures.0, now);
    }
}
