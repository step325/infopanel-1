//! The automatic copy written away from the thread that draws.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::item;
use common::saved::{one, opened, rules, setup};
use ip_editor::AutosaveState;

#[test]
fn a_due_copy_is_handed_out_written_elsewhere_and_noted() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    let copy = store.dir().autosave_items(&one().guid);
    editor.add_item(item("b", false));
    let start = Instant::now();
    assert!(editor.due_autosave(rules(true), start).is_none());
    let later = start + rules(true).idle;
    let job = editor.due_autosave(rules(true), later).unwrap();
    assert!(
        editor.due_autosave(rules(true), later).is_none(),
        "not handed out twice"
    );
    assert!(!copy.exists(), "nothing is written by the session");
    let target = store.clone();
    let writer = std::thread::spawn(move || job.write(&target).map(|()| job));
    let job = writer.join().unwrap().unwrap();
    assert!(copy.is_file());
    editor.autosaved(&job);
    assert_eq!(editor.autosave_state(), AutosaveState::Saved);
}

#[test]
fn a_change_made_while_writing_is_still_waiting() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    let start = Instant::now();
    assert!(editor.due_autosave(rules(true), start).is_none());
    let job = editor.due_autosave(rules(true), start + rules(true).idle);
    let job = job.unwrap();
    editor.add_item(item("c", false));
    let later = start + rules(true).idle;
    assert!(editor.due_autosave(rules(true), later).is_none());
    job.write(&store).unwrap();
    editor.autosaved(&job);
    assert_eq!(editor.autosave_state(), AutosaveState::Pending);
}
