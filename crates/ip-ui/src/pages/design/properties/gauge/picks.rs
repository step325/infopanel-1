//! The images picked in the list of a gauge, as a `ListView` with
//! `SelectionMode="Extended"`, and what the buttons do to them. They are known by their
//! identity, so that undoing or showing another gauge cannot move a pick to another image.

use std::collections::HashSet;

use ip_model::{GaugeImage, ItemId};

/// The picked images.
#[derive(Default)]
pub(crate) struct Picks {
    picked: HashSet<ItemId>,
    /// Where a range with Shift starts.
    anchor: Option<ItemId>,
}

fn id(image: &GaugeImage) -> Option<ItemId> {
    match image {
        GaugeImage::Image(image) => Some(image.base.id),
        GaugeImage::Opaque(_) => None,
    }
}

impl Picks {
    pub(super) fn holds(&self, image: &GaugeImage) -> bool {
        id(image).is_some_and(|id| self.picked.contains(&id))
    }

    /// A click on the image at `row`, with Ctrl (`add`) or Shift (`range`).
    pub(super) fn click(&mut self, images: &[GaugeImage], row: usize, add: bool, range: bool) {
        let Some(clicked) = images.get(row).and_then(id) else {
            return;
        };
        let place = |wanted| images.iter().position(|image| id(image) == Some(wanted));
        let from = self.anchor.and_then(place).filter(|_| range);
        if let Some(from) = from {
            let span = from.min(row)..=from.max(row);
            let inside = images
                .iter()
                .enumerate()
                .filter(|(at, _)| span.contains(at));
            self.picked = inside.filter_map(|(_, image)| id(image)).collect();
            return;
        }
        self.anchor = Some(clicked);
        if !add {
            self.picked = HashSet::from([clicked]);
        } else if !self.picked.remove(&clicked) {
            self.picked.insert(clicked);
        }
    }

    /// Swaps the first picked image with the one before it, or after it.
    pub(super) fn shift(&self, images: &mut [GaugeImage], up: bool) {
        let Some(at) = images.iter().position(|image| self.holds(image)) else {
            return;
        };
        let other = if up { at.checked_sub(1) } else { Some(at + 1) };
        if let Some(other) = other.filter(|&other| other < images.len()) {
            images.swap(at, other);
        }
    }

    pub(super) fn delete(&mut self, images: &mut Vec<GaugeImage>) {
        images.retain(|image| !self.holds(image));
        self.picked.clear();
    }
}
