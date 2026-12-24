//! Opening, the explicit save and reload. The rules come from `ConfigModel.cs` and
//! `DisplayItems.xaml.cs`, not observed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::saved::{idle, list, one, opened, rules, setup};
use common::{item, profile, tree};
use ip_editor::{AutosaveState, CopyOffered, EditSession, EditorError, Opened};
use ip_model::{Guid, Profile};

/// Lets the clock of the file system, which is coarse, tell the next write from the last.
fn next_tick() {
    std::thread::sleep(std::time::Duration::from_millis(100));
}

#[test]
fn a_session_opens_saves_and_reloads_the_file() {
    let (_folder, store) = setup();
    let (mut editor, how) = EditSession::open(&store, one()).unwrap();
    assert_eq!((how, tree(&editor).as_str()), (Opened::Read, "a"));
    editor.add_item(item("b", false));
    assert!(editor.is_dirty());
    editor.save(&store, &list()).unwrap();
    assert!(!editor.is_dirty() && editor.can_undo());
    assert_eq!(tree(&opened(&store)), "a b");
    editor.add_item(item("c", false));
    assert_eq!(editor.reload(&store).unwrap(), Opened::Read);
    assert_eq!(tree(&editor), "a b");
    assert!(!editor.is_dirty() && !editor.can_undo());
}

/// Binding imported sensors again writes the elements and leaves the list of profiles,
/// with what the user has not confirmed there, as it is.
#[test]
fn the_elements_alone_are_saved_without_the_list_of_profiles() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    let file = store.dir().profile_list();
    let before = std::fs::read(&file).ok();
    editor.add_item(item("b", false));
    editor.save_items(&store).unwrap();
    assert!(!editor.is_dirty());
    assert_eq!(tree(&opened(&store)), "a b");
    assert_eq!(std::fs::read(&file).ok(), before);
}

/// The file is one .NET wrote with an item of every class (`tools/oracle/editor`).
#[test]
fn a_list_goes_through_the_editor_untouched() {
    let (_folder, store) = setup();
    let written = include_bytes!("data/oracle/created.xml");
    let file = store.dir().items(&one().guid);
    std::fs::write(&file, written).unwrap();
    let mut editor = opened(&store);
    editor.save(&store, &list()).unwrap();
    assert!(std::fs::read(&file).unwrap() == written);
}

#[test]
fn a_profile_without_a_file_opens_empty_and_a_damaged_one_does_not_open() {
    let (_folder, store) = setup();
    let other = Profile {
        guid: Guid::from_bytes([8; 16]),
        ..profile()
    };
    let (editor, how) = EditSession::open(&store, other.clone()).unwrap();
    assert_eq!((how, editor.nodes().len()), (Opened::Empty, 0));
    std::fs::write(store.dir().items(&other.guid), "broken").unwrap();
    let damaged = EditSession::open(&store, other);
    assert!(matches!(damaged, Err(EditorError::Damaged(_))));
}

#[test]
fn reloading_over_a_damaged_file_says_so_and_keeps_the_copy() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    for name in ["b", "c"] {
        editor.add_item(item(name, false));
        editor.save(&store, &list()).unwrap();
    }
    editor.add_item(item("d", false));
    assert!(idle(&mut editor, &store, rules(true)));
    let offered = editor.offers_restore(&store).unwrap();
    assert_eq!(offered, None, "changes in memory");
    std::fs::write(store.dir().items(&one().guid), "broken").unwrap();
    let how = editor.reload(&store).unwrap();
    assert!(matches!(how, Opened::Restored { damaged: Some(_) }));
    assert_eq!(tree(&editor), "a b", "the backup is one save behind");
    assert!(!editor.is_dirty() && !editor.can_undo());
    let offered = editor.offers_restore(&store).unwrap();
    assert_eq!(offered, Some(CopyOffered::Latest), "asked again");
    // The question is still open: the file is now the backup, and reading it again
    // must not take the copy away.
    assert_eq!(editor.reload(&store).unwrap(), Opened::Read);
    assert!(editor.offers_restore(&store).unwrap().is_some());
    assert!(editor.restore_autosave(&store).unwrap());
    assert_eq!(tree(&editor), "a b c d");
    // Answered: from here reload drops the copy, as in the C# program.
    assert_eq!(editor.reload(&store).unwrap(), Opened::Read);
    assert_eq!(editor.offers_restore(&store).unwrap(), None);
    assert!(!store.dir().autosave_items(&one().guid).exists());
}

#[test]
fn a_copy_is_kept_when_the_backup_was_read_on_opening() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    let file = store.dir().items(&one().guid);
    std::fs::copy(&file, file.with_extension("xml.bak")).unwrap();
    std::fs::write(&file, "broken").unwrap();
    next_tick();
    let (mut again, how) = EditSession::open(&store, one()).unwrap();
    assert!(matches!(how, Opened::Restored { .. }));
    assert_eq!(again.reload(&store).unwrap(), Opened::Read);
    assert!(again.offers_restore(&store).unwrap().is_some());
    // The file has the date of the restore, not of a save: the copy is the newer work.
    assert!(!again.saved_after_copy(&store, CopyOffered::Latest));
    again.discard_autosave(&store).unwrap();
    assert_eq!(again.reload(&store).unwrap(), Opened::Read);
}

/// Nearest: `a_copy_is_kept_when_the_backup_was_read_on_opening`, where the copy is
/// still the one to protect when the file is reloaded; here it is written over first.
#[test]
fn a_copy_written_again_is_dropped_by_reload() {
    let (folder, store) = setup();
    let file = store.dir().items(&one().guid);
    std::fs::copy(&file, file.with_extension("xml.bak")).unwrap();
    std::fs::write(&file, "broken").unwrap();
    let copy = store.dir().autosave_items(&one().guid);
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::write(&copy, "broken").unwrap();
    let (mut editor, how) = EditSession::open(&store, one()).unwrap();
    assert!(matches!(how, Opened::Restored { .. }));
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    assert_eq!(editor.reload(&store).unwrap(), Opened::Read);
    assert!(!copy.exists(), "as in the C# program");
    assert_eq!(editor.offers_restore(&store).unwrap(), None);
    let left = std::fs::read_dir(folder.path().join("autosave/profiles")).unwrap();
    assert_eq!(left.count(), 0, "no damaged copy left behind");
}

/// Nearest: `a_copy_that_cannot_be_read_is_an_error_not_an_absence` (autosave.rs), which
/// stops at asking again; this one goes on with changes, save and reload.
#[test]
fn a_copy_never_read_is_not_written_over_or_dropped() {
    let (_folder, store) = setup();
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    let copy = store.dir().autosave_items(&one().guid);
    let kept = std::fs::read(&copy).unwrap();
    // A folder in its place: a failure of the disk.
    let aside = copy.with_extension("aside");
    std::fs::rename(&copy, &aside).unwrap();
    std::fs::create_dir(&copy).unwrap();
    let mut again = opened(&store);
    assert!(again.offers_restore(&store).is_err());
    again.add_item(item("c", false));
    std::fs::remove_dir(&copy).unwrap();
    std::fs::rename(&aside, &copy).unwrap();
    assert!(!again.saved_after_copy(&store, CopyOffered::Latest));
    next_tick();
    assert!(!idle(&mut again, &store, rules(true)), "not written over");
    assert_eq!(again.autosave_state(), AutosaveState::Idle);
    again.save(&store, &list()).unwrap();
    assert_eq!(std::fs::read(&copy).unwrap(), kept, "kept by save");
    assert!(again.saved_after_copy(&store, CopyOffered::Latest));
    again.reload(&store).unwrap();
    assert_eq!(std::fs::read(&copy).unwrap(), kept, "kept by reload");
    again.add_item(item("d", false));
    let offered = again.offers_restore(&store).unwrap();
    assert_eq!(
        offered,
        Some(CopyOffered::Latest),
        "asked also over changes"
    );
    assert!(!idle(&mut again, &store, rules(true)), "no answer yet");
    again.discard_autosave(&store).unwrap();
    assert!(idle(&mut again, &store, rules(true)), "answered");
}
