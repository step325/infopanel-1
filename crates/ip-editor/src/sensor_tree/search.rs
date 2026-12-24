//! Searching a tree, which the original cannot.

use ip_dotnet::to_lower;

use super::TreeNode;

/// The node with what leads to a match, `None` if nothing under it does. A node whose
/// names, from the root, hold every word keeps all it has.
fn kept(node: &TreeNode, words: &[String], path: &str) -> Option<TreeNode> {
    let path = format!("{path} {}", to_lower(&node.name, ""));
    if words.iter().all(|word| path.contains(word.as_str())) {
        return Some(node.clone());
    }
    let inside = node.children.iter();
    let children: Vec<TreeNode> = inside
        .filter_map(|child| kept(child, words, &path))
        .collect();
    (!children.is_empty()).then(|| TreeNode {
        children,
        key: node.key.clone(),
        name: node.name.clone(),
        icon: node.icon.clone(),
        content: node.content.clone(),
    })
}

/// What to show for what is typed: every word must be in the names that lead to a node.
pub fn filter_tree(roots: &[TreeNode], query: &str) -> Vec<TreeNode> {
    let words: Vec<String> = to_lower(query, "")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let roots = roots.iter();
    roots.filter_map(|root| kept(root, &words, "")).collect()
}
