//! The frames at the sizes they are drawn at, resized once with the Mitchell filter.
//! The size is part of the key: two elements showing one file at two sizes do not undo
//! each other, as they do in the C#.

use std::collections::HashMap;
use std::time::Duration;

use skia_safe::{AlphaType, ColorType, CubicResampler, Data, Image, ImageInfo, Pixmap, images};

use super::{Animation, pixels};
use crate::RenderError;

/// A size nobody draws is dropped after this long.
const LIFE: Duration = Duration::from_secs(5);
/// Above this many frames only the current one is kept, as in the Linux port.
const ALL_KEPT: usize = 8;

#[derive(Default)]
struct Size {
    frames: HashMap<usize, Image>,
    used: Duration,
}

#[derive(Default)]
pub(super) struct Scaled(HashMap<(i32, i32), Size>);

impl Animation {
    /// Frame `index` at `size`; `keep` is the `Cache` of the element.
    pub(crate) fn scaled(
        &mut self,
        index: usize,
        size: (i32, i32),
        keep: bool,
        now: Duration,
    ) -> Result<Image, RenderError> {
        if let Some(entry) = self.scaled.0.get_mut(&size) {
            entry.used = now;
            if let Some(image) = entry.frames.get(&index) {
                return Ok(image.clone());
            }
        }
        let image = self.resize(index, size)?;
        if keep {
            let many = self.frames() > ALL_KEPT;
            let entry = self.scaled.0.entry(size).or_default();
            entry.used = now;
            if many {
                entry.frames.clear();
            }
            entry.frames.insert(index, image.clone());
        }
        Ok(image)
    }

    /// `SKBitmap.Resize` of the composed frame.
    fn resize(&mut self, index: usize, size: (i32, i32)) -> Result<Image, RenderError> {
        let (width, height) = size;
        let error = RenderError::Surface { width, height };
        let too_large = pixels(width, height) > self.limit;
        // A size no larger than the file, which was reduced to be held, is drawn by
        // stretching what is here.
        let stretched = too_large && width <= self.natural.0 && height <= self.natural.1;
        if width <= 0 || height <= 0 || too_large && !stretched {
            return Err(error);
        }
        self.compose(index)?;
        let row = self.info.min_row_bytes();
        if stretched {
            let data = Data::new_copy(&self.frame);
            return images::raster_from_data(&self.info, data, row).ok_or(error);
        }
        let source = Pixmap::new(&self.info, &mut self.frame, row).ok_or(error.clone())?;
        let target = ImageInfo::new(size, ColorType::N32, AlphaType::Premul, None);
        let mut data = vec![0; width as usize * height as usize * 4];
        let row = width as usize * 4;
        let mut scaled = Pixmap::new(&target, &mut data, row).ok_or(error.clone())?;
        if !source.scale_pixels(&mut scaled, CubicResampler::mitchell()) {
            return Err(RenderError::Picture("resize"));
        }
        images::raster_from_data(&target, Data::new_copy(&data), row).ok_or(error)
    }

    pub(crate) fn sweep(&mut self, now: Duration) {
        self.scaled
            .0
            .retain(|_, size| now.saturating_sub(size.used) < LIFE);
    }
}

#[cfg(test)]
impl Animation {
    /// How many frames are kept at `size`.
    pub(crate) fn kept(&self, size: (i32, i32)) -> usize {
        self.scaled.0.get(&size).map_or(0, |size| size.frames.len())
    }
}
