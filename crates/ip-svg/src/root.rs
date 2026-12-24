//! What the root of a file says of its size, as `Svg.Skia` reads it (observed with
//! `tools/oracle/images`): `style` wins over the attribute, what cannot be read counts
//! as `100%` of the view box, and a side of no pixels, or in `em` or `ex`, leaves the
//! picture blank at the size of the view box.

use std::ops::Range;

use resvg::usvg::roxmltree::{Document, Node};

use super::splice;

/// The units of a length, in pixels at 96 per inch.
const UNITS: [(&str, f32); 7] = [
    ("px", 1.0),
    ("pt", 96.0 / 72.0),
    ("pc", 16.0),
    ("mm", 96.0 / 25.4),
    ("cm", 96.0 / 2.54),
    ("in", 96.0),
    ("", 1.0),
];

#[derive(Clone, Copy)]
enum Length {
    Pixels(f32),
    Percent(f32),
    /// `em` and `ex`.
    OfFont,
}

fn number(text: &str) -> Option<f32> {
    text.trim()
        .parse()
        .ok()
        .filter(|number: &f32| number.is_finite())
}

fn length(written: &str) -> Option<Length> {
    let written = written.trim().to_ascii_lowercase();
    if let Some(percent) = written.strip_suffix('%') {
        return number(percent).map(Length::Percent);
    }
    if written.ends_with("rem") {
        return None;
    }
    let of_font = ["em", "ex"]
        .iter()
        .find_map(|unit| written.strip_suffix(unit));
    if let Some(of_font) = of_font {
        return number(of_font).map(|_| Length::OfFont);
    }
    UNITS.iter().find_map(|&(unit, factor)| {
        let number = number(written.strip_suffix(unit)?)?;
        Some(Length::Pixels(number * factor))
    })
}

/// The last value of `name` in a `style` that can be read.
fn styled<'a>(style: &'a str, name: &str, readable: fn(&str) -> bool) -> Option<&'a str> {
    style.split(';').rev().find_map(|declaration| {
        let (found, value) = declaration.split_once(':')?;
        let fits = found.trim().eq_ignore_ascii_case(name) && readable(value);
        fits.then_some(value)
    })
}

/// The values of `overflow` that keep the picture within its box. A sheet is not asked,
/// as `Svg.Skia` does not ask it for the root (observed).
fn clips(root: Node<'_, '_>) -> bool {
    let style = root.attribute("style");
    let style = style.and_then(|style| styled(style, "overflow", |_| true));
    let written = style.or_else(|| root.attribute("overflow"));
    written.is_some_and(|written| {
        let written = written.trim();
        ["hidden", "scroll"]
            .iter()
            .any(|way| written.eq_ignore_ascii_case(way))
    })
}

/// One side in whole pixels, and whether it leaves the picture blank. A percentage is of
/// the far edge of the view box (origin plus side, not the side alone), and there is no
/// size without one.
fn side(root: Node<'_, '_>, name: &str, edge: Option<f32>) -> (Option<f32>, bool) {
    let readable = |value: &str| length(value).is_some();
    let style = root.attribute("style");
    let style = style.and_then(|style| styled(style, name, readable));
    let written = style.or_else(|| root.attribute(name));
    let said = written.and_then(length).unwrap_or(Length::Percent(100.0));
    let pixels = match said {
        Length::Pixels(pixels) => Some(pixels),
        Length::Percent(percent) => edge.map(|edge| edge * percent / 100.0),
        Length::OfFont => Some(0.0),
    };
    let whole = |pixels: f32| Some(pixels.round_ties_even()).filter(|p| *p >= 1.0);
    match pixels.map(whole) {
        None => (None, false),
        Some(Some(pixels)) => (Some(pixels), false),
        Some(None) => (edge.and_then(whole), edge.is_some()),
    }
}

/// What the root says of its size.
pub(crate) struct Root {
    /// Width and height, when the file gives them.
    pub(crate) sides: (Option<f32>, Option<f32>),
    /// Nothing of the picture is to be drawn.
    pub(crate) blank: bool,
    /// What leaves the box of the picture is not to be drawn.
    pub(crate) clipped: bool,
    /// Where each of `width` and `height` is written.
    places: [Option<Range<usize>>; 2],
    /// Where an attribute can be added: after the name of the root.
    after_name: usize,
}

impl Root {
    pub(crate) fn read(document: &Document<'_>) -> Self {
        let root = document.root_element();
        let view = root.attribute("viewBox").and_then(|view| {
            let numbers = view.split(|c: char| c == ',' || c.is_whitespace());
            let numbers = numbers.filter(|part| !part.is_empty());
            let numbers: Vec<f32> = numbers.map_while(|part| part.parse().ok()).collect();
            <[f32; 4]>::try_from(numbers).ok()
        });
        // A view box without a side counts as none (observed).
        let view = view.filter(|view| view[2] != 0.0 && view[3] != 0.0);
        let width = side(root, "width", view.map(|v| v[0] + v[2]));
        let height = side(root, "height", view.map(|v| v[1] + v[3]));
        let start = root.range().start + 1;
        let tag = &document.input_text()[start..];
        let name = tag.find(|c: char| c.is_whitespace() || c == '/' || c == '>');
        let place = |name| root.attribute_node(name).map(|found| found.range());
        Self {
            sides: (width.0, height.0),
            blank: width.1 || height.1,
            clipped: clips(root),
            places: [place("width"), place("height")],
            after_name: start + name.unwrap_or(0),
        }
    }

    /// The document with both sides written in pixels on its root. A side without a
    /// value is one pixel: what percentages inside are then taken of, as in `Svg.Skia`
    /// while it measures, and it clips nothing.
    pub(crate) fn rewrite(&self, text: &str, sides: (Option<f32>, Option<f32>)) -> String {
        let values = [sides.0, sides.1];
        let names = ["width", "height"];
        let changes = (0..names.len()).map(|i| {
            let place = self.places[i].clone();
            let place = place.unwrap_or(self.after_name..self.after_name);
            let value = values[i].unwrap_or(1.0);
            (place, format!(" {}=\"{value}\"", names[i]))
        });
        splice(text, changes.collect()).into_owned()
    }
}
