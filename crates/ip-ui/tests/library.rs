//! What the profiles page does to the list and to the files, without the interface.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;

use common::{TempDir, guid, item_names, names, saved_names, state};
use ip_editor::EditSession;
use ip_model::{Guid, Listed};
use ip_ui::{AppState, Change, UiError, Warning};

fn rename(state: &mut AppState, profile: Guid, name: &str) {
    for listed in &mut state.profiles.profiles {
        if let Listed::Known(found) = listed
            && found.guid == profile
        {
            found.name = name.to_owned();
        }
    }
}

#[test]
fn the_first_active_profile_is_selected_else_the_first() {
    let dir = TempDir::new();
    let state = state(&dir, &["One", "Two"]);
    assert_eq!(state.selected(), Some(guid(1)));
    let mut list = state.profiles.clone();
    let Listed::Known(first) = &mut list.profiles[0] else {
        panic!("a known profile");
    };
    first.active = false;
    let again = AppState::new(state.store.clone(), state.settings.clone(), list);
    assert_eq!(again.selected(), Some(guid(2)));
}

#[test]
fn a_new_profile_is_numbered_saved_and_selected() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let made = state.create_profile("Consolas").unwrap();
    assert_eq!(names(&state), ["One", "Profile 2"]);
    assert_eq!(saved_names(&state), ["One", "Profile 2"]);
    assert_eq!(state.selected(), Some(made));
    assert_eq!(state.profile(&made).unwrap().font, "Consolas");
    assert!(item_names(&state, &made).is_empty());
    assert_eq!(state.take_changes(), [Change::ProfileList]);
}

#[test]
fn a_duplicate_has_its_own_identifier_items_and_assets() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let assets = state.store.dir().assets(&guid(1));
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("logo.png"), b"png").unwrap();
    let copy = state.duplicate_profile(guid(1)).unwrap();
    assert_ne!(copy, guid(1));
    assert_eq!(saved_names(&state), ["One", "One Copy"]);
    assert_eq!(item_names(&state, &copy), ["One"]);
    let copied = state.store.dir().assets(&copy).join("logo.png");
    assert_eq!(fs::read(copied).unwrap(), b"png");
    assert_eq!(state.selected(), Some(copy));
}

#[test]
fn a_duplicate_takes_the_items_as_shown_and_a_name_that_fits() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["Abcdefghijklmnopqrstuvwxy"]);
    let profile = state.profile(&guid(1)).unwrap().clone();
    let session = EditSession::new(profile, common::one_text("Unsaved"));
    state.sessions.insert(guid(1), session);
    let copy = state.duplicate_profile(guid(1)).unwrap();
    assert_eq!(item_names(&state, &copy), ["Unsaved"]);
    assert_eq!(names(&state)[1], "Abcdefghijklmnopqrst Copy");
}

#[test]
fn a_profile_with_a_damaged_items_file_is_not_duplicated() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let items = state.store.dir().items(&guid(1));
    fs::write(&items, b"not xml").unwrap();
    drop(fs::remove_file(items.with_extension("xml.bak")));
    assert!(state.duplicate_profile(guid(1)).is_err());
    assert_eq!(names(&state), ["One"]);
}

#[test]
fn the_last_profile_cannot_be_deleted() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let refused = state.delete_profile(guid(1));
    assert!(matches!(refused, Err(UiError::LastProfile)));
    assert_eq!(saved_names(&state), ["One"]);
    assert!(state.take_changes().is_empty());
}

#[test]
fn deleting_selects_the_first_active_one_left_and_keeps_the_files() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One", "Two", "Three"]);
    state.select(guid(2));
    state.delete_profile(guid(2)).unwrap();
    assert_eq!(saved_names(&state), ["One", "Three"]);
    assert_eq!(state.selected(), Some(guid(1)));
    // The files go to the trash when the program closes, not here.
    assert!(state.store.dir().items(&guid(2)).exists());
}

#[test]
fn switching_a_profile_off_is_saved_at_once() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.set_profile_active(guid(1), false).unwrap();
    let saved = state.store.load_profiles().unwrap().value().unwrap();
    assert!(!saved.profiles[0].known().unwrap().active);
    assert_eq!(state.take_changes(), [Change::ProfileList]);
}

#[test]
fn saving_writes_the_list_and_the_items_of_the_session() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    rename(&mut state, guid(1), "Renamed");
    let profile = state.profile(&guid(1)).unwrap().clone();
    let session = EditSession::new(profile, common::one_text("Edited"));
    state.sessions.insert(guid(1), session);
    state.save_profile(guid(1)).unwrap();
    assert_eq!(saved_names(&state), ["Renamed"]);
    assert_eq!(item_names(&state, &guid(1)), ["Edited"]);
}

#[test]
fn reverting_takes_the_saved_properties_back() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    rename(&mut state, guid(1), "Renamed");
    assert!(state.revert_profile(guid(1)).unwrap());
    assert_eq!(names(&state), ["One"]);
}

#[test]
fn reverting_from_the_backup_says_so() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    rename(&mut state, guid(1), "Renamed");
    // The first save that changes the list leaves the backup.
    state.save_profile(guid(1)).unwrap();
    fs::write(state.store.dir().profile_list(), b"not xml").unwrap();
    assert!(state.revert_profile(guid(1)).unwrap());
    assert_eq!(names(&state), ["One"]);
    let warned = state.pending_warnings();
    assert!(matches!(warned, [Warning::Restored { .. }]), "{warned:?}");
}
