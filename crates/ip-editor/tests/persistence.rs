//! Opening, the explicit save and reload. The rules come from `ConfigModel.cs` and
//! `DisplayItems.xaml.cs`, not observed.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::saved::{list, one, opened, setup};
use common::{item, profile, tree};
use ip_editor::{EditSession, EditorError, Opened};
use ip_model::{Guid, Profile};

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
    editor.reload(&store).unwrap();
    assert_eq!(tree(&editor), "a b");
    assert!(!editor.is_dirty() && !editor.can_undo());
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
