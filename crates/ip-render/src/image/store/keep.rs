//! Pictures held in memory though no frame asks for them.

use std::collections::HashSet;
use std::time::Duration;

use super::ImageStore;

impl ImageStore {
    /// Those of `sources` that are loaded count as asked for at `now`.
    pub(in crate::image) fn keep(&mut self, sources: &HashSet<String>, now: Duration) {
        for source in sources {
            if let Some(entry) = self.entries.get_mut(source) {
                entry.used = now;
            }
        }
    }
}
