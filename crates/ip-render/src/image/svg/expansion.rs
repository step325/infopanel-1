//! What a document costs once its references are followed, weighed on the source before
//! `usvg` follows them: a small file may ask for more time than there is, or go round in
//! a circle until the stack ends.

use std::collections::HashMap;

use usvg::roxmltree::{Document, Node, NodeId};

use super::references::{Kind, Sheet};

/// Elements to be built; no picture comes close.
const MOST: u64 = 1_000_000;
/// Elements and references one inside the other: `usvg` itself stops there.
const DEEPEST: usize = 1024;
/// Drawn only where they are named, so not counted where they are written.
const DEFINITIONS: [&str; 13] = [
    "defs",
    "mask",
    "clipPath",
    "pattern",
    "marker",
    "filter",
    "symbol",
    "linearGradient",
    "radialGradient",
    "stop",
    "style",
    "title",
    "desc",
];
/// The elements that are painted.
const SHAPES: [&str; 11] = [
    "path", "rect", "circle", "ellipse", "line", "polyline", "polygon", "text", "tspan",
    "textPath", "image",
];

#[derive(Clone, Copy, Default)]
struct Weight {
    elements: u64,
    shapes: u64,
    /// Levels below.
    height: usize,
}

struct Walk<'a, 'input> {
    ids: HashMap<&'a str, Node<'a, 'input>>,
    sheet: Sheet<'a>,
    /// `None` while the element is being weighed.
    weighed: HashMap<NodeId, Option<Weight>>,
}

fn deep() -> String {
    "the SVG is nested too deeply".to_owned()
}

impl<'a, 'input> Walk<'a, 'input> {
    fn weigh(&mut self, node: Node<'a, 'input>, depth: usize) -> Result<Weight, String> {
        if depth > DEEPEST {
            return Err(deep());
        }
        match self.weighed.get(&node.id()) {
            Some(Some(weight)) if depth + weight.height <= DEEPEST => return Ok(*weight),
            Some(Some(_)) => return Err(deep()),
            Some(None) => return Err("the SVG refers to itself".to_owned()),
            None => {}
        }
        self.weighed.insert(node.id(), None);
        let weight = self.sum(node, depth)?;
        self.weighed.insert(node.id(), Some(weight));
        Ok(weight)
    }

    fn sum(&mut self, node: Node<'a, 'input>, depth: usize) -> Result<Weight, String> {
        let name = node.tag_name().name();
        let mut total = Weight {
            elements: 1,
            shapes: u64::from(SHAPES.contains(&name)),
            height: 0,
        };
        let drawn =
            |n: &Node<'_, '_>| n.is_element() && !DEFINITIONS.contains(&n.tag_name().name());
        for child in node.children().filter(drawn) {
            let weight = self.weigh(child, depth + 1)?;
            total.add(weight, 1);
            total.shapes = total.shapes.saturating_add(weight.shapes);
        }
        // What a `use` copies takes its paints too.
        let painted = SHAPES.contains(&name) || name == "use";
        for (kind, id) in self.sheet.of(node, painted) {
            let Some(&target) = self.ids.get(id.as_str()) else {
                continue;
            };
            let weight = self.weigh(target, depth + 1)?;
            let times = match kind {
                Kind::Link => {
                    total.shapes = total.shapes.saturating_add(weight.shapes);
                    1
                }
                Kind::Mask => 2,
                Kind::Other => 1,
                Kind::Paint => total.shapes.max(1),
            };
            total.add(weight, times);
        }
        if total.elements > MOST {
            return Err("the SVG draws too much".to_owned());
        }
        Ok(total)
    }
}

impl Weight {
    fn add(&mut self, other: Self, times: u64) {
        let elements = other.elements.saturating_mul(times);
        self.elements = self.elements.saturating_add(elements);
        self.height = self.height.max(other.height + 1);
    }
}

/// Refuses what would take too long, too much memory or too much stack to resolve.
pub(super) fn check(document: &Document<'_>) -> Result<(), String> {
    let ids = document.descendants();
    let mut walk = Walk {
        ids: ids.filter_map(|n| Some((n.attribute("id")?, n))).collect(),
        sheet: Sheet::read(document),
        weighed: HashMap::new(),
    };
    walk.weigh(document.root_element(), 0).map(|_| ())
}
