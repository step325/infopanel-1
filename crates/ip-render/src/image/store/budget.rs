//! What the SVG pictures of one renderer may hold: a profile names as many files as it
//! likes, shown as large as it likes. What does not fit is drawn smaller and stretched,
//! and drawn whole once there is room.

use std::time::Duration;

use super::super::asset::Asset;
use super::super::vector::{Vector, bytes_of};
use super::ImageStore;

/// The most bytes of drawn SVG pixels: four pictures of the largest surface.
const PIXELS: usize = 256 << 20;
/// The most bytes of SVG files, kept for the drawings to come.
const FILES: usize = 128 << 20;
/// A drawing shown more recently than this makes no room for another.
const IDLE: Duration = Duration::from_secs(1);

/// The two limits.
pub(crate) struct Budget {
    pub(crate) pixels: usize,
    pub(crate) files: usize,
}

impl Default for Budget {
    fn default() -> Self {
        Self {
            pixels: PIXELS,
            files: FILES,
        }
    }
}

/// `size`, halved until its pixels fit in `free`; `None` when not even one does.
pub(super) fn within(size: (u32, u32), free: usize) -> Option<(u32, u32)> {
    let (mut width, mut height) = size;
    while bytes_of((width, height)) > free {
        if (width, height) == (1, 1) {
            return None;
        }
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
    }
    Some((width, height))
}

impl ImageStore {
    fn vectors(&self) -> impl Iterator<Item = (&String, &Vector)> {
        self.entries
            .iter()
            .filter_map(|(key, entry)| match &entry.asset {
                Asset::Svg(vector) => Some((key, &**vector)),
                _ => None,
            })
    }

    /// The bytes of drawn pixels held and set aside.
    pub(super) fn held(&self) -> usize {
        self.vectors().map(|(_, vector)| vector.held()).sum()
    }

    /// Drops the drawings longest unseen until `wanted` more bytes fit, as far as there
    /// are any to drop, and returns what is free. `replaced` bytes are of a drawing that
    /// goes when the wanted one comes: they count as free.
    pub(super) fn room(&mut self, wanted: usize, replaced: usize, now: Duration) -> usize {
        let limit = self.budget.pixels;
        let kept = |store: &Self| store.held().saturating_sub(replaced);
        while kept(self).saturating_add(wanted) > limit {
            let Some(before) = now.checked_sub(IDLE) else {
                break;
            };
            let idle = self.vectors().flat_map(|(key, vector)| {
                let idle = vector.idle(before);
                idle.map(move |(used, size, _)| (used, size, key))
            });
            let Some((_, size, key)) = idle.min_by_key(|&(used, ..)| used) else {
                break;
            };
            let key = key.clone();
            if let Some(Asset::Svg(vector)) = self.entries.get_mut(&key).map(|e| &mut e.asset) {
                vector.drop_drawing(size);
            }
        }
        limit.saturating_sub(kept(self))
    }

    /// Whether [`Self::room`] would find `wanted` bytes, without dropping anything.
    pub(super) fn would_fit(&self, wanted: usize, replaced: usize, now: Duration) -> bool {
        let idle: usize = now.checked_sub(IDLE).map_or(0, |before| {
            let idle = self.vectors().flat_map(|(_, vector)| vector.idle(before));
            idle.map(|(.., bytes)| bytes).sum()
        });
        let kept = self.held().saturating_sub(replaced).saturating_sub(idle);
        kept.saturating_add(wanted) <= self.budget.pixels
    }

    /// Whether the file of `length` bytes of `key` can be held with the others.
    pub(super) fn file_fits(&self, key: &str, length: usize) -> bool {
        let others = self.vectors().filter(|&(other, _)| other != key);
        let held: usize = others.map(|(_, vector)| vector.file().len()).sum();
        held.saturating_add(length) <= self.budget.files
    }
}

#[cfg(test)]
mod tests;
