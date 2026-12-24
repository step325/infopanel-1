//! The properties `usvg` obeys and `Svg.Skia` does not (observed with
//! `tools/oracle/images` and `tools/oracle/svg-known`): they are renamed to names nobody
//! knows, wherever they are written, so that texts and shapes stay where and as the
//! original draws them. Some are hidden only for the values the original does not read.

use std::collections::HashSet;
use std::ops::Range;

use resvg::usvg::roxmltree::{Document, Node};

mod value;

/// Never read.
const IGNORED: [&str; 6] = [
    "dominant-baseline",
    "alignment-baseline",
    "transform-origin",
    "background-color",
    "mix-blend-mode",
    "paint-order",
];
/// Read, but not when written in percent: the element is then opaque.
const OPACITIES: [&str; 3] = ["opacity", "fill-opacity", "stroke-opacity"];
/// Read only when it names filters of the document: otherwise the element has none.
const FILTER: &str = "filter";
/// Not read on an `svg` element, the root or an inner one: what is inside is drawn even
/// with `none` there.
const DISPLAY: &str = "display";
/// Put before a name, it makes it unknown.
const PREFIX: &str = "x-";

/// What the value of a property is read against.
#[derive(Clone, Copy)]
struct Scope<'a> {
    filters: &'a HashSet<&'a str>,
    /// Those of an `svg` element itself.
    svg: bool,
}

/// Whether the original does not read this property with this value.
fn unread(name: &str, value: &str, scope: Scope<'_>) -> bool {
    IGNORED.contains(&name)
        || OPACITIES.contains(&name) && value::is_percent(value)
        || name == FILTER && !value::names_only(value, scope.filters)
        || name == DISPLAY && scope.svg
}

/// Where to write the prefix in CSS declarations that start at `from` in the file.
fn declarations(css: &str, from: usize, scope: Scope<'_>) -> Vec<usize> {
    let names = IGNORED.iter().chain(&OPACITIES).chain([&FILTER, &DISPLAY]);
    let mut places = Vec::new();
    for name in names {
        for (at, _) in css.match_indices(name) {
            // The whole name: not the end of a longer one, nor a part of a selector.
            let before = css[..at].chars().next_back();
            let whole = before.is_none_or(|c| c.is_whitespace() || ";{".contains(c));
            let after = css[at + name.len()..].trim_start().strip_prefix(':');
            let declared = after.filter(|_| whole).map(value::declared);
            if declared.is_some_and(|value| unread(name, value, scope)) {
                places.push(from + at);
            }
        }
    }
    places
}

fn places(node: Node<'_, '_>, text: &str, scope: Scope<'_>) -> Vec<usize> {
    let mut places = Vec::new();
    for attribute in node.attributes() {
        if unread(attribute.name(), attribute.value(), scope) {
            let name = attribute.range_qname();
            let local = text[name.clone()].find(attribute.name());
            places.extend(local.map(|at| name.start + at));
        } else if attribute.name() == "style" {
            let value = attribute.range_value();
            places.extend(declarations(&text[value.clone()], value.start, scope));
        }
    }
    if node.has_tag_name("style") {
        for part in node.children().filter(Node::is_text) {
            let range = part.range();
            // A rule of a sheet is for whatever it selects, not for an `svg` alone.
            let sheet = Scope {
                svg: false,
                ..scope
            };
            places.extend(declarations(&text[range.clone()], range.start, sheet));
        }
    }
    places
}

/// The changes that hide what is not read of a document.
pub(crate) fn changes(document: &Document<'_>) -> Vec<(Range<usize>, String)> {
    let elements = || document.descendants().filter(Node::is_element);
    let filters = elements().filter(|node| node.tag_name().name() == FILTER);
    let filters: HashSet<&str> = filters.filter_map(|node| node.attribute("id")).collect();
    let places = elements().flat_map(|node| {
        let scope = Scope {
            filters: &filters,
            svg: node.tag_name().name() == "svg",
        };
        places(node, document.input_text(), scope)
    });
    places.map(|at| (at..at, PREFIX.to_owned())).collect()
}
