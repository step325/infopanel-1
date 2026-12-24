//! The automatic copy of unsaved changes and its restore. The rules come from
//! `ConfigModel.cs` and `DisplayItems.xaml.cs`, not observed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::{Duration, Instant};

use common::saved::{idle, list, one, opened, rules, setup};
use common::{item, tree};
use ip_editor::{AutosaveRules, AutosaveState, EditorError};

#[test]
fn the_copy_is_written_after_the_idle_time_when_enabled() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    let copy = store.dir().autosave_items(&one().guid);
    assert!(!idle(&mut editor, &store, rules(true)), "nothing changed");
    editor.add_item(item("b", false));
    assert!(!idle(&mut editor, &store, rules(false)));
    assert_eq!(editor.autosave_state(), AutosaveState::Idle);
    assert!(
        idle(&mut editor, &store, rules(true)),
        "enabled after the change"
    );
    editor.add_item(item("c", false));
    let start = Instant::now();
    assert!(!editor.tick(&store, rules(true), start).unwrap());
    assert_eq!(editor.autosave_state(), AutosaveState::Pending);
    let early = start + Duration::from_millis(2999);
    assert!(!editor.tick(&store, rules(true), early).unwrap());
    assert!(
        editor
            .tick(&store, rules(true), start + rules(true).idle)
            .unwrap()
    );
    assert_eq!(editor.autosave_state(), AutosaveState::Saved);
    assert!(copy.is_file() && editor.is_dirty());
    assert_eq!(
        tree(&opened(&store)),
        "a",
        "the profile itself is untouched"
    );
}

#[test]
fn saving_removes_the_copy() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    for name in ["b", "c"] {
        editor.add_item(item(name, false));
        assert!(idle(&mut editor, &store, rules(true)));
    }
    editor.save(&store, &list()).unwrap();
    assert_eq!(editor.autosave_state(), AutosaveState::Idle);
    assert!(!store.dir().autosave_items(&one().guid).exists());
    assert!(!opened(&store).offers_restore(&store).unwrap());
}

#[test]
fn a_copy_left_behind_is_offered_once_and_restored() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    let mut again = opened(&store);
    assert!(again.offers_restore(&store).unwrap());
    assert!(!again.offers_restore(&store).unwrap(), "asked once");
    assert!(again.restore_autosave(&store).unwrap());
    assert_eq!(tree(&again), "a b");
    assert!(again.is_dirty() && !again.can_undo());
    assert_eq!(again.autosave_state(), AutosaveState::Saved);
    assert!(!idle(&mut again, &store, rules(true)), "already copied");
}

#[test]
fn a_copy_can_be_discarded_and_an_empty_one_is_not_offered() {
    let (_folder, store) = setup();
    let copy = store.dir().autosave_items(&one().guid);
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    editor.discard_autosave(&store).unwrap();
    assert!(!copy.exists() && !opened(&store).offers_restore(&store).unwrap());
    editor.delete_item(editor.nodes()[0].id());
    editor.delete_item(editor.nodes()[0].id());
    assert!(idle(&mut editor, &store, rules(true)));
    let mut again = opened(&store);
    assert!(!again.offers_restore(&store).unwrap());
    assert!(!again.restore_autosave(&store).unwrap());
    assert_eq!(tree(&again), "a");
}

#[test]
fn a_copy_that_cannot_be_read_is_an_error_not_an_absence() {
    let (_folder, store) = setup();
    let copy = store.dir().autosave_items(&one().guid);
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::write(&copy, "broken").unwrap();
    let mut editor = opened(&store);
    let offered = editor.offers_restore(&store);
    assert!(matches!(offered, Err(EditorError::DamagedCopy { .. })));
    assert!(!editor.offers_restore(&store).unwrap(), "told once");
    let restored = editor.restore_autosave(&store);
    assert!(matches!(restored, Err(EditorError::DamagedCopy { .. })));
    assert_eq!(tree(&editor), "a");
    assert!(copy.is_file(), "left for the user");
    // A folder in its place: the disk answers, but not with the file.
    std::fs::remove_file(&copy).unwrap();
    std::fs::create_dir(&copy).unwrap();
    let mut other = opened(&store);
    for _ in 0..2 {
        let offered = other.offers_restore(&store);
        assert!(matches!(offered, Err(EditorError::Store(_))), "asked again");
    }
}

#[test]
fn a_copy_that_cannot_be_written_is_reported_and_tried_again() {
    let (folder, store) = setup();
    let mut editor = opened(&store);
    let blocked = folder.path().join("autosave");
    std::fs::write(&blocked, "a file where the folder should be").unwrap();
    editor.add_item(item("b", false));
    let start = Instant::now();
    assert!(!editor.tick(&store, rules(true), start).unwrap());
    assert!(
        editor
            .tick(&store, rules(true), start + rules(true).idle)
            .is_err()
    );
    assert_eq!(editor.autosave_state(), AutosaveState::Pending);
    std::fs::remove_file(&blocked).unwrap();
    assert!(
        editor
            .tick(&store, rules(true), start + rules(true).idle * 2)
            .unwrap()
    );
}

#[test]
fn the_rules_come_from_the_settings_within_their_limits() {
    let mut settings = ip_model::Settings::default().editor;
    (settings.autosave_enabled, settings.autosave_idle_seconds) = (true, 500);
    assert_eq!(AutosaveRules::from(&settings).idle, Duration::from_secs(60));
    settings.autosave_idle_seconds = 0;
    assert_eq!(AutosaveRules::from(&settings).idle, Duration::from_secs(1));
    assert!(AutosaveRules::from(&settings).enabled);
}
