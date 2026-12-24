//! What hiding the `display` of some elements would change for others, and the one
//! element `usvg` shows and the original does not (observed with `tools/oracle/svg-known`):
//!
//! - under an `svg` or an `a` that says `none`, a child that says `inherit` is not drawn:
//!   it is told `none`, since what it would inherit from is hidden from `usvg`;
//! - a `use` of a `symbol` that says `none` draws nothing: the symbol loses its `id`.
//!
//! What a sheet says is not looked at.

use std::ops::Range;

use resvg::usvg::roxmltree::Node;

use super::{DISPLAY, PREFIX, value};

/// Whether the original draws what is inside whatever the `display` of `node` says.
pub(super) fn unchecked(node: Node<'_, '_>) -> bool {
    matches!(node.tag_name().name(), "svg" | "a")
}

/// Where `node` says its display, and what: the `style`, or else the attribute.
fn said(node: Node<'_, '_>, text: &str) -> Option<(Range<usize>, String)> {
    let styled = node.attribute_node("style").and_then(|style| {
        let range = style.range_value();
        let (_, at, said) = value::written(&text[range.clone()], DISPLAY).last()?;
        let at = range.start + at;
        Some((at..at + said.len(), value::word(said)))
    });
    styled.or_else(|| {
        let written = node.attribute_node(DISPLAY)?;
        Some((written.range_value(), value::word(written.value())))
    })
}

fn says(node: Node<'_, '_>, text: &str, word: &str) -> bool {
    said(node, text).is_some_and(|(_, said)| said == word)
}

/// Tells `none` to all that inherit it from `hidden`, through one another.
fn inheriting(hidden: Node<'_, '_>, text: &str) -> Vec<(Range<usize>, String)> {
    let mut changes = Vec::new();
    let mut parents = vec![hidden];
    while let Some(parent) = parents.pop() {
        for child in parent.children().filter(Node::is_element) {
            let inherits = said(child, text).filter(|(_, said)| said == "inherit");
            if let Some((place, _)) = inherits {
                changes.push((place, "none".to_owned()));
                parents.push(child);
            }
        }
    }
    changes
}

/// The changes `display` needs besides hiding its name.
pub(super) fn changes(node: Node<'_, '_>, text: &str) -> Vec<(Range<usize>, String)> {
    if unchecked(node) && says(node, text, "none") {
        return inheriting(node, text);
    }
    let symbol = node.tag_name().name() == "symbol" && says(node, text, "none");
    let id = node.attribute_node("id").filter(|_| symbol);
    let at = id.map(|id| id.range_qname().start);
    at.map(|at| (at..at, PREFIX.to_owned()))
        .into_iter()
        .collect()
}
