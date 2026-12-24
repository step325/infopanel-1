//! The automatic copy of the elevated program when it is a link. The nearest tests are
//! those of `persistence.rs`, which has no room left and judges no link.

#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::item;
use common::saved::{idle, one, opened, rules, setup};
use ip_editor::EditorError;
use ip_store::{DataDir, Store, StoreError};

/// The elevated program: a copy that leads to a file of others is not taken for the list.
#[test]
fn a_copy_that_is_a_link_is_not_read_in_the_strict_mode() {
    let (folder, store) = setup();
    let mut editor = opened(&store);
    editor.add_item(item("b", false));
    assert!(idle(&mut editor, &store, rules(true)));
    let copy = store.dir().autosave_items(&one().guid);
    let outside = folder.path().join("outside.xml");
    std::fs::rename(&copy, &outside).unwrap();
    std::os::unix::fs::symlink(&outside, &copy).unwrap();
    let strict = Store::new(DataDir::strict(store.dir().root()));
    let mut again = opened(&strict);
    for refused in [
        again.offers_restore(&strict).map(drop),
        again.restore_autosave(&strict).map(drop),
    ] {
        match refused {
            Err(EditorError::Store(StoreError::LinkInTheWay(at))) => assert_eq!(at, copy),
            other => panic!("{other:?}"),
        }
    }
    assert!(!again.is_dirty());
}
