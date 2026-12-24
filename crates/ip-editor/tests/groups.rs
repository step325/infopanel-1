//! Groups: dissolving, the drops of the list and the cases where the drag on the canvas
//! differs from the original. Deduced from the C#, not observed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, id, named, select, session, tree};
use ip_editor::{Bounds, DropAt, EditSession};
use ip_model::DisplayItem;

#[test]
fn dissolving_a_group_leaves_its_items_where_they_are() {
    let mut editor = session("a G[b@3,4 c] d");
    let group = id(&editor, "G");
    assert!(editor.dissolve(group));
    assert_eq!(dump(&editor), "a b*@3,4 c* d");
    assert!(editor.undo());
    assert_eq!(tree(&editor), "a G[b@3,4 c] d");
}

#[test]
fn the_items_of_a_hidden_group_stay_hidden() {
    let mut editor = session("G~[b c~]");
    assert!(editor.dissolve(id(&editor, "G")));
    assert_eq!(tree(&editor), "b~ c~");
}

#[test]
fn a_locked_group_or_an_item_cannot_be_dissolved() {
    let mut editor = session("a G![b]");
    assert!(!editor.dissolve(id(&editor, "G")));
    assert!(!editor.dissolve(id(&editor, "a")));
    assert!(!editor.can_undo());
}

/// Where a row is dropped: on the group row of a name, or at a place of a list.
fn at(editor: &EditSession, group: Option<&str>, index: Option<usize>) -> DropAt {
    let group = group.map(|name| id(editor, name));
    match index {
        Some(index) => DropAt::Position {
            parent: group,
            index,
        },
        None => DropAt::Group(group.unwrap()),
    }
}

/// Dragged rows, target group, place (none: on the group row), result (none: refused).
type Drop = (
    &'static str,
    Option<&'static str>,
    Option<usize>,
    Option<&'static str>,
);

#[test]
fn rows_dragged_in_the_list_follow_the_rules_of_the_original() {
    const LIST: &str = "a G[b c] L![d e] H[] f";
    let cases: [Drop; 14] = [
        ("a", Some("G"), None, Some("G[b c a*] L![d e] H[] f")),
        ("a,f", Some("H"), None, Some("G[b c] L![d e] H[a* f*]")),
        ("f", None, Some(0), Some("f* a G[b c] L![d e] H[]")),
        ("a", None, Some(5), Some("G[b c] L![d e] H[] f a*")),
        ("b", Some("G"), Some(2), Some("a G[c b*] L![d e] H[] f")),
        ("b", None, Some(0), Some("b* a G[c] L![d e] H[] f")),
        ("e", Some("L"), Some(0), Some("a G[b c] L![e* d] H[] f")),
        ("d", None, Some(0), None),
        ("d", Some("L"), None, None),
        ("a", Some("L"), None, None),
        ("a", Some("L"), Some(1), None),
        ("G", Some("H"), None, None),
        ("G", Some("H"), Some(0), None),
        ("G,a", None, Some(5), None),
    ];
    for (rows, group, index, expected) in cases {
        let mut editor = session(LIST);
        select(&mut editor, rows);
        let dragged = editor.selected_roots();
        let target = at(&editor, group, index);
        let what = format!("{rows} on {group:?} at {index:?}");
        assert_eq!(
            editor.can_drop(&dragged, target),
            expected.is_some(),
            "{what}"
        );
        assert_eq!(
            editor.drop_items(&dragged, target),
            expected.is_some(),
            "{what}"
        );
        assert_eq!(
            dump(&editor),
            expected.map_or_else(|| dump_of(LIST, rows), str::to_owned),
            "{what}"
        );
    }
}

fn dump_of(list: &str, rows: &str) -> String {
    let mut editor = session(list);
    select(&mut editor, rows);
    dump(&editor)
}

#[test]
fn a_row_cannot_be_dropped_on_itself_or_on_a_plain_item() {
    let mut editor = session("a G[b]");
    let (a, group) = (id(&editor, "a"), id(&editor, "G"));
    assert!(!editor.drop_items(&[group], DropAt::Group(group)));
    assert!(!editor.drop_items(&[group], at(&editor, Some("G"), Some(0))));
    assert!(!editor.drop_items(&[a], DropAt::Group(a)));
    assert!(!editor.drop_items(&[], DropAt::Group(group)));
}

fn ten(item: &DisplayItem) -> Option<Bounds> {
    let base = item.base()?;
    let (x, y) = (base.x as f32, base.y as f32);
    Some(Bounds::new(x, y, x + 10.0, y + 10.0))
}

fn drag(editor: &mut EditSession, rows: &str, dx: i32, dy: i32) {
    select(editor, rows);
    editor.begin_drag();
    editor.move_selected(dx, dy, Instant::now());
    editor.hover(&ten);
    editor.end_drag(&ten);
}

#[test]
fn dragging_all_a_group_shows_keeps_it_together_while_near() {
    // The original empties the group for any movement: the items left have no bounds.
    let mut editor = session("G[b@100,0 c@105,0 hidden~@900,0]");
    drag(&mut editor, "b,c", 2, 0);
    assert_eq!(tree(&editor), "G[b@102,0 c@107,0 hidden~@900,0]");
    drag(&mut editor, "b,c", 200, 0);
    assert_eq!(tree(&editor), "G[hidden~@900,0] b@302,0 c@307,0");
}

#[test]
fn a_click_without_movement_changes_no_group() {
    let mut editor = session("G[b@100,0 c@200,0]");
    drag(&mut editor, "b", 0, 0);
    assert_eq!(tree(&editor), "G[b@100,0 c@200,0]");
    assert!(!editor.can_undo() && !editor.is_dirty());
}

#[test]
fn a_drag_is_one_step_however_long_it_lasts() {
    let mut editor = session("a G[b@100,0]");
    select(&mut editor, "a");
    let mut now = Instant::now();
    editor.begin_drag();
    for _ in 0..3 {
        now += std::time::Duration::from_secs(2);
        editor.move_selected(33, 0, now);
    }
    editor.hover(&ten);
    assert_eq!(editor.drop_target(), Some(id(&editor, "G")));
    editor.end_drag(&ten);
    assert_eq!(tree(&editor), "G[b@100,0 a@99,0]");
    assert!(editor.undo());
    assert_eq!(tree(&editor), "a G[b@100,0]");
    assert!(!editor.can_undo());
}

#[test]
fn undoing_in_the_middle_of_a_drag_ends_it() {
    let mut editor = session("G[b@100,0 a@500,0]");
    select(&mut editor, "a");
    editor.move_selected(5, 0, Instant::now());
    editor.begin_drag();
    editor.move_selected(9, 0, Instant::now());
    assert!(editor.undo() && editor.undo());
    editor.end_drag(&ten);
    assert_eq!(tree(&editor), "G[b@100,0 a@500,0]");
    assert!(editor.can_redo(), "letting go afterwards changes nothing");
}

#[test]
fn a_group_dragged_as_a_whole_moves_its_items_and_stays_a_group() {
    let mut editor = session("G[b@100,0] H[c@300,0]");
    drag(&mut editor, "G", 200, 0);
    assert_eq!(tree(&editor), "G@200,0[b@300,0] H[c@300,0]");
    assert_eq!(named(&editor, "G").children().len(), 1);
}
