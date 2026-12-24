//! An SVG as the renderer holds it: its file and what the helper has drawn of it, at its
//! natural size and at the sizes elements show it at. Nothing here reads or draws an SVG.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ip_svg::Picture;
use skia_safe::{AlphaType, ColorType, Data, Image, ImageInfo, images};

/// The most sizes held of one SVG, besides the natural one.
const KEPT: usize = 4;
/// A size nobody has drawn for this long makes room for a new one.
const IDLE: Duration = Duration::from_secs(1);
/// A size nobody draws is dropped after this long, as the resized frames are.
const LIFE: Duration = Duration::from_secs(5);

/// The pixels of one drawing.
pub(crate) struct Rendition {
    /// `None` when there is nothing to draw.
    pub(crate) image: Option<Image>,
    /// The box the SVG was stretched into.
    pub(crate) size: (u32, u32),
    /// How far the image goes beyond the box: left, top, right, bottom.
    pub(crate) margins: [u32; 4],
}

impl Rendition {
    fn new(picture: &Picture) -> Result<Self, String> {
        let (width, height) = (picture.width() as i32, picture.height() as i32);
        let image = if width > 0 && height > 0 {
            let color = (ColorType::BGRA8888, AlphaType::Premul);
            let info = ImageInfo::new((width, height), color.0, color.1, None);
            let data = Data::new_copy(&picture.pixels);
            let image = images::raster_from_data(&info, data, width as usize * 4);
            Some(image.ok_or("cannot make an image of the SVG")?)
        } else {
            None
        };
        Ok(Self {
            image,
            size: picture.size,
            margins: picture.margins,
        })
    }
}

/// One size beside the natural one.
struct Slot {
    drawn: Option<Rendition>,
    used: Duration,
    /// The ticket of the drawing on its way.
    pending: Option<u64>,
    /// What is here, if anything, is not the file at this size.
    stale: bool,
}

/// A loaded SVG.
pub(crate) struct Vector {
    bytes: Arc<[u8]>,
    natural: (i32, i32),
    base: Rendition,
    sizes: HashMap<(u32, u32), Slot>,
}

impl Vector {
    /// The file and its drawing at the natural size.
    pub(crate) fn new(bytes: Arc<[u8]>, picture: &Picture) -> Result<Self, String> {
        Ok(Self {
            bytes,
            natural: picture.natural,
            base: Rendition::new(picture)?,
            sizes: HashMap::new(),
        })
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        self.natural
    }

    /// Notes that `size` is shown at `now`, and gives the file back when a drawing at
    /// that size is to be asked for. With no room for one more, the picture is stretched.
    pub(crate) fn want(&mut self, size: (u32, u32), now: Duration) -> Option<Arc<[u8]>> {
        // A picture without a natural size has nothing to show at any other.
        let empty = ip_svg::fit(self.natural.0, self.natural.1) == (0, 0);
        if empty || size == self.base.size {
            return None;
        }
        if !self.sizes.contains_key(&size) && !self.make_room(now) {
            return None;
        }
        let slot = self.sizes.entry(size).or_insert(Slot {
            drawn: None,
            used: now,
            pending: None,
            stale: true,
        });
        slot.used = now;
        (slot.stale && slot.pending.is_none()).then(|| self.bytes.clone())
    }

    /// Whether one more size fits, after dropping the longest unused if it may go.
    fn make_room(&mut self, now: Duration) -> bool {
        if self.sizes.len() < KEPT {
            return true;
        }
        let idle = self
            .sizes
            .iter()
            .filter(|(_, slot)| slot.pending.is_none() && now.saturating_sub(slot.used) >= IDLE);
        let oldest = idle.min_by_key(|(_, slot)| slot.used);
        let oldest = oldest.map(|(&size, _)| size);
        oldest.is_some_and(|size| self.sizes.remove(&size).is_some())
    }

    /// The drawing of `size` is on its way, under `ticket`.
    pub(crate) fn asked(&mut self, size: (u32, u32), ticket: u64) {
        if let Some(slot) = self.sizes.get_mut(&size) {
            slot.pending = Some(ticket);
            slot.stale = false;
        }
    }

    /// Whether the drawing of `size` under `ticket` is still waited for.
    pub(crate) fn expects(&self, size: (u32, u32), ticket: u64) -> bool {
        let slot = self.sizes.get(&size);
        slot.is_some_and(|slot| slot.pending == Some(ticket))
    }

    /// Takes the drawing of `size`.
    pub(crate) fn accept(&mut self, size: (u32, u32), picture: &Picture) -> Result<(), String> {
        let drawn = Rendition::new(picture)?;
        if let Some(slot) = self.sizes.get_mut(&size) {
            slot.pending = None;
            slot.drawn = Some(drawn);
        }
        Ok(())
    }

    /// What to show in a box of `size`: its own drawing, or meanwhile the smallest one
    /// that covers it, or else the largest.
    pub(crate) fn shown(&self, size: (u32, u32)) -> &Rendition {
        if let Some(drawn) = self.sizes.get(&size).and_then(|slot| slot.drawn.as_ref()) {
            return drawn;
        }
        if size == self.base.size {
            return &self.base;
        }
        let others = self.sizes.values().filter_map(|slot| slot.drawn.as_ref());
        let all = std::iter::once(&self.base).chain(others);
        let area = |drawn: &&Rendition| u64::from(drawn.size.0) * u64::from(drawn.size.1);
        let covers = |drawn: &&Rendition| drawn.size.0 >= size.0 && drawn.size.1 >= size.1;
        let covering = all.clone().filter(covers).min_by_key(area);
        covering
            .or_else(|| all.max_by_key(area))
            .unwrap_or(&self.base)
    }

    /// Keeps showing the sizes of `older`, the file as it was, until each is drawn anew.
    pub(crate) fn adopt(&mut self, older: &mut Self) {
        self.sizes = std::mem::take(&mut older.sizes);
        for slot in self.sizes.values_mut() {
            slot.pending = None;
            slot.stale = true;
        }
    }

    pub(crate) fn sweep(&mut self, now: Duration) {
        self.sizes
            .retain(|_, slot| now.saturating_sub(slot.used) < LIFE);
    }
}

#[cfg(test)]
mod tests;
