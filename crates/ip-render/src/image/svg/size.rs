//! The size `Svg.Skia` gives a document (the `CullRect` of its picture), as observed
//! with `tools/oracle/images`: a side of the root that says one, or has a view box to
//! say it, is rounded to pixels; the other is that of what is drawn, together with the
//! first pixel of the document.

use std::ops::Range;

use usvg::roxmltree::Document;
use usvg::tiny_skia_path::Rect;
use usvg::{Group, Node, Tree};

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

/// `width` or `height` of the root, in pixels; a missing one is `100%`. A percentage is
/// of the far edge of the view box (origin plus side, not the side alone), and there is
/// no size without one.
fn side(written: Option<&str>, edge: Option<f32>) -> Option<f32> {
    let written = written.map_or("100%", str::trim);
    let pixels = match written.strip_suffix('%') {
        Some(percent) => edge? * percent.trim().parse::<f32>().ok()? / 100.0,
        None => UNITS.iter().find_map(|&(unit, factor)| {
            let number = written.strip_suffix(unit)?.trim();
            Some(number.parse::<f32>().ok()? * factor)
        })?,
    };
    Some(pixels.round()).filter(|pixels| *pixels >= 1.0 && pixels.is_finite())
}

/// What the root says of its size.
pub(super) struct Root {
    /// Width and height, when the file gives them.
    pub(super) sides: (Option<f32>, Option<f32>),
    /// Where each of `width` and `height` is written.
    places: [Option<Range<usize>>; 2],
    /// Where an attribute can be added: after the name of the root.
    after_name: usize,
}

impl Root {
    pub(super) fn read(document: &Document<'_>) -> Self {
        let root = document.root_element();
        let view = root.attribute("viewBox").and_then(|view| {
            let numbers = view.split(|c: char| c == ',' || c.is_whitespace());
            let numbers = numbers.filter(|part| !part.is_empty());
            let numbers: Vec<f32> = numbers.map_while(|part| part.parse().ok()).collect();
            <[f32; 4]>::try_from(numbers).ok()
        });
        let edges = (view.map(|v| v[0] + v[2]), view.map(|v| v[1] + v[3]));
        let start = root.range().start + 1;
        let tag = &document.input_text()[start..];
        let name = tag.find(|c: char| c.is_whitespace() || c == '/' || c == '>');
        let place = |name| root.attribute_node(name).map(|found| found.range());
        Self {
            sides: (
                side(root.attribute("width"), edges.0),
                side(root.attribute("height"), edges.1),
            ),
            places: [place("width"), place("height")],
            after_name: start + name.unwrap_or(0),
        }
    }

    /// The document with both sides written in pixels on its root. A side without a
    /// value is one pixel: what percentages inside are then taken of, as in `Svg.Skia`
    /// while it measures, and it clips nothing.
    pub(super) fn rewrite(&self, text: &str, sides: (Option<f32>, Option<f32>)) -> String {
        let values = [sides.0, sides.1];
        let names = ["width", "height"];
        let mut changes: Vec<_> = (0..names.len())
            .map(|i| {
                let place = self.places[i].clone();
                let place = place.unwrap_or(self.after_name..self.after_name);
                let value = values[i].unwrap_or(1.0);
                (place, format!(" {}=\"{value}\"", names[i]))
            })
            .collect();
        // From the end, so that the earlier places stay where they are.
        changes.sort_by_key(|(place, _)| std::cmp::Reverse(place.start));
        let mut text = text.to_owned();
        for (place, attribute) in changes {
            text.replace_range(place, &attribute);
        }
        text
    }
}

fn union(all: Option<Rect>, one: Rect) -> Option<Rect> {
    let Some(all) = all else {
        return Some(one);
    };
    let (left, top) = (all.left().min(one.left()), all.top().min(one.top()));
    let right = all.right().max(one.right());
    Rect::from_ltrb(left, top, right, all.bottom().max(one.bottom()))
}

/// The bounds of what a group holds. A stroke adds half its width on every side of the
/// outline, whatever its caps and joins; clips, masks and filters are not looked at.
fn content(group: &Group, found: Option<Rect>) -> Option<Rect> {
    group.children().iter().fold(found, |found, node| {
        let bounds = match node {
            Node::Group(group) => return content(group, found),
            Node::Path(path) => {
                let half = path.stroke().map_or(0.0, |s| s.width().get() / 2.0);
                let own = path.data().bounds();
                let (left, top) = (own.left() - half, own.top() - half);
                let outline = Rect::from_ltrb(left, top, own.right() + half, own.bottom() + half);
                outline.and_then(|rect| rect.transform(path.abs_transform()))
            }
            Node::Image(image) => Some(image.abs_bounding_box()),
            Node::Text(text) => Some(text.abs_bounding_box()),
        };
        bounds.map_or(found, |bounds| union(found, bounds))
    })
}

/// Both sides of the picture; nothing drawn leaves it without any.
pub(super) fn natural(tree: &Tree, sides: (Option<f32>, Option<f32>)) -> (i32, i32) {
    let Some(drawn) = content(tree.root(), None) else {
        return (0, 0);
    };
    let all = union(Rect::from_xywh(0.0, 0.0, 1.0, 1.0), drawn).unwrap_or(drawn);
    let whole = |side: Option<f32>, from: f32, to: f32| {
        side.unwrap_or_else(|| to.ceil() - from.floor()) as i32
    };
    (
        whole(sides.0, all.left(), all.right()),
        whole(sides.1, all.top(), all.bottom()),
    )
}
