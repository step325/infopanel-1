//! The properties `usvg` obeys and `Svg.Skia` does not (observed with
//! `tools/oracle/images`): they are renamed to names nobody knows, wherever they are
//! written, so that texts and shapes stay where the original puts them.

use std::ops::Range;

use usvg::roxmltree::{Document, Node};

const IGNORED: [&str; 3] = [
    "dominant-baseline",
    "alignment-baseline",
    "transform-origin",
];
/// Put before a name, it makes it unknown.
const PREFIX: &str = "x-";

/// Where to write the prefix in CSS declarations that start at `from` in the file.
fn declarations(css: &str, from: usize) -> impl Iterator<Item = usize> {
    IGNORED.iter().flat_map(move |name| {
        let declared = css.match_indices(name).filter(|(at, _)| {
            let after = css[at + name.len()..].trim_start();
            after.starts_with(':')
        });
        declared.map(move |(at, _)| from + at)
    })
}

fn places(node: Node<'_, '_>, text: &str) -> Vec<usize> {
    let mut places = Vec::new();
    for attribute in node.attributes() {
        if IGNORED.contains(&attribute.name()) {
            let name = attribute.range_qname();
            let local = text[name.clone()].find(attribute.name());
            places.extend(local.map(|at| name.start + at));
        } else if attribute.name() == "style" {
            let value = attribute.range_value();
            places.extend(declarations(&text[value.clone()], value.start));
        }
    }
    if node.has_tag_name("style") {
        for part in node.children().filter(Node::is_text) {
            let range = part.range();
            places.extend(declarations(&text[range.clone()], range.start));
        }
    }
    places
}

/// The changes that hide the ignored properties of a document.
pub(super) fn changes(document: &Document<'_>) -> Vec<(Range<usize>, String)> {
    let elements = document.descendants().filter(Node::is_element);
    let places = elements.flat_map(|node| places(node, document.input_text()));
    places.map(|at| (at..at, PREFIX.to_owned())).collect()
}
