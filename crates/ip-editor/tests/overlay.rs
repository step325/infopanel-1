//! What the program needs of a session edited on the window of its profile, away from the
//! page: where a press can drag the selection from, the item behind a row, and the copy
//! left behind, which nobody has been asked about there.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::saved::{idle, opened, rules, setup};
use common::{dump, item, measure, named, select, session, turned};
use ip_editor::{Bounds, CopyOffered};

#[test]
fn a_drag_starts_on_the_selected_items_that_are_drawn() {
    let mut session = turned("a@0,0 b@20,0 c~@40,0", "a:30");
    assert!(session.selected_areas(&measure).is_empty());
    select(&mut session, "a,c");
    let a = Bounds::new(0.0, 0.0, 10.0, 10.0);
    assert_eq!(session.selected_areas(&measure), [(a, 30)]);
}

#[test]
fn a_press_outside_leaves_only_the_hidden_items_selected() {
    let mut session = session("a b~@20,0 G[c@40,0]");
    select(&mut session, "a,b,c");
    session.deselect_visible();
    assert_eq!(dump(&session), "a b~*@20,0 G[c@40,0]");
}

#[test]
fn a_row_is_found_at_any_depth() {
    let session = session("a G[b H[c]]");
    let inner = named(&session, "c").id();
    let found = session.node(inner).unwrap();
    assert_eq!(found.item().base().unwrap().name, "c");
}

#[test]
fn a_copy_left_behind_is_not_written_over_before_the_page_asks() {
    let (_folder, store) = setup();
    let mut before = opened(&store);
    before.add_item(item("b", false));
    assert!(idle(&mut before, &store, rules(true)));
    let copy = store.dir().autosave_items(&common::saved::one().guid);
    let left = std::fs::read(&copy).unwrap();

    let mut again = opened(&store);
    again.guard_copy(&store);
    again.add_item(item("c", false));
    assert!(!idle(&mut again, &store, rules(true)), "no copy over it");
    assert_eq!(std::fs::read(&copy).unwrap(), left);
    // The page still asks, also over the changes made meanwhile.
    let asked = again.offers_restore(&store).unwrap();
    assert_eq!(asked, Some(CopyOffered::Latest));
    again.discard_autosave(&store).unwrap();
    assert!(idle(&mut again, &store, rules(true)));
}

#[test]
fn a_session_with_no_copy_behind_it_is_copied_as_any_other() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    editor.guard_copy(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    assert_eq!(editor.offers_restore(&store).unwrap(), None);
}
