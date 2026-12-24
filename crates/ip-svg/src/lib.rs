//! SVG files resolved into documents Skia can draw. The C# reads them with `Svg.Skia`.
//! The SVG module of Skia covers much less, so `usvg` first resolves what it lacks (style
//! sheets, `use`, symbols, markers, entities, units, text turned into outlines) and hands
//! it a plain document. No file or address named inside an SVG is ever opened, and an SVG
//! used as the picture of an `<image>` inside an SVG is left out.
//!
//! What `usvg` reads and `Svg.Skia` does not (the baselines of a text, the origin of a
//! transform and a few more, in `ignored`) is hidden from it, and patterns are moved
//! where Skia draws them.
//!
//! A profile may come from somebody else, and a small file built on purpose ends the
//! stack or the memory inside `usvg`. So `usvg` runs in a process of its own, the
//! `infopanel-svg` helper, with a limit on memory and on time: the program starts it
//! through [`Reader`], and a helper that dies costs that picture only. No more than two
//! run at once.
//!
//! What comes out is parsed and drawn by Skia inside the program, so it has limits of its
//! own, taken on the resolved tree (`budget`): no more than 16 MiB of document, a million
//! elements once every use of a mask, clip path, pattern or filter is followed, a long
//! path or a large picture counting for several, and 256 levels of groups and references
//! one inside the other, a pattern counting for four and a filter primitive after
//! another for two. A file over 16 MiB is not read.
//!
//! Known to differ, all observed. Geometry written in CSS (`width`, `height`, `r`, `x`,
//! `y` in `style` or in a sheet), `!important` against `style`, `direction="rtl"`,
//! `writing-mode="tb"`, `small-caps` and `context-stroke` are not read alike. Nor are
//! unusual sizes of the root (`width="4em"`, a single side of zero, a `viewBox` of five
//! numbers). A file of 8 bits that declares `encoding="utf-16"`, or one that declares
//! `<?xml version="1.1"?>`, is shown here and not loaded by the original. A circle of
//! references that `usvg` does not end refuses the picture, where the original draws the
//! rest of it. A color with its alpha in eight hex digits is drawn translucent, where the
//! original does not read it and draws black. An `feFlood` merged by a filter that names
//! no color space comes out lighter. The constant column of an `feColorMatrix` weighs
//! less than in the original. A span with `baseline-shift="sub"` goes down less. Of masks
//! or clip paths chained on the elements themselves (`mask` on a `<mask>`, `clip-path` on
//! a `<clipPath>`), the writer of `usvg` keeps two levels: a longer chain is drawn
//! without the rest.

mod budget;
mod client;
mod encoding;
mod fonts;
pub mod helper;
mod ignored;
mod normalize;
mod patterns;
mod root;
mod size;

use std::borrow::Cow;
use std::ops::Range;

pub use client::Reader;

/// No picture comes close; a larger file or document is not parsed.
const LARGEST: usize = 16 * 1024 * 1024;

/// A document with nothing left to resolve.
#[derive(Debug, Clone, PartialEq)]
pub struct Plain {
    /// The SVG Skia is to draw.
    pub document: String,
    /// Width and height of its root, against which Skia draws it.
    pub canvas: (f32, f32),
    /// The natural size of the picture.
    pub size: (i32, i32),
}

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
