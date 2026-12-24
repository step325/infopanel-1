//! Changed rectangles between two frames, for the serial Turing screens.
//! Port of `Extensions/SKBitmapComparison.cs`, merge order included.

use crate::{Frame, FrameError, PixelFormat, Rect};

/// Size of the compared sectors and of the largest merged rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectorGrid {
    sector: (u32, u32),
    max: (u32, u32),
}

impl SectorGrid {
    /// Sectors of `sector_width` x `sector_height` pixels, merged up to
    /// `max_width` x `max_height`.
    pub const fn new(
        sector_width: u32,
        sector_height: u32,
        max_width: u32,
        max_height: u32,
    ) -> Self {
        let sector = (sector_width, sector_height);
        Self {
            sector,
            max: (max_width, max_height),
        }
    }
}

/// Whether any byte inside the rectangle differs.
fn differs(previous: &Frame, current: &Frame, rect: Rect) -> bool {
    let size = current.format().bytes_per_pixel();
    let (start, length) = (rect.x as usize * size, rect.width as usize * size);
    (rect.y..rect.y + rect.height).any(|y| {
        let from = y as usize * current.stride() + start;
        previous.data()[from..from + length] != current.data()[from..from + length]
    })
}

/// Edge or corner contact, or overlap.
fn adjacent(a: Rect, b: Rect) -> bool {
    let (a_right, a_bottom) = (a.x + a.width, a.y + a.height);
    let (b_right, b_bottom) = (b.x + b.width, b.y + b.height);
    let rows_touch = a_bottom >= b.y && a.y <= b_bottom;
    let columns_touch = a_right >= b.x && a.x <= b_right;
    let overlap = a.x < b_right && b.x < a_right && a.y < b_bottom && b.y < a_bottom;
    ((a_right == b.x || a.x == b_right) && rows_touch)
        || ((a_bottom == b.y || a.y == b_bottom) && columns_touch)
        || overlap
}

/// The smallest rectangle holding both.
fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    let right = (a.x + a.width).max(b.x + b.width);
    let bottom = (a.y + a.height).max(b.y + b.height);
    Rect::new(x, y, right - x, bottom - y)
}

/// Absorbs into `current` every unused rectangle after `seed` that touches it and
/// keeps it within the limit, rescanning until nothing more fits.
fn grow(rects: &[Rect], used: &mut [bool], seed: usize, max: (u32, u32)) -> Rect {
    let mut current = rects[seed];
    let mut merged = true;
    while merged {
        merged = false;
        for (&other, used) in rects.iter().zip(used.iter_mut()).skip(seed + 1) {
            let joined = union(current, other);
            let fits = joined.width <= max.0 && joined.height <= max.1;
            if !*used && fits && adjacent(current, other) {
                (current, *used, merged) = (joined, true, true);
            }
        }
    }
    current
}

/// Greedy merge of rectangles sorted by top, then left. The result may cover
/// sectors that did not change.
fn combine(rects: &[Rect], max: (u32, u32)) -> Vec<Rect> {
    let mut used = vec![false; rects.len()];
    let mut result = Vec::new();
    for seed in 0..rects.len() {
        if !used[seed] {
            result.push(grow(rects, &mut used, seed, max));
        }
    }
    result
}

/// The rectangles to send so that `previous` on screen becomes `current`.
pub fn changed_rects(
    previous: &Frame,
    current: &Frame,
    grid: SectorGrid,
) -> Result<Vec<Rect>, FrameError> {
    let shape = |frame: &Frame| (frame.width(), frame.height(), frame.format());
    if shape(previous) != shape(current) {
        return Err(FrameError::Mismatch);
    }
    if current.format() == PixelFormat::Uyvy {
        return Err(FrameError::Unsupported(PixelFormat::Uyvy));
    }
    let (width, height) = grid.sector;
    if width == 0 || height == 0 {
        return Err(FrameError::EmptySector);
    }
    let whole = Rect::new(0, 0, current.width(), current.height());
    let changed: Vec<Rect> = whole
        .tiles(width, height)
        .filter(|&sector| differs(previous, current, sector))
        .collect();
    if width >= grid.max.0 && height >= grid.max.1 {
        return Ok(changed);
    }
    Ok(combine(&changed, grid.max))
}
