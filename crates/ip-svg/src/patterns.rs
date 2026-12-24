//! The SVG module of Skia does not move what a pattern holds to its `x` and `y`, and
//! `usvg` writes them wherever the shape does not start at the corner: the origin goes
//! into the transform of the pattern, after what is there already.

use std::borrow::Cow;

use usvg::roxmltree::{Document, Node};

use super::splice;

/// The document with every pattern at the origin.
pub(crate) fn anchor(document: String) -> Result<String, String> {
    if !document.contains("<pattern") {
        return Ok(document);
    }
    let parsed = Document::parse(&document).map_err(|error| error.to_string())?;
    let patterns = parsed.descendants().filter(|n| n.has_tag_name("pattern"));
    let changes: Vec<_> = patterns.flat_map(moved).collect();
    Ok(match splice(&document, changes) {
        Cow::Borrowed(_) => document,
        Cow::Owned(changed) => changed,
    })
}

fn moved(pattern: Node<'_, '_>) -> Vec<(std::ops::Range<usize>, String)> {
    let side = |name| {
        let attribute = pattern.attribute_node(name)?;
        Some((attribute.range(), attribute.value().parse::<f32>().ok()?))
    };
    let (Some((x_place, x)), Some((y_place, y))) = (side("x"), side("y")) else {
        return Vec::new();
    };
    if x == 0.0 && y == 0.0 {
        return Vec::new();
    }
    let shift = format!("translate({x} {y})");
    let mut changes = vec![(y_place, "y=\"0\"".to_owned())];
    match pattern.attribute_node("patternTransform") {
        Some(turn) => {
            let both = format!("patternTransform=\"{} {shift}\"", turn.value());
            changes.push((turn.range(), both));
            changes.push((x_place, "x=\"0\"".to_owned()));
        }
        None => changes.push((x_place, format!("x=\"0\" patternTransform=\"{shift}\""))),
    }
    changes
}
