//! Finding and moving the items of the list.

use ip_model::DisplayItem;

use crate::item::same_value;
use crate::node::{ItemId, Node};

/// The whole list. A container is named by its group, `None` for the top level.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Tree(pub(crate) Vec<Node>);

fn find_in(nodes: &[Node], id: ItemId) -> Option<&Node> {
    nodes.iter().find_map(|node| {
        let here = (node.id == id).then_some(node);
        here.or_else(|| find_in(&node.children, id))
    })
}

fn find_in_mut(nodes: &mut [Node], id: ItemId) -> Option<&mut Node> {
    nodes.iter_mut().find_map(|node| {
        if node.id == id {
            Some(node)
        } else {
            find_in_mut(&mut node.children, id)
        }
    })
}

fn locate_in(
    nodes: &[Node],
    parent: Option<ItemId>,
    id: ItemId,
) -> Option<(Option<ItemId>, usize)> {
    if let Some(index) = nodes.iter().position(|node| node.id == id) {
        return Some((parent, index));
    }
    let deeper = |node: &Node| locate_in(&node.children, Some(node.id), id);
    nodes.iter().find_map(deeper)
}

/// The places to go down through to reach an item.
fn path_to(nodes: &[Node], id: ItemId) -> Option<Vec<usize>> {
    nodes.iter().enumerate().find_map(|(index, node)| {
        if node.id == id {
            return Some(vec![index]);
        }
        let mut path = path_to(&node.children, id)?;
        path.insert(0, index);
        Some(path)
    })
}

/// Whether two lists differ at most in which groups are open.
fn same(one: &[Node], other: &[Node]) -> bool {
    let row = |(one, other): (&Node, &Node)| {
        one.id == other.id
            && same_item(&one.item, &other.item)
            && same(&one.children, &other.children)
    };
    one.len() == other.len() && one.iter().zip(other).all(row)
}

fn same_item(one: &DisplayItem, other: &DisplayItem) -> bool {
    match (one, other) {
        (DisplayItem::Group(one), DisplayItem::Group(other)) => {
            let mut one = one.clone();
            one.is_expanded = other.is_expanded;
            same_value(&one, other)
        }
        _ => same_value(one, other),
    }
}

impl Tree {
    /// Opening or closing a group is neither a step of the history nor a change.
    pub(crate) fn same_but_open_groups(&self, other: &Self) -> bool {
        same(&self.0, &other.0)
    }

    pub(crate) fn find(&self, id: ItemId) -> Option<&Node> {
        find_in(&self.0, id)
    }

    pub(crate) fn find_mut(&mut self, id: ItemId) -> Option<&mut Node> {
        find_in_mut(&mut self.0, id)
    }

    /// The container of an item and its place there.
    pub(crate) fn locate(&self, id: ItemId) -> Option<(Option<ItemId>, usize)> {
        locate_in(&self.0, None, id)
    }

    /// The group an item is in.
    pub(crate) fn parent(&self, id: ItemId) -> Option<&Node> {
        let (parent, _) = self.locate(id)?;
        self.find(parent?)
    }

    pub(crate) fn container(&self, parent: Option<ItemId>) -> &[Node] {
        match parent {
            None => &self.0,
            Some(id) => self.find(id).map_or(&[], |node| &node.children),
        }
    }

    /// The list of a container; the top level if the group is gone.
    pub(crate) fn container_mut(&mut self, parent: Option<ItemId>) -> &mut Vec<Node> {
        let path = parent.and_then(|id| path_to(&self.0, id));
        let mut rows = &mut self.0;
        for index in path.unwrap_or_default() {
            rows = &mut rows[index].children;
        }
        rows
    }

    /// Every row, a group before its items.
    pub(crate) fn flat(&self) -> Vec<&Node> {
        let mut out = Vec::new();
        self.0.iter().for_each(|node| node.walk(&mut out));
        out
    }

    pub(crate) fn remove(&mut self, id: ItemId) -> Option<Node> {
        let (parent, index) = self.locate(id)?;
        Some(self.container_mut(parent).remove(index))
    }

    /// Opens a group in the list.
    pub(crate) fn expand(&mut self, id: ItemId) {
        let item = self.find_mut(id).map(|node| &mut node.item);
        if let Some(DisplayItem::Group(group)) = item {
            group.is_expanded = true;
        }
    }
}
