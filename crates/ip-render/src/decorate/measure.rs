//! The measure of the elements for who draws none of them: the hit test of the editor and
//! its handles.

use std::collections::HashMap;

use ip_model::{DisplayItem, ItemId, Profile};

use super::Decorations;
use crate::surface::Surface;
use crate::{FrameContext, RenderError, Renderer};

/// The rectangle of one element as the drawing marks it (`EvaluateBounds`), in pixels of
/// the profile whatever the scale of the frame. It is not always what is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemBounds {
    /// Left side, before the rotation.
    pub left: f32,
    /// Top side.
    pub top: f32,
    /// Right side.
    pub right: f32,
    /// Bottom side.
    pub bottom: f32,
    /// Degrees it is turned by, clockwise, around the centre of the rectangle.
    pub rotation: i32,
}

impl Renderer {
    /// The rectangle of every element of the list at the instant of `context`, hidden
    /// ones and those in groups included. A group itself is the empty rectangle at the
    /// corner, which the original counts in the union of the group around it.
    ///
    /// Nothing is drawn or loaded: a picture or a video without a size of its own is as
    /// large as what this renderer has loaded of it, a point until then, and a gauge is
    /// as large as the image it showed last. An element that cannot be measured, an
    /// unknown one or a text with no font at all, is left out.
    pub fn measure(
        &mut self,
        profile: &Profile,
        items: &[DisplayItem],
        context: &FrameContext<'_>,
    ) -> Result<HashMap<ItemId, ItemBounds>, RenderError> {
        // The painter measures with what it would draw on: nothing is drawn on this.
        let mut unused = Surface::new(1, 1)?;
        self.images.receive(context.charts.now);
        let decorations = Decorations::default();
        let mut painter = self.painter(unused.canvas(), profile, context, &decorations);
        let mut found = HashMap::new();
        let mut left: Vec<&DisplayItem> = items.iter().collect();
        while let Some(item) = left.pop() {
            if let DisplayItem::Group(group) = item {
                left.extend(&group.items);
            }
            let (Some(base), Ok(Some(rect))) = (item.base(), painter.bounds(item)) else {
                continue;
            };
            let bounds = ItemBounds {
                left: rect.left,
                top: rect.top,
                right: rect.right,
                bottom: rect.bottom,
                rotation: base.rotation,
            };
            found.insert(base.id, bounds);
        }
        Ok(found)
    }
}
