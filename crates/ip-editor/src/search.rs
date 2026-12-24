//! The search box of the list (`DisplayItemsViewSource_Filter`).

use crate::item::kind;
use crate::node::{ItemId, Node};
use crate::session::EditSession;

fn contains_all(text: &str, words: &[String]) -> bool {
    let text = text.to_lowercase();
    !text.is_empty() && words.iter().all(|word| text.contains(word.as_str()))
}

fn name(node: &Node) -> &str {
    node.item.base().map_or("", |base| &base.name)
}

/// Every word in the name, or every word in the type.
fn matches(node: &Node, words: &[String]) -> bool {
    contains_all(name(node), words) || contains_all(kind(&node.item), words)
}

impl EditSession {
    /// The top level rows to show for what is typed: the words must all be in the name
    /// or all in the type. A group is shown for its own name or for one of its items,
    /// and is then opened; its items are not filtered.
    pub fn search(&mut self, query: &str) -> Vec<ItemId> {
        let lower = query.to_lowercase();
        let words: Vec<String> = lower
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        let blank = query.trim().is_empty();
        let shown = |node: &&Node| {
            if blank {
                return true;
            }
            if !node.is_group() {
                return matches(node, &words);
            }
            let inside = |child: &Node| matches(child, &words);
            contains_all(name(node), &words) || node.children.iter().any(inside)
        };
        let ids: Vec<ItemId> = self
            .tree
            .0
            .iter()
            .filter(shown)
            .map(|node| node.id)
            .collect();
        if !blank {
            ids.iter().for_each(|id| self.set_expanded(*id, true));
        }
        ids
    }
}
