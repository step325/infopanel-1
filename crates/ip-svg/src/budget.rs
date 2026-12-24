//! What the resolved tree costs Skia, which parses and draws the document inside the
//! program, at every frame and on the drawing thread. Masks, clip paths, patterns and
//! filter pictures stay shared in it, and Skia follows each use: a few of them that use
//! one another make a small document that draws for ever or is as deep as a stack. A path
//! also costs what its length is, and a picture what its bytes are.

mod filter;

use std::collections::HashMap;

use usvg::{ClipPath, Group, Image, ImageKind, Mask, Node, Paint, Path, Pattern, Tree};

/// Elements to be drawn, references followed, long ones counted for more.
const MOST: u64 = 1_000_000;
/// Levels of groups and references one inside the other. Measured with the tests of
/// `ip-render`: a stack of 1 MiB, that of the main thread on Windows, ends past about
/// 1150 groups, 970 levels of masks, 890 of clip paths and 166 patterns.
const DEEPEST: usize = 256;
/// A pattern takes several times the stack of another level: it counts for more.
const PATTERN: usize = 4;
/// The segments of a path, and the bytes of an embedded picture, that count as one
/// element more.
const SEGMENTS: usize = 16;
const BYTES: usize = 4096;

#[derive(Clone, Copy)]
struct Weight {
    cost: u64,
    /// Levels below.
    height: usize,
}

impl Weight {
    const LEAF: Self = Self { cost: 1, height: 0 };

    /// Adds what is `levels` below. Adding stops at the largest number.
    fn hold(&mut self, inner: Self, levels: usize) {
        self.cost = self.cost.saturating_add(inner.cost);
        self.height = self.height.max(inner.height + levels);
    }
}

fn deep() -> String {
    "the SVG is nested too deeply".to_owned()
}

/// The weight of every shared element, found once: by where it is in the tree.
#[derive(Default)]
struct Budget {
    seen: HashMap<usize, Weight>,
}

impl Budget {
    /// Follows a reference, which counts for `levels`, from an element `depth` levels
    /// down.
    fn through<T>(
        &mut self,
        element: &T,
        depth: usize,
        levels: usize,
        weigh: impl FnOnce(&mut Self, &T, usize) -> Result<Weight, String>,
    ) -> Result<Weight, String> {
        let key = std::ptr::from_ref(element) as usize;
        if let Some(&found) = self.seen.get(&key) {
            let fits = depth + levels + found.height <= DEEPEST;
            return fits.then_some(found).ok_or_else(deep);
        }
        let found = weigh(self, element, depth + levels)?;
        self.seen.insert(key, found);
        Ok(found)
    }

    /// Stops as soon as it is too deep, so the walk itself needs little stack.
    fn group(&mut self, group: &Group, depth: usize) -> Result<Weight, String> {
        if depth > DEEPEST {
            return Err(deep());
        }
        let mut weight = Weight::LEAF;
        for node in group.children() {
            match node {
                Node::Group(inner) => weight.hold(self.group(inner, depth + 1)?, 1),
                Node::Text(text) => weight.hold(self.group(text.flattened(), depth + 1)?, 1),
                Node::Path(path) => self.paints(path, depth, &mut weight)?,
                Node::Image(image) => weight.hold(picture(image), 0),
            }
        }
        if let Some(clip) = group.clip_path() {
            weight.hold(self.through(clip, depth, 1, Self::clip)?, 1);
        }
        if let Some(mask) = group.mask() {
            weight.hold(self.through(mask, depth, 1, Self::mask)?, 1);
        }
        for filter in group.filters() {
            weight.hold(self.through(&**filter, depth, 1, Self::filter)?, 1);
        }
        Ok(weight)
    }

    fn paints(&mut self, path: &Path, depth: usize, weight: &mut Weight) -> Result<(), String> {
        // A stroke is worked out from the path, and drawn besides the fill.
        let times = if path.stroke().is_some() { 2 } else { 1 };
        let drawn = Weight {
            cost: ((1 + path.data().len() / SEGMENTS) * times) as u64,
            height: 0,
        };
        weight.hold(drawn, 0);
        let fill = path.fill().map(|fill| fill.paint());
        let stroke = path.stroke().map(|stroke| stroke.paint());
        for paint in [fill, stroke].into_iter().flatten() {
            if let Paint::Pattern(pattern) = paint {
                let inner = self.through(&**pattern, depth, PATTERN, Self::pattern)?;
                weight.hold(inner, PATTERN);
            }
        }
        Ok(())
    }

    fn clip(&mut self, clip: &ClipPath, depth: usize) -> Result<Weight, String> {
        let mut weight = self.group(clip.root(), depth)?;
        if let Some(outer) = clip.clip_path() {
            weight.hold(self.through(outer, depth, 1, Self::clip)?, 1);
        }
        Ok(weight)
    }

    fn mask(&mut self, mask: &Mask, depth: usize) -> Result<Weight, String> {
        let mut weight = self.group(mask.root(), depth)?;
        if let Some(outer) = mask.mask() {
            weight.hold(self.through(outer, depth, 1, Self::mask)?, 1);
        }
        Ok(weight)
    }

    fn pattern(&mut self, pattern: &Pattern, depth: usize) -> Result<Weight, String> {
        self.group(pattern.root(), depth)
    }
}

/// A raster picture: `normalize` lets no other kind in.
fn picture(image: &Image) -> Weight {
    let bytes = match image.kind() {
        ImageKind::JPEG(data)
        | ImageKind::PNG(data)
        | ImageKind::GIF(data)
        | ImageKind::WEBP(data) => data.len(),
        ImageKind::SVG(_) => 0,
    };
    Weight {
        cost: (1 + bytes / BYTES) as u64,
        height: 0,
    }
}

/// Refuses a tree that would hold the drawing thread or end its stack.
pub(crate) fn check(tree: &Tree) -> Result<(), String> {
    let weight = Budget::default().group(tree.root(), 0)?;
    // A chain of primitives is weighed without a walk down it: only its height tells.
    if weight.height > DEEPEST {
        return Err(deep());
    }
    if weight.cost > MOST {
        return Err("the SVG draws too much".to_owned());
    }
    Ok(())
}
