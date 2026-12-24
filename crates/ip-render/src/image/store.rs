//! The pictures in memory, one per path or address (`Cache.cs`): loaded in the
//! background, dropped when not asked for, downloaded again at the interval of whoever
//! draws them.

mod arrival;
mod entry;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use super::asset::Asset;
use super::loader::Loader;
use super::vector::Rendition;
use entry::Entry;

/// Failures kept for whoever writes the log.
const ERRORS_KEPT: usize = 100;

/// A picture that could not be loaded or refreshed, for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageLoadError {
    /// Its path or address.
    pub source: String,
    /// What went wrong.
    pub reason: String,
}

/// What the element asking for a picture wants of it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Wanted {
    /// Never dropped, as the images of a gauge.
    pub(crate) persistent: bool,
    /// Seconds between downloads, 0 for never.
    pub(crate) refresh_interval: i32,
    /// The path was made by the program from the assets folder, not taken from the
    /// profile.
    pub(crate) from_assets: bool,
}

/// A first load that has not arrived.
struct Pending {
    ticket: u64,
    asked: Duration,
    persistent: bool,
}

#[derive(Default)]
pub(crate) struct ImageStore {
    entries: HashMap<String, Entry>,
    pending: HashMap<String, Pending>,
    pub(crate) loader: Loader,
    errors: Vec<ImageLoadError>,
    /// The sources already reported as not to be opened.
    refused: HashSet<String>,
}

impl ImageStore {
    /// The picture of `key`, or `None` while its first load is on its way.
    pub(crate) fn get(&mut self, key: &str, wanted: Wanted, now: Duration) -> Option<&mut Asset> {
        if self
            .entries
            .get(key)
            .is_some_and(|entry| entry.expired(now))
        {
            self.entries.remove(key);
        }
        let Some(entry) = self.entries.get_mut(key) else {
            let loader = &mut self.loader;
            self.pending
                .entry(key.to_owned())
                .or_insert_with(|| Pending {
                    ticket: loader.request(key, wanted.from_assets),
                    asked: now,
                    persistent: wanted.persistent,
                });
            return None;
        };
        entry.used = now;
        if entry.due(key, wanted.refresh_interval, now) {
            entry.refresh(self.loader.request(key, false), wanted.persistent, now);
        }
        Some(&mut entry.asset)
    }

    /// The picture of `key` already asked for in this frame.
    pub(crate) fn asset(&mut self, key: &str) -> Option<&mut Asset> {
        self.entries.get_mut(key).map(|entry| &mut entry.asset)
    }

    /// What to show of the SVG of `key` in a box of `size`, asking for a drawing at that
    /// size when there is none.
    pub(crate) fn svg(&mut self, key: &str, size: (u32, u32), now: Duration) -> Option<&Rendition> {
        let Asset::Svg(vector) = &mut self.entries.get_mut(key)?.asset else {
            return None;
        };
        if let Some(bytes) = vector.want(size, now) {
            vector.asked(size, self.loader.redraw(key, bytes, size));
        }
        Some(vector.shown(size))
    }

    fn report(&mut self, source: String, reason: String) {
        if self.errors.len() < ERRORS_KEPT {
            self.errors.push(ImageLoadError { source, reason });
        }
    }

    /// Records, once and not at every frame, a source that is not to be opened.
    pub(crate) fn refuse(&mut self, source: String, reason: &str) {
        if self.refused.insert(source.clone()) {
            self.report(source, reason.to_owned());
        }
    }

    /// Drops what has not been asked for, and resized frames not drawn.
    pub(crate) fn sweep(&mut self, now: Duration) {
        self.entries.retain(|_, entry| !entry.expired(now));
        for entry in self.entries.values_mut() {
            entry.asset.sweep(now);
        }
    }

    /// Forgets `key`, so that the next request loads it again.
    pub(crate) fn invalidate(&mut self, key: &str) {
        self.entries.remove(key);
        self.pending.remove(key);
        self.refused.remove(key);
    }

    pub(crate) fn take_errors(&mut self) -> Vec<ImageLoadError> {
        std::mem::take(&mut self.errors)
    }
}
