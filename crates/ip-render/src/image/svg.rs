//! SVG files, drawn as vectors at every frame (`CanvasExtensions.DrawPicture`). The C#
//! reads them with `Svg.Skia`. The SVG module of Skia covers much less, so `usvg` first
//! resolves what it lacks (style sheets, `use`, symbols, markers, entities, units, text
//! turned into outlines) and hands it a plain document. No file or address named inside
//! an SVG is ever opened.
//!
//! What `usvg` reads and `Svg.Skia` does not (the baselines of a text, the origin of a
//! transform) is hidden from it, and patterns are moved where Skia draws them.
//!
//! A profile may come from somebody else, so these are refused: a document over 16 MiB,
//! one whose references go round in a circle or make more than a million elements of it,
//! one that draws more than 16 MiB once they are resolved, and one nested too deeply.
//! The original draws some of them, such as a long chain of masks.
//!
//! Known to differ, all observed: an SVG used as the picture of an `<image>` inside an
//! SVG is left out. A color with its alpha in eight hex digits is drawn translucent,
//! where the original does not read it and draws black. An `feFlood` merged by a filter
//! that names no color space comes out lighter. The constant column of an
//! `feColorMatrix` weighs less than in the original. A span with `baseline-shift="sub"`
//! goes down less.

mod encoding;
mod expansion;
mod fonts;
mod ignored;
mod normalize;
mod patterns;
mod references;
mod root;
mod size;

use std::borrow::Cow;
use std::ops::Range;

pub(crate) use normalize::Plain;

use skia_safe::{Canvas, FontMgr, Point, Size, svg};

/// No picture comes close; a larger document is not parsed.
const LARGEST: usize = 16 * 1024 * 1024;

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

impl Plain {
    /// Reads the file, which may take long: not for the drawing thread.
    pub(crate) fn read(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > LARGEST {
            return Err("the SVG is too large".to_owned());
        }
        normalize::normalize(bytes)
    }
}

/// A parsed SVG and its natural size.
pub(crate) struct Drawing {
    dom: svg::Dom,
    size: (i32, i32),
}

impl Drawing {
    pub(crate) fn new(plain: &Plain) -> Result<Self, String> {
        let dom = svg::Dom::from_bytes(plain.document.as_bytes(), FontMgr::new());
        let mut dom = dom.map_err(|error| error.to_string())?;
        dom.set_container_size(Size::new(plain.canvas.0, plain.canvas.1));
        Ok(Self {
            dom,
            size: plain.size,
        })
    }

    #[cfg(test)]
    fn load(bytes: &[u8]) -> Result<Self, String> {
        Self::new(&Plain::read(bytes)?)
    }

    /// The size an element without one of its own takes: that of the `CullRect`.
    pub(crate) fn size(&self) -> (i32, i32) {
        self.size
    }

    /// Stretches the document into the box and turns it. The centre of the turn takes
    /// half the *width* for the height too, as the C# does: a picture that is not square
    /// moves when turned. Opacity is ignored there, so it is not asked here.
    pub(crate) fn draw(&self, canvas: &Canvas, x: i32, y: i32, size: (i32, i32), degrees: i32) {
        if self.size.0 <= 0 || self.size.1 <= 0 {
            return;
        }
        let (x, y) = (x as f32, y as f32);
        let (width, height) = (size.0 as f32, size.1 as f32);
        let half = width / 2.0;
        let centre = Point::new((x + half).trunc(), (y + half).trunc());
        canvas.save();
        canvas.translate(centre);
        canvas.rotate(degrees as f32, None);
        canvas.translate(-centre);
        canvas.translate((x, y));
        canvas.scale((width / self.size.0 as f32, height / self.size.1 as f32));
        self.dom.render(canvas);
        canvas.restore();
    }
}

#[cfg(test)]
mod tests;
