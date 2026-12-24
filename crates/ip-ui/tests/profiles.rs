//! The list of profiles: cards, buttons and dialogs.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;

use common::{Fake, TempDir, Ui, click, click_last, guid, names, on_page, saved_names, says};
use common::{shows, state, told};
use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_ui::{Change, Page};

fn profiles_page(dir: &TempDir, list: &[&str], backend: Fake) -> Ui {
    on_page(state(dir, list), Page::Profiles, backend)
}

#[test]
fn the_cards_ask_for_their_previews_only_on_this_page() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One", "Two"], Fake::default());
    assert_eq!(ui.state().state().wanted_previews(), [guid(1), guid(2)]);
    common::menu(&mut ui, "Settings");
    assert!(ui.state().state().wanted_previews().is_empty());
}

#[test]
fn the_program_learns_of_the_previews_without_any_input() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One", "Two"], Fake::default());
    // The list is reordered from outside, without any input. The further round, in
    // which `poll` sees the new list, is one egui asks for by itself when widgets move.
    ui.state_mut().state_mut().profiles.profiles.swap(0, 1);
    ui.run();
    assert_eq!(ui.state().backend().wanted, [guid(2), guid(1)]);
}

#[test]
fn previews_of_every_format_are_shown() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One", "Two"]);
    let small = Frame::black(26, 15, PixelFormat::Rgb565Le).unwrap();
    let clear = Frame::new(
        1,
        1,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        vec![0; 4],
    );
    state.previews.insert(guid(1), small);
    state.previews.insert(guid(2), clear.unwrap());
    let mut ui = on_page(state, Page::Profiles, Fake::default());
    ui.run_steps(3);
    assert!(shows(&ui, "Preview of One"));
    assert!(shows(&ui, "Preview of Two"));
}

#[test]
fn a_new_profile_is_added_and_saved() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One"], Fake::default());
    click(&mut ui, "New Profile");
    assert_eq!(saved_names(ui.state().state()), ["One", "Profile 2"]);
    assert_eq!(told(&ui), [Change::ProfileList]);
    let made = ui.state().state().selected().unwrap();
    // The first font of the computer.
    assert_eq!(ui.state().state().profile(&made).unwrap().font, "Arial");
}

#[test]
fn deleting_asks_first() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One", "Two"], Fake::default());
    click(&mut ui, "Delete");
    assert!(says(&ui, "permanently delete the profile"));
    click(&mut ui, "Cancel");
    assert_eq!(names(ui.state().state()), ["One", "Two"]);
    click(&mut ui, "Delete");
    click_last(&mut ui, "Delete");
    assert_eq!(saved_names(ui.state().state()), ["Two"]);
}

#[test]
fn the_last_profile_is_kept_and_the_user_told() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One"], Fake::default());
    click(&mut ui, "Delete");
    assert!(shows(&ui, "Cannot Delete Profile"));
    assert!(!says(&ui, "permanently delete"));
    assert_eq!(saved_names(ui.state().state()), ["One"]);
}

#[test]
fn a_profile_is_switched_off_from_its_card() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One"], Fake::default());
    click(&mut ui, "Active");
    let state = ui.state().state();
    assert!(!state.profile(&guid(1)).unwrap().active);
    let saved = state.store.load_profiles().unwrap().value().unwrap();
    assert!(!saved.profiles[0].known().unwrap().active);
}

#[test]
fn duplicating_adds_a_copy() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One"], Fake::default());
    click(&mut ui, "Duplicate");
    assert_eq!(saved_names(ui.state().state()), ["One", "One Copy"]);
}

#[test]
fn an_export_goes_to_the_chosen_folder() {
    let dir = TempDir::new();
    let folder = dir.path().join("out");
    fs::create_dir_all(&folder).unwrap();
    let backend = Fake {
        folder: Some(folder.clone()),
        ..Fake::default()
    };
    let mut ui = profiles_page(&dir, &["One"], backend);
    click(&mut ui, "Export");
    assert!(shows(&ui, "Profile Exported"));
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
}

#[test]
fn a_failed_import_is_not_reported_as_done() {
    let dir = TempDir::new();
    let bad = dir.path().join("bad.infopanel");
    fs::write(&bad, b"not a zip").unwrap();
    let backend = Fake {
        file: Some(bad),
        ..Fake::default()
    };
    let mut ui = profiles_page(&dir, &["One"], backend);
    click(&mut ui, "Import Profile");
    assert!(shows(&ui, "Profile Not Imported"));
    assert!(!shows(&ui, "Profile Imported"));
    assert_eq!(ui.state().backend().asked_extensions, ["infopanel"]);
    assert_eq!(saved_names(ui.state().state()), ["One"]);
}

#[test]
fn an_import_given_up_says_nothing() {
    let dir = TempDir::new();
    let mut ui = profiles_page(&dir, &["One"], Fake::default());
    click(&mut ui, "Import Profile");
    assert!(!says(&ui, "Profile Not Imported"));
    assert!(told(&ui).is_empty());
}
