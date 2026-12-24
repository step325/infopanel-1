//! The weight of a filter. Its primitives make a graph: each takes the results of others,
//! and Skia goes through the inputs of the last one as often as they are named and one
//! call inside the other. A primitive that names no input takes the one before, which
//! `usvg` has written out by now.

use std::collections::HashMap;

use usvg::filter::{Filter, Input, Kind};

use super::{Budget, Weight};

/// A link of a chain of primitives takes more stack than another level: with one, the
/// longest chain accepted would end a stack of 1 MiB at only 1.3 times its length.
const LINK: usize = 2;

fn inputs(kind: &Kind) -> Vec<&Input> {
    match kind {
        Kind::Blend(fe) => vec![fe.input1(), fe.input2()],
        Kind::ColorMatrix(fe) => vec![fe.input()],
        Kind::ComponentTransfer(fe) => vec![fe.input()],
        Kind::Composite(fe) => vec![fe.input1(), fe.input2()],
        Kind::ConvolveMatrix(fe) => vec![fe.input()],
        Kind::DiffuseLighting(fe) => vec![fe.input()],
        Kind::DisplacementMap(fe) => vec![fe.input1(), fe.input2()],
        Kind::DropShadow(fe) => vec![fe.input()],
        Kind::GaussianBlur(fe) => vec![fe.input()],
        Kind::Merge(fe) => fe.inputs().iter().collect(),
        Kind::Morphology(fe) => vec![fe.input()],
        Kind::Offset(fe) => vec![fe.input()],
        Kind::SpecularLighting(fe) => vec![fe.input()],
        Kind::Tile(fe) => vec![fe.input()],
        Kind::Flood(_) | Kind::Image(_) | Kind::Turbulence(_) => Vec::new(),
    }
}

impl Budget {
    pub(super) fn filter(&mut self, filter: &Filter, depth: usize) -> Result<Weight, String> {
        // The latest primitive of each name, which is the one Skia takes.
        let mut results: HashMap<&str, Weight> = HashMap::new();
        // Of any primitive, not only of the last: Skia does not know them all, and the
        // picture is then that of an earlier one.
        let mut largest = Weight { cost: 0, height: 0 };
        for primitive in filter.primitives() {
            let mut own = Weight {
                cost: 1,
                height: LINK,
            };
            for input in inputs(primitive.kind()) {
                if let Input::Reference(name) = input
                    && let Some(&found) = results.get(name.as_str())
                {
                    own.hold(found, LINK);
                }
            }
            if let Kind::Image(image) = primitive.kind() {
                own.hold(self.group(image.root(), depth)?, LINK);
            }
            largest.cost = largest.cost.max(own.cost);
            largest.height = largest.height.max(own.height);
            results.insert(primitive.result(), own);
        }
        // Every primitive is built at every use, whether something takes it or not.
        let built = filter.primitives().len() as u64 + 1;
        largest.cost = largest.cost.saturating_add(built);
        Ok(largest)
    }
}
