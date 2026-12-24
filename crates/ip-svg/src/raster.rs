//! The pixels of a document, stretched into the box asked for as `DrawPicture` of the
//! original stretches it: each side by itself, the natural size on the box. What leaves
//! the box is not cut there either.

use resvg::tiny_skia::{NonZeroRect, Pixmap, Transform};

use super::document::Document;
use super::protocol::{Header, MAX_SIDE, Request};

/// A difference this small is one of rounding, not a pixel outside the box.
const ROUNDING: f32 = 0.01;

/// The pixels beyond the two ends of one side of the box, for a picture that goes `before`
/// pixels before it and `after` pixels past it. No more than half a side each way, so the
/// surface is four boxes at most, and no longer than [`MAX_SIDE`].
fn beyond(before: f32, after: f32, side: u32) -> (u32, u32) {
    let room = MAX_SIDE - side;
    // A cast takes what is not a number for 0 and what is too large for the largest.
    let whole = |pixels: f32| (pixels - ROUNDING).ceil() as u32;
    let first = whole(before).min(side / 2).min(room);
    let second = whole(after).min(side / 2).min(room - first);
    (first, second)
}

/// Left, top, right and bottom, for what covers `bounds` once scaled into a box of `size`.
fn margins(bounds: Option<NonZeroRect>, scale: (f32, f32), size: (u32, u32)) -> [u32; 4] {
    let Some(bounds) = bounds else {
        return [0; 4];
    };
    let past = |end: f32, scale: f32, side: u32| end * scale - side as f32;
    let (left, right) = beyond(
        -bounds.left() * scale.0,
        past(bounds.right(), scale.0, size.0),
        size.0,
    );
    let (top, bottom) = beyond(
        -bounds.top() * scale.1,
        past(bounds.bottom(), scale.1, size.1),
        size.1,
    );
    [left, top, right, bottom]
}

/// The header of the answer and its pixels.
pub(crate) fn draw(document: &Document, request: Request) -> Result<(Header, Vec<u8>), String> {
    let natural = document.natural;
    let size = request.box_of(natural);
    let mut header = Header {
        natural,
        size,
        margins: [0; 4],
    };
    if size == (0, 0) {
        return Ok((header, Vec::new()));
    }
    let scale = (
        size.0 as f32 / natural.0 as f32,
        size.1 as f32 / natural.1 as f32,
    );
    let drawn = (!document.blank).then_some(&document.tree);
    let bounds = drawn.and_then(|tree| tree.root().abs_layer_bounding_box());
    if !document.clipped {
        header.margins = margins(bounds, scale, size);
    }
    let [left, top, right, bottom] = header.margins;
    let surface = Pixmap::new(left + size.0 + right, top + size.1 + bottom);
    let mut surface = surface.ok_or("no surface of that size")?;
    if let Some(tree) = drawn {
        let place = Transform::from_row(scale.0, 0.0, 0.0, scale.1, left as f32, top as f32);
        resvg::render(tree, place, &mut surface.as_mut());
    }
    let mut pixels = surface.take();
    // From RGBA to the BGRA of the program.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok((header, pixels))
}
