//! SVG files drawn into pixels. The C# reads and draws them with `Svg.Skia`; here
//! `usvg` reads them and `resvg` draws them, and no other part of the program does either:
//! what it gets is a [`Picture`].
//!
//! A profile may come from somebody else, and an SVG is a program for whoever draws it:
//! a few hundred bytes can ask for minutes of work or gigabytes of memory, or end the
//! stack. So both steps run in a process of their own, the `infopanel-svg` helper, and
//! what protects the program is that process, not anything read in the file:
//!
//! - memory: its allocator stops at 512 MiB, and all that reads and draws is Rust;
//! - time: the program kills it after [`DEFAULT_LIMIT`], or the limit of its [`Reader`];
//! - a crash, an abort or an exhausted stack end the helper only, without a core dump;
//! - what comes back is read to the exact length of the size asked for, no further;
//! - no more than two helpers run at once, in the order asked;
//! - no file or address named inside an SVG is ever opened, and an SVG used as the
//!   picture of an `<image>` inside an SVG is left out.
//!
//! The only limits on the content are that a file over [`LARGEST`] is not read and that a
//! surface has no side over [`MAX_SIDE`]. What the program holds of many files is its own
//! to bound.
//!
//! What `usvg` reads and `Svg.Skia` does not (the baselines of a text, the origin of a
//! transform, the blend mode, `display` on an `svg` or `a` element and a few more, in
//! `ignored`) is hidden from it.
//!
//! Edges are antialiased otherwise than by Skia. Known to differ besides, all observed
//! with `tools/oracle/svg-known` (`tests/known.rs` holds them).
//!
//! - Not read alike: geometry written in CSS (`r`, `width`, `height` and the like in
//!   `style` or in a sheet), `!important` against `style`, `direction="rtl"`,
//!   `writing-mode="tb"`, `small-caps`, `context-stroke`, a root whose `viewBox` has five
//!   numbers, a `display:none` that a sheet puts on the root, on an inner `svg`, on an
//!   `a` or on a `symbol`, `mask-type="alpha"`, `image-rendering="optimizeSpeed"`,
//!   `patternTransform`, a `font` shorthand with a quoted family.
//! - Sizes of letters: one in `em`, in `%` or a name such as `large` is drawn much larger
//!   by the original.
//! - An animation (`animate`, `set`) is not read, where the original shows what it says
//!   at its start: a shape that fades in is not there at all.
//! - An `ellipse` with one radius is a circle here and nothing in the original.
//! - A file of 8 bits that declares `encoding="utf-16"`, or one that declares
//!   `<?xml version="1.1"?>`, is shown here and not loaded by the original.
//! - A color with its alpha in four or eight hex digits is drawn translucent, where the
//!   original does not read it and draws black.
//! - The constant column of an `feColorMatrix` weighs less than in the original, and a
//!   span with `baseline-shift="sub"` goes down less.
//! - An element with an `feDropShadow` is drawn with its shadow, where the original draws
//!   nothing of it. A raster picture inside an SVG whose checksums are wrong is left out,
//!   where the original draws it.
//! - What leaves the box of a picture is drawn up to half a side of the box beyond it
//!   (and to [`MAX_SIDE`] in all), where the original draws it however far. A root with
//!   `overflow="hidden"` or `scroll` cuts it at the box in both.

mod client;
mod document;
mod encoding;
mod fonts;
pub mod helper;
mod ignored;
mod protocol;
mod raster;
mod root;
mod size;

use std::borrow::Cow;
use std::ops::Range;

pub use client::{DEFAULT_LIMIT, Reader, may_pass};
pub use protocol::{MAX_SIDE, Picture, Request, fit};

/// No picture comes close; a larger file is not read.
pub const LARGEST: usize = 16 * 1024 * 1024;

/// Replaces ranges of `text` that do not overlap.
fn splice(text: &str, mut changes: Vec<(Range<usize>, String)>) -> Cow<'_, str> {
    if changes.is_empty() {
        return Cow::Borrowed(text);
    }
    // From the start, copying what lies between them.
    changes.sort_by_key(|(place, _)| (place.start, place.end));
    let mut changed = String::with_capacity(text.len());
    let mut done = 0;
    for (place, new) in changes {
        changed.push_str(&text[done..place.start]);
        changed.push_str(&new);
        done = place.end;
    }
    changed.push_str(&text[done..]);
    Cow::Owned(changed)
}
