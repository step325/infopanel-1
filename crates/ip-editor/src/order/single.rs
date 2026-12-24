//! Moving one item, which may cross the border of a group.

use crate::node::ItemId;
use crate::tree::Tree;

use super::{ListEnd, ListStep};

/// Takes an item out of its group, before or after it.
fn leave(tree: &mut Tree, id: ItemId, group: ItemId, step: ListStep) {
    let Some(node) = tree.remove(id) else {
        return;
    };
    let Some((parent, index)) = tree.locate(group) else {
        return;
    };
    let index = match step {
        ListStep::Up => index,
        ListStep::Down => index + 1,
    };
    tree.container_mut(parent).insert(index, node);
}

/// Puts an item inside the group next to it, at the end it comes from.
fn enter(tree: &mut Tree, id: ItemId, group: ItemId, step: ListStep) {
    let Some(node) = tree.remove(id) else {
        return;
    };
    let rows = tree.container_mut(Some(group));
    let index = match step {
        ListStep::Up => rows.len(),
        ListStep::Down => 0,
    };
    rows.insert(index, node);
    tree.expand(group);
}

pub(super) fn shift(tree: &mut Tree, id: ItemId, step: ListStep) {
    let Some((parent, index)) = tree.locate(id) else {
        return;
    };
    let length = tree.container(parent).len();
    let target = match step {
        ListStep::Up => index.checked_sub(1),
        ListStep::Down => Some(index + 1),
    };
    let target = target.filter(|target| *target < length);
    let locked = |group| tree.find(group).is_some_and(crate::Node::is_locked);
    let Some(target) = target else {
        if let Some(group) = parent.filter(|group| !locked(*group)) {
            leave(tree, id, group, step);
        }
        return;
    };
    let next = &tree.container(parent)[target];
    let open_group = next.is_group() && !next.is_locked();
    let item_is_group = tree.find(id).is_some_and(crate::Node::is_group);
    if parent.is_none() && open_group && !item_is_group {
        let group = next.id;
        enter(tree, id, group, step);
        return;
    }
    tree.container_mut(parent).swap(index, target);
    parent.into_iter().for_each(|group| tree.expand(group));
}

pub(super) fn send(tree: &mut Tree, id: ItemId, end: ListEnd) {
    let Some((parent, _)) = tree.locate(id) else {
        return;
    };
    let locked = parent.is_some_and(|group| tree.find(group).is_some_and(crate::Node::is_locked));
    let destination = if locked { parent } else { None };
    let Some(node) = tree.remove(id) else {
        return;
    };
    let rows = tree.container_mut(destination);
    let index = match end {
        ListEnd::First => 0,
        ListEnd::Last => rows.len(),
    };
    rows.insert(index, node);
}
