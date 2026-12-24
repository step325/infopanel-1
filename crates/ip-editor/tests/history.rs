//! Undo and redo: fifty steps, edits closer than 400 ms in one step. The rules come
//! from `UndoManager.cs` and `SharedModel.cs`, with the defects of the original fixed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{dump, id, item, select, session, tree};
use ip_editor::{Arrow, DropAt, EditSession, MoveStep};
use ip_model::{DisplayItem, DisplayItems, GaugeItem, Profile};

fn after(start: Instant, milliseconds: u64) -> Instant {
    start + Duration::from_millis(milliseconds)
}

#[test]
fn edits_close_to_each_other_are_one_step() {
    let mut editor = session("a");
    editor.select(id(&editor, "a"));
    let start = Instant::now();
    for at in [0, 300, 600, 1000] {
        editor.nudge(Arrow::Right, MoveStep::default(), after(start, at));
    }
    editor.nudge(Arrow::Right, MoveStep::default(), after(start, 1401));
    assert_eq!(tree(&editor), "a@25,0");
    assert!(editor.undo());
    assert_eq!(tree(&editor), "a@20,0");
    assert!(editor.undo());
    assert_eq!(tree(&editor), "a");
    assert!(!editor.undo());
}

#[test]
fn a_structural_change_never_swallows_an_edit() {
    let mut editor = session("a");
    let now = Instant::now();
    editor.select(id(&editor, "a"));
    editor.nudge(Arrow::Down, MoveStep::default(), now);
    editor.add_item(item("b", false));
    editor.select(id(&editor, "a"));
    editor.nudge(Arrow::Down, MoveStep::default(), now);
    let states = ["a@0,5 b", "a@0,5", "a"];
    for expected in states {
        assert!(editor.undo());
        assert_eq!(tree(&editor), expected);
    }
}

#[test]
fn the_first_item_of_an_empty_profile_can_be_undone_and_redone() {
    let mut editor = session("");
    editor.add_item(item("a", false));
    assert!(editor.undo());
    assert_eq!(tree(&editor), "");
    assert!(editor.redo());
    assert_eq!(tree(&editor), "a");
}

#[test]
fn a_new_change_forgets_what_could_be_redone() {
    let mut editor = session("a");
    editor.add_item(item("b", false));
    assert!(editor.undo());
    assert!(editor.can_redo() && !editor.can_undo());
    editor.add_item(item("c", false));
    assert!(!editor.can_redo());
    assert!(!editor.redo());
}

#[test]
fn an_edit_that_changes_nothing_is_not_a_step() {
    let mut editor = session("a");
    let a = id(&editor, "a");
    editor.set_hidden(a, false, Instant::now());
    editor.select(a);
    editor.shift_selected(ip_editor::ListStep::Up);
    assert!(!editor.can_undo() && !editor.is_dirty());

    // A NaN read from a file is not equal to itself, yet nothing changed.
    let gauge = GaugeItem {
        min_value: f64::NAN,
        ..GaugeItem::default()
    };
    let list = DisplayItems {
        items: vec![DisplayItem::Gauge(gauge)],
        ..DisplayItems::default()
    };
    let mut editor = EditSession::new(Profile::default(), list);
    let only = editor.nodes()[0].id();
    assert!(!editor.update_item(only, Instant::now(), |_| {}));
    assert!(!editor.can_undo() && !editor.is_dirty());
}

#[test]
fn fifty_steps_are_kept() {
    let mut editor = session("");
    for number in 0..60 {
        editor.add_item(item(&format!("n{number}"), false));
    }
    let mut undone = 0;
    while editor.undo() {
        undone += 1;
    }
    assert_eq!(undone, 50);
    assert_eq!(editor.nodes().len(), 10);
}

#[test]
fn the_selection_follows_the_items_through_undo() {
    let mut editor = session("a b");
    let b = id(&editor, "b");
    editor.select(b);
    editor.shift_selected(ip_editor::ListStep::Up);
    assert!(editor.undo());
    assert_eq!(editor.selected_ids(), [b]);
    editor.add_item(item("c", false));
    assert!(editor.undo());
    assert_eq!(editor.selected_ids(), []);
}

/// The original keeps the row numbers; here what comes back is what gets selected, so
/// that Delete again removes the same item (`SharedModel.cs:306-340`).
#[test]
fn what_undo_or_redo_brings_back_is_selected() {
    let cases = [
        ("a b c", "b", "a b* c"),
        ("a b c", "a,c", "a* b c*"),
        ("a G[b] c", "b", "a G[b*] c"),
        ("a G[b c] d", "G", "a G*[b c] d"),
    ];
    for (list, deleted, expected) in cases {
        let mut editor = session(list);
        select(&mut editor, deleted);
        editor.delete_selected();
        assert!(editor.undo());
        assert_eq!(dump(&editor), expected, "{deleted} of {list}");
    }
    let mut editor = session("a");
    editor.add_item(item("b", false));
    assert!(editor.undo() && editor.redo());
    assert_eq!(dump(&editor), "a b*");
}

#[test]
fn opening_or_closing_a_group_is_not_a_change() {
    let mut editor = session("G[a]");
    let group = id(&editor, "G");
    editor.set_expanded(group, false);
    assert!(!editor.can_undo() && !editor.is_dirty());
    editor.add_item(item("b", false));
    editor.set_expanded(group, true);
    assert!(editor.undo());
    let open = matches!(&editor.items()[0], ip_model::DisplayItem::Group(g) if g.is_expanded);
    assert!(open, "undo keeps what is open now");
}

#[test]
fn the_copy_for_drawing_is_replaced_only_when_something_changed() {
    let mut editor = session("G[a] b");
    let group = id(&editor, "G");
    editor.search("a");
    let one = editor.items();
    editor.search("a");
    editor.set_expanded(group, true);
    assert!(Arc::ptr_eq(&one, &editor.items()));
    editor.set_expanded(group, false);
    assert!(!Arc::ptr_eq(&one, &editor.items()));
}

#[test]
fn a_change_that_only_opens_a_group_is_not_a_step() {
    let mut editor = session("G[a] b");
    let (group, a) = (id(&editor, "G"), id(&editor, "a"));
    editor.add_item(item("c", false));
    assert!(editor.undo());
    editor.set_expanded(group, false);
    let before = editor.items();
    let dirty = editor.is_dirty();
    assert!(editor.drop_items(&[a], DropAt::Group(group)));
    assert!(!editor.can_undo() && editor.is_dirty() == dirty);
    assert!(editor.can_redo(), "what could be redone stays");
    assert_ne!(editor.items(), before, "the group is shown open");
}
