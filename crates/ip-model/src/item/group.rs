//! A group of items, which may hold other groups.

use ip_dotnet::xml;

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{DisplayItem, ItemBase, TAG};
use crate::xml::{XmlContent, XmlElement};

/// What the file said about `DisplayItemsCount`. The default is that of a new group.
///
/// The program keeps a number it reads, even a wrong one, until the items change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadCount {
    /// The number of the element.
    said: Option<i32>,
    /// Whether the element holds something that is not a number.
    unreadable: bool,
    /// How many items the file had.
    items: Option<usize>,
    /// Whether the program counts them again while reading.
    replaced: bool,
}

impl ReadCount {
    pub(crate) fn read(&mut self, text: Option<&str>) {
        self.said = text.and_then(|text| xml::parse_i32(text).ok());
        self.unreadable = self.said.is_none();
    }

    /// What to write for a group of this many items: the element as read, or its
    /// absence, while their number has not changed, otherwise the number.
    pub(crate) fn written(&self, items: usize) -> Option<i32> {
        match self.items {
            Some(read) if read == items => self.said,
            _ => Some(i32::try_from(items).unwrap_or(i32::MAX)),
        }
    }

    /// Forgets what the program does not keep.
    pub(super) fn normalize(&mut self) {
        if self.replaced {
            *self = Self::default();
        }
    }
}

/// Items that are listed, hidden and locked together (`GroupDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct GroupItem {
    /// Common properties.
    pub base: ItemBase,
    /// The items (`DisplayItems`), in drawing order. `DisplayItemsCount` is computed
    /// from them when written, once their number differs from that of the file.
    pub items: Vec<DisplayItem>,
    /// The `DisplayItemsCount` of the file.
    pub read_count: ReadCount,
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
            read_count: ReadCount::default(),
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
            "DisplayItemsCount" => {
                let items = count(&self.items);
                Slot::Count(&mut self.read_count, items)
            }
            "IsExpanded" => Slot::Bool(&mut self.is_expanded),
            _ => return self.base.slot(name),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }

    fn finish_read(&mut self) {
        let items = count(&self.items);
        // The setter counts again for every item read after the number.
        let followed = self.layout.precedes("DisplayItemsCount", "DisplayItems");
        let read = &mut self.read_count;
        read.items = (!read.unreadable).then_some(items);
        read.replaced = read.said.is_none() || (followed && items > 0);
    }
}
