//! Bringing profiles in and out, and the damaged copy of the list.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;

use common::{TempDir, guid, item_names, names, saved_names, state};
use ip_ui::Change;

#[test]
fn an_export_is_imported_back_as_a_new_profile() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let folder = dir.path().join("out");
    fs::create_dir_all(&folder).unwrap();
    let archive = state.export_profile(guid(1), &folder).unwrap();
    assert!(archive.starts_with(&folder));
    let made = state.import_profile(&archive).unwrap();
    assert_eq!(names(&state).len(), 2);
    assert_eq!(saved_names(&state).len(), 2);
    assert_eq!(item_names(&state, &made), ["One"]);
    assert_eq!(state.selected(), Some(made));
    let changes = state.take_changes();
    assert_eq!(changes, [Change::ProfileList, Change::Imported(made)]);
}

#[test]
fn a_file_that_cannot_be_imported_changes_nothing() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let bad = dir.path().join("bad.infopanel");
    fs::write(&bad, b"not a zip").unwrap();
    assert!(state.import_profile(&bad).is_err());
    assert_eq!(saved_names(&state), ["One"]);
    assert!(state.take_changes().is_empty());
}

#[test]
fn dismissing_a_damaged_list_moves_it_to_the_trash() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let list = state.store.dir().profile_list();
    let copy = list.with_extension("xml.corrupt-1");
    fs::write(&copy, b"not xml").unwrap();
    state.dismiss_damaged_list().unwrap();
    assert!(!copy.exists());
}
