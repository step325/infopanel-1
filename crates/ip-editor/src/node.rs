//! The items as the editor holds them: each with an identity of its own, which the
//! model does not have, and the groups as branches.

use ip_model::DisplayItem;

/// Names an item of a session for as long as the session lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(u64);

/// Hands out identifiers, never the same one twice.
#[derive(Debug, Default)]
pub(crate) struct IdSource(u64);

impl IdSource {
    fn next(&mut self) -> ItemId {
        self.0 += 1;
        ItemId(self.0)
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub(crate) id: ItemId,
    /// The items of a group are in `children`, not here.
    pub(crate) item: DisplayItem,
    pub(crate) children: Vec<Node>,
}

impl Node {
    pub(crate) fn new(mut item: DisplayItem, ids: &mut IdSource) -> Self {
        let id = ids.next();
        let inside = match &mut item {
            DisplayItem::Group(group) => std::mem::take(&mut group.items),
            _ => Vec::new(),
        };
        let children = inside
            .into_iter()
            .map(|item| Self::new(item, ids))
            .collect();
        Self { id, item, children }
    }

    /// The identity of the item.
    pub fn id(&self) -> ItemId {
        self.id
    }

    /// The item; a group is given without its items, see [`Node::children`].
    pub fn item(&self) -> &DisplayItem {
        &self.item
    }

    /// The items of a group, the first drawn at the bottom.
    pub fn children(&self) -> &[Node] {
        &self.children
    }

    /// The item as the model holds it, with the items of a group back inside.
    pub(crate) fn to_item(&self) -> DisplayItem {
        let mut item = self.item.clone();
        if let DisplayItem::Group(group) = &mut item {
            group.items = self.children.iter().map(Self::to_item).collect();
        }
        item
    }

    /// Itself and everything inside it, top down.
    pub(crate) fn walk<'a>(&'a self, out: &mut Vec<&'a Node>) {
        out.push(self);
        self.children.iter().for_each(|child| child.walk(out));
    }

    /// A copy with identities of its own, those of the model included.
    pub(crate) fn copy(&self, ids: &mut IdSource) -> Self {
        Self::new(self.to_item().duplicate(), ids)
    }

    pub(crate) fn is_group(&self) -> bool {
        matches!(self.item, DisplayItem::Group(_))
    }

    pub(crate) fn is_locked(&self) -> bool {
        self.item.base().is_some_and(|base| base.is_locked)
    }

    pub(crate) fn is_hidden(&self) -> bool {
        self.item.base().is_some_and(|base| base.hidden)
    }
}
