//! The video an element shows, as the drawing asks for it.

use ip_video::VideoLocation;

use super::found::Found;
use super::source::video_location;
use super::video::NOT_PLAYED;
use crate::scene::Painter;

impl Painter<'_, '_> {
    /// The video at `key`, a local file; `None` while it is opened.
    pub(super) fn video(&mut self, key: &str, volume: i32) -> Option<Found> {
        let now = self.context.charts.now;
        let shot = match video_location(key) {
            Some(VideoLocation::File) => self.images.videos.shot(key, volume, now),
            _ => Err(NOT_PLAYED),
        };
        match shot {
            Ok(Some(shot)) => Some(Found::Video(shot)),
            Ok(None) => self.images.videos.failed(key).then_some(Found::Unplayable),
            Err(reason) => {
                self.images.store.refuse(key.to_owned(), reason);
                Some(Found::Unplayable)
            }
        }
    }
}
