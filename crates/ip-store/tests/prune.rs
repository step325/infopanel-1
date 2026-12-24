//! Files of profiles that are gone are moved away, and only when the list is sure.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{guid, names, profiles, put, read, starting, store};
use ip_model::{Profiles, read_profiles, write_profiles};
use ip_store::{Prune, PruneSkip, Store};

/// The files of profile 9, which no list holds.
fn leftovers(store: &Store) {
    put(store.dir().items(&guid(9)), "items of a deleted profile");
    put(store.dir().assets(&guid(9)).join("old.png"), "its image");
}

fn skipped(store: &Store) -> PruneSkip {
    let before = names(store.dir().root());
    let Prune::Skipped(why) = store.prune().unwrap() else {
        panic!("pruned");
    };
    assert_eq!(names(store.dir().root()), before);
    why
}

#[test]
fn files_of_unlisted_profiles_go_to_the_trash() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    leftovers(&store);
    let items = store.dir().items(&guid(1));
    let mine = [
        items.clone(),
        items.with_extension("xml.bak"),
        folder.join("profiles/notes.txt"),
        folder.join("assets/mine/keep.png"),
    ];
    for file in &mine {
        put(file, "<kept/>");
    }
    put(store.dir().items(&guid(9)).with_extension("xml.bak"), "old");

    let Prune::Done(report) = store.prune().unwrap() else {
        panic!("skipped");
    };

    assert_eq!(report.moved.len(), 3);
    assert!(report.failed.is_empty());
    assert!(mine.iter().all(|file| file.exists()));
    assert!(!store.dir().items(&guid(9)).exists());
    assert!(!store.dir().assets(&guid(9)).exists());
    // Nothing is deleted: the files can be taken back.
    let kept = report.moved.iter().filter(|path| path.is_file());
    assert_eq!(kept.count(), 2);
    let trash = starting(&folder.join("trash"), "");
    let image = format!("assets/{}/old.png", guid(9));
    assert_eq!(read(trash[0].join(image)), b"its image");
}

#[test]
fn nothing_is_moved_without_a_list() {
    let (_folder, store) = store();
    leftovers(&store);
    assert_eq!(skipped(&store), PruneSkip::NoProfileList);
}

#[test]
fn nothing_is_moved_after_a_list_that_cannot_be_read() {
    let (folder, store) = store();
    leftovers(&store);
    put(folder.join("profiles.xml"), "<ArrayOfProfile><Prof");
    assert_eq!(skipped(&store), PruneSkip::UnreadableList);
}

#[test]
fn nothing_is_moved_with_an_empty_list() {
    let (folder, store) = store();
    leftovers(&store);
    put(
        folder.join("profiles.xml"),
        write_profiles(&Profiles::default()),
    );
    assert_eq!(skipped(&store), PruneSkip::NoProfiles);
}

/// Its identifier cannot be known, so neither can its files.
#[test]
fn nothing_is_moved_while_a_profile_cannot_be_read() {
    let (folder, store) = store();
    leftovers(&store);
    let text = String::from_utf8(write_profiles(&profiles(&[1]))).unwrap();
    let broken = text.replace("<Width>600</Width>", "<Width>wide</Width>");
    assert!(
        read_profiles(broken.as_bytes()).unwrap().profiles[0]
            .known()
            .is_none()
    );
    put(folder.join("profiles.xml"), broken);
    assert_eq!(skipped(&store), PruneSkip::UnknownProfile);
}

/// The damaged list may name profiles that the list in use does not.
#[test]
fn nothing_is_moved_while_a_damaged_list_is_kept() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    store.save_profiles(&profiles(&[1, 9])).unwrap();
    leftovers(&store);
    put(folder.join("profiles.xml"), "broken");
    // The backup, which lacks profile 9, is restored.
    let list = store.load_profiles().unwrap().value().unwrap();
    let restored: Vec<_> = list.profiles.iter().filter_map(|p| p.known()).collect();
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].guid, guid(1));
    assert_eq!(skipped(&store), PruneSkip::DamagedListKept);
}

/// `profiles.xml` gone while the profiles are not: the C# program then deletes them all
/// as soon as it saves a new list.
#[test]
fn profiles_whose_list_is_lost_are_not_swept() {
    let (folder, store) = store();
    leftovers(&store);
    store.save_profiles(&profiles(&[1])).unwrap();
    assert_eq!(skipped(&store), PruneSkip::DamagedListKept);
    assert!(store.dir().items(&guid(9)).exists());
    assert_eq!(starting(folder.path(), "profiles.xml.corrupt-").len(), 1);
}
