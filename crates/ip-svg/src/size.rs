//! The size `Svg.Skia` gives a document (the `CullRect` of its picture), as observed
//! with `tools/oracle/images`: a side of the root that says one, or has a view box to
//! say it, is rounded to pixels; the other is that of what is drawn, together with the
//! first pixel of the document.

use resvg::usvg::tiny_skia_path::Rect;
use resvg::usvg::{Group, Node, Tree};

fn union(all: Option<Rect>, one: Rect) -> Option<Rect> {
    let Some(all) = all else {
        return Some(one);
    };
    let (left, top) = (all.left().min(one.left()), all.top().min(one.top()));
    let right = all.right().max(one.right());
    Rect::from_ltrb(left, top, right, all.bottom().max(one.bottom()))
}

/// The bounds of what a group holds: those of the curves, not of their control points.
/// A stroke adds half its width on every side of the outline, whatever its caps and
/// joins; clips, masks and filters are not looked at.
fn content(group: &Group, found: Option<Rect>) -> Option<Rect> {
    group.children().iter().fold(found, |found, node| {
        let bounds = match node {
            Node::Group(group) => return content(group, found),
            Node::Path(path) => {
                let half = path.stroke().map_or(0.0, |s| s.width().get() / 2.0);
                let tight = path.data().compute_tight_bounds();
                let own = tight.unwrap_or_else(|| path.data().bounds());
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
pub(crate) fn natural(tree: &Tree, sides: (Option<f32>, Option<f32>)) -> (i32, i32) {
    let Some(drawn) = content(tree.root(), None) else {
        return (0, 0);
    };
    let all = union(Rect::from_xywh(0.0, 0.0, 1.0, 1.0), drawn).unwrap_or(drawn);
    let whole = |side: Option<f32>, from: f32, to: f32| {
        let side = side.unwrap_or_else(|| to.ceil() - from.floor());
        // A side that is no number of pixels leaves the picture empty.
        if side.is_finite() { side as i32 } else { 0 }
    };
    (
        whole(sides.0, all.left(), all.right()),
        whole(sides.1, all.top(), all.bottom()),
    )
}
