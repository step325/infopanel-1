//! Saving, reloading, the automatic copy and the damaged files on the Design page.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::{Duration, Instant};

use common::*;
use eframe::egui::{Key, Modifiers};
use ip_editor::AutosaveState;
use ip_ui::Page;

fn saved(ui: &Ui) -> Vec<String> {
    item_names(ui.state().state(), &guid(1))
}

#[test]
fn save_writes_and_reload_goes_back() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click(&mut ui, "+ Shape");
    assert!(shows(&ui, "Save*"));
    assert_eq!(saved(&ui), ["a"]);
    click(&mut ui, "Save*");
    assert!(shows(&ui, "Save"));
    assert_eq!(saved(&ui), ["a", "Shape"]);
    click(&mut ui, "+ Shape");
    click(&mut ui, "Reload");
    assert_eq!(tree(&ui), "a Shape");
}

#[test]
fn a_copy_left_behind_is_offered_and_taken() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("a", 0, 0)]);
    leave_a_copy(&state, "kept");
    let mut ui = design_on(state);
    assert!(says(&ui, "copied automatically"));
    assert!(!says(&ui, "older list"), "the copy is the newer work");
    // Escape is not an answer: it would delete the copy.
    ui.key_press(Key::Escape);
    ui.run();
    assert!(says(&ui, "copied automatically"));
    click(&mut ui, "Restore");
    assert_eq!(tree(&ui), "kept");
    assert!(shows(&ui, "Save*"));
}

#[test]
fn a_copy_that_is_discarded_is_deleted() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("a", 0, 0)]);
    let copy = leave_a_copy(&state, "kept");
    let mut ui = design_on(state);
    click(&mut ui, "Discard");
    assert_eq!(tree(&ui), "a");
    assert!(!copy.exists());
}

#[test]
fn a_damaged_list_is_never_emptied_unasked() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("a", 0, 0)]);
    let file = state.store.dir().items(&guid(1));
    std::fs::write(&file, "broken").unwrap();
    drop(std::fs::remove_file(file.with_extension("xml.bak")));
    let mut ui = design_on(state);
    assert!(says(&ui, "no usable backup"));
    click(&mut ui, "Cancel");
    assert!(ui.state().state().sessions.is_empty());
    click(&mut ui, "Start Empty List");
    assert_eq!(tree(&ui), "");
}

#[test]
fn the_copy_is_written_away_from_the_interface() {
    let dir = TempDir::new();
    let mut state = design_state(&dir, vec![text_at("a", 0, 0)]);
    state.settings.editor.autosave_enabled = true;
    state.settings.editor.autosave_idle_seconds = 1;
    let copy = state.store.dir().autosave_items(&guid(1));
    let mut ui = design_on(state);
    click(&mut ui, "+ Shape");
    // Generous: the machine may be busy.
    let limit = Instant::now() + Duration::from_secs(60);
    while !copy.exists() || !shows(&ui, "Auto-saved") {
        assert!(Instant::now() < limit, "no automatic copy");
        std::thread::sleep(Duration::from_millis(100));
        ui.step();
    }
}

#[test]
fn another_profile_is_picked_from_the_list() {
    let dir = TempDir::new();
    let mut two = state(&dir, &["One", "Two"]);
    two.go_to(Page::Design);
    let mut ui = harness(two, Fake::default());
    click_row(&mut ui, "One", Modifiers::NONE);
    choose(&mut ui, "Profile", "Two");
    assert_eq!(ui.state().state().selected(), Some(guid(2)));
    assert!(shows(&ui, "Two"));
    click(&mut ui, "Active");
    assert!(!ui.state().state().profile(&guid(2)).unwrap().active);
}

/// Changes made on the new list would write over the copy: it is offered first.
#[test]
fn a_copy_is_offered_also_to_a_list_started_again() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("a", 0, 0)]);
    leave_a_copy(&state, "kept");
    let file = state.store.dir().items(&guid(1));
    std::fs::write(&file, "broken").unwrap();
    drop(std::fs::remove_file(file.with_extension("xml.bak")));
    let mut ui = design_on(state);
    click_last(&mut ui, "Start Empty List");
    assert!(says(&ui, "copied automatically"));
    click(&mut ui, "Restore");
    assert_eq!(tree(&ui), "kept");
}

/// Lets the idle time of the automatic copy pass and waits until nothing is left to
/// write.
fn copies_written(ui: &mut Ui) {
    let limit = Instant::now() + Duration::from_secs(60);
    loop {
        ui.step();
        std::thread::sleep(Duration::from_millis(1200));
        ui.step();
        let sessions = &ui.state().state().sessions;
        if sessions
            .values()
            .all(|it| it.autosave_state() != AutosaveState::Pending)
        {
            return;
        }
        assert!(Instant::now() < limit, "a copy never written");
    }
}

/// Nearest: `a_copy_left_behind_is_offered_and_taken`, which has one profile and a copy
/// that can be read.
#[test]
fn an_unread_copy_stays_while_other_profiles_are_opened() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One", "Two"]);
    state.settings.editor.autosave_enabled = true;
    state.settings.editor.autosave_idle_seconds = 1;
    let copy = leave_a_copy(&state, "precious");
    let kept = std::fs::read(&copy).unwrap();
    // A folder in its place: a failure of the disk.
    let aside = copy.with_extension("aside");
    std::fs::rename(&copy, &aside).unwrap();
    std::fs::create_dir(&copy).unwrap();
    let mut ui = design_on(state);
    assert!(says(&ui, "Automatic copy not restored"));
    std::fs::remove_dir(&copy).unwrap();
    std::fs::rename(&aside, &copy).unwrap();
    click(&mut ui, "+ Shape");
    copies_written(&mut ui);
    choose(&mut ui, "Profile", "Two");
    click(&mut ui, "+ Shape");
    copies_written(&mut ui);
    choose(&mut ui, "Profile", "One");
    assert!(std::fs::read(&copy).unwrap() == kept, "written over");
    assert!(says(&ui, "copied automatically"), "asked, over changes too");
    assert!(says(&ui, "replaces the changes made since"));
    click(&mut ui, "Restore");
    assert_eq!(tree(&ui), "precious");
}

/// `LastSaveText` (`ConfigModel.cs:83-133`): the time of the file as it is opened, then
/// that of the last save, of the user or automatic.
#[test]
fn the_time_of_the_last_save_is_shown_beside_the_buttons() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    assert!(shows(&ui, "Saved 25 Dec 3:45:30 PM"));
    let settings = &mut ui.state_mut().state_mut().settings.editor;
    (settings.autosave_enabled, settings.autosave_idle_seconds) = (true, 0);
    click(&mut ui, "+ Shape");
    let end = Instant::now() + Duration::from_secs(10);
    while !shows(&ui, "Auto-saved 25 Dec 3:45:30 PM") {
        assert!(Instant::now() < end, "no automatic copy");
        std::thread::sleep(Duration::from_millis(20));
        ui.step();
    }
    click(&mut ui, "Save*");
    assert!(shows(&ui, "Saved 25 Dec 3:45:30 PM"));
}
