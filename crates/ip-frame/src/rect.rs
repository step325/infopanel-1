//! Rectangles, cropping and splitting into tiles.

use crate::{Frame, FrameError, PixelFormat};

/// A rectangle of pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    /// Left column.
    pub x: u32,
    /// Top row.
    pub y: u32,
    /// Columns.
    pub width: u32,
    /// Rows.
    pub height: u32,
}

/// Tiles of a rectangle, row by row. Built by [`Rect::tiles`].
#[derive(Debug, Clone)]
pub struct Tiles {
    area: Rect,
    width: u32,
    height: u32,
    next: u64,
}

impl Rect {
    /// A rectangle from its top left corner and size.
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Splits into tiles no larger than the given size; the last ones of each
    /// row and column are smaller. A zero tile size gives no tiles.
    pub fn tiles(self, width: u32, height: u32) -> Tiles {
        Tiles {
            area: self,
            width,
            height,
            next: 0,
        }
    }
}

impl Iterator for Tiles {
    type Item = Rect;

    fn next(&mut self) -> Option<Rect> {
        if self.width == 0 || self.height == 0 || self.area.width == 0 {
            return None;
        }
        let columns = u64::from(self.area.width.div_ceil(self.width));
        let column = u32::try_from(self.next % columns).ok()?;
        let row = u32::try_from(self.next / columns).ok()?;
        let top = row
            .checked_mul(self.height)
            .filter(|&top| top < self.area.height)?;
        let left = column * self.width;
        self.next += 1;
        Some(Rect::new(
            self.area.x.saturating_add(left),
            self.area.y.saturating_add(top),
            self.width.min(self.area.width - left),
            self.height.min(self.area.height - top),
        ))
    }
}

impl Frame {
    fn contains(&self, rect: Rect) -> bool {
        let fits = |start: u32, size: u32, limit: u32| {
            size > 0 && start.checked_add(size).is_some_and(|end| end <= limit)
        };
        let paired = self.format() != PixelFormat::Uyvy
            || (rect.x.is_multiple_of(2) && rect.width.is_multiple_of(2));
        paired && fits(rect.x, rect.width, self.width()) && fits(rect.y, rect.height, self.height())
    }

    /// A copy of one part of the frame.
    pub fn crop(&self, rect: Rect) -> Result<Self, FrameError> {
        if !self.contains(rect) {
            return Err(FrameError::OutOfBounds(rect));
        }
        let size = self.format().bytes_per_pixel();
        let (start, length) = (rect.x as usize * size, rect.width as usize * size);
        let rows = self
            .data()
            .chunks_exact(self.stride())
            .skip(rect.y as usize);
        let data = rows
            .take(rect.height as usize)
            .flat_map(|row| &row[start..start + length])
            .copied()
            .collect();
        let out = Self::derived(rect.width, rect.height, self.format(), data);
        Ok(out.with_alpha(self.alpha()))
    }
}
