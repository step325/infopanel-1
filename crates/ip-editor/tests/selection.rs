//! Selection in the list: one, several, a range, groups. Deduced from
//! `DisplayItems.xaml.cs` and `SharedModel.cs`, not observed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{dump, id, session};

const LIST: &str = "a G[b c] d";

#[test]
fn a_plain_click_leaves_one_item_selected() {
    let mut editor = session(LIST);
    editor.select(id(&editor, "a"));
    editor.select(id(&editor, "d"));
    assert_eq!(dump(&editor), "a G[b c] d*");
    assert_eq!(editor.first_selected(), Some(id(&editor, "d")));
}

#[test]
fn selecting_a_group_selects_its_children() {
    let mut editor = session(LIST);
    editor.select(id(&editor, "G"));
    let all = [id(&editor, "G"), id(&editor, "b"), id(&editor, "c")];
    assert_eq!(editor.selected_ids(), all);
    assert_eq!(editor.selected_roots(), [all[0]]);
}

#[test]
fn a_click_with_control_adds_or_takes_away() {
    let mut editor = session(LIST);
    editor.toggle(id(&editor, "d"));
    editor.toggle(id(&editor, "b"));
    assert_eq!(dump(&editor), "a G[b* c] d*");
    assert_eq!(editor.selected_ids(), [id(&editor, "b"), id(&editor, "d")]);
    editor.toggle(id(&editor, "d"));
    assert_eq!(dump(&editor), "a G[b* c] d");
    editor.toggle(id(&editor, "G"));
    editor.toggle(id(&editor, "G"));
    assert_eq!(editor.selected_ids(), []);
}

#[test]
fn a_click_with_shift_takes_the_rows_in_between() {
    let mut editor = session("a b G[c d e] f");
    editor.select(id(&editor, "f"));
    editor.select_range(id(&editor, "b"));
    assert_eq!(dump(&editor), "a b* G*[c d e] f*");
    editor.select(id(&editor, "c"));
    editor.select_range(id(&editor, "e"));
    assert_eq!(dump(&editor), "a b G[c* d* e*] f");
    // The anchor is in another list: only the clicked row.
    editor.select_range(id(&editor, "a"));
    assert_eq!(dump(&editor), "a* b G[c d e] f");
}

#[test]
fn a_canvas_click_with_control_only_adds() {
    let mut editor = session(LIST);
    editor.add_to_selection(id(&editor, "a"));
    editor.add_to_selection(id(&editor, "a"));
    editor.add_to_selection(id(&editor, "c"));
    assert_eq!(dump(&editor), "a* G[b c*] d");
    editor.clear_selection();
    assert_eq!(editor.selected_ids(), []);
}

#[test]
fn identifiers_that_are_gone_select_nothing() {
    let mut editor = session("a b");
    let gone = id(&editor, "a");
    editor.delete_item(gone);
    editor.select(gone);
    editor.toggle(gone);
    editor.select_range(gone);
    assert_eq!(editor.selected_ids(), []);
}
