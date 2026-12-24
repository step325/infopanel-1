//! A group of items, which may hold other groups.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{DisplayItem, ItemBase, TAG};
use crate::xml::{XmlContent, XmlElement};

/// Items that are listed, hidden and locked together (`GroupDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct GroupItem {
    /// Common properties.
    pub base: ItemBase,
    /// The items (`DisplayItems`), in drawing order. `DisplayItemsCount` is computed
    /// from them when written.
    pub items: Vec<DisplayItem>,
    /// Open in the list of the editor.
    pub is_expanded: bool,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for GroupItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            items: Vec::new(),
            is_expanded: true,
            layout: Layout::default(),
        }
    }
}

/// The items held by the `DisplayItems` element.
pub(crate) fn read_items(element: &XmlElement) -> Vec<DisplayItem> {
    let children = element.children().iter();
    children.map(DisplayItem::from_element).collect()
}

/// The content of the `DisplayItems` element.
pub(crate) fn write_items(items: &[DisplayItem]) -> XmlContent {
    if items.is_empty() {
        return XmlContent::Empty;
    }
    XmlContent::Elements(items.iter().map(DisplayItem::to_element).collect())
}

/// How many the program counts: it ignores elements that are not items.
fn count(items: &[DisplayItem]) -> usize {
    let is_item = |item: &&DisplayItem| match item {
        DisplayItem::Opaque(opaque) => opaque.element().name() == TAG,
        _ => true,
    };
    items.iter().filter(is_item).count()
}

impl Properties for GroupItem {
    const NAMES: &'static [&'static [&'static str]] = &[
        ItemBase::NAMES,
        &["DisplayItems", "DisplayItemsCount", "IsExpanded"],
    ];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "DisplayItems" => Slot::Items(&mut self.items),
            "DisplayItemsCount" => Slot::Count(count(&self.items)),
            "IsExpanded" => Slot::Bool(&mut self.is_expanded),
            _ => return self.base.slot(name),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
