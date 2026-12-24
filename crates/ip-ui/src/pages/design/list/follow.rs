//! The list follows the first selected item, as the original does when one is chosen on
//! the canvas, added or moved (`DisplayItems.xaml.cs`).

use ip_editor::{EditSession, ItemId, Node};
use ip_model::Guid;

/// The item last followed and where it was.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Followed {
    profile: Guid,
    item: ItemId,
    /// Its place in each list, from the top one down.
    place: Vec<usize>,
}

/// The groups that hold an item, from the outer one, and its place in each list.
fn path(rows: &[Node], id: ItemId) -> Option<(Vec<ItemId>, Vec<usize>)> {
    rows.iter().enumerate().find_map(|(index, node)| {
        if node.id() == id {
            return Some((Vec::new(), vec![index]));
        }
        let (mut groups, mut place) = path(node.children(), id)?;
        groups.insert(0, node.id());
        place.insert(0, index);
        Some((groups, place))
    })
}

/// When the first selected item is another or has moved, opens the groups over it and
/// gives it, to be scrolled to.
pub(super) fn follow(
    session: &mut EditSession,
    profile: Guid,
    last: &mut Option<Followed>,
) -> Option<ItemId> {
    let found = session.first_selected().and_then(|item| {
        let (groups, place) = path(session.nodes(), item)?;
        let now = Followed {
            profile,
            item,
            place,
        };
        Some((now, groups))
    });
    let Some((now, groups)) = found else {
        *last = None;
        return None;
    };
    if last.as_ref() == Some(&now) {
        return None;
    }
    for group in groups {
        session.set_expanded(group, true);
    }
    let item = now.item;
    *last = Some(now);
    Some(item)
}
