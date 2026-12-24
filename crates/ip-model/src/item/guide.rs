//! A horizontal or vertical line the editor snaps to.

use super::ItemBase;
use super::properties::{Layout, Properties};
use super::slot::Slot;

/// A guide line (`GuideDisplayItem`); its rotation gives its direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideItem {
    /// Common properties.
    pub base: ItemBase,
    /// Length, centered on the position.
    pub length: i32,
    /// Color.
    pub color: String,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for GuideItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            length: 200,
            color: "#FF00FFFF".to_owned(),
            layout: Layout::default(),
        }
    }
}

impl Properties for GuideItem {
    const NAMES: &'static [&'static [&'static str]] = &[ItemBase::NAMES, &["Length", "Color"]];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Length" => Slot::Int(&mut self.length),
            "Color" => Slot::Text(&mut self.color),
            _ => return self.base.slot(name),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
