//! The shared folder under `ProgramData` is trusted only if this program made it, as a
//! mark that only administrators write tells. Another program without rights can leave
//! there a folder that looks as good: it is set aside. The nearest tests are those of
//! `protection_ensure.rs`, which judge what a folder is granted and not who made it.

#![allow(clippy::unwrap_used, clippy::panic)]

mod fake_shared;

use std::path::{Path, PathBuf};

use fake_shared::{Fake, SHARED};
use ip_platform::{PlatformError, check_ours, settle_shared};

fn settle(fake: &Fake) -> Result<Option<PathBuf>, PlatformError> {
    settle_shared(Path::new(SHARED), fake)
}

#[test]
fn the_folder_we_made_stays_and_a_missing_one_is_made_and_marked() {
    let ours = Fake::with(&[(SHARED, "a")], Some("a"));
    assert_eq!(settle(&ours).unwrap(), None);
    assert_eq!(
        (ours.at(SHARED).unwrap().as_str(), ours.made.get()),
        ("a", 0)
    );
    // With no mark yet, or with that of a folder since deleted.
    for mark in [None, Some("deleted")] {
        let fake = Fake::with(&[], mark);
        assert_eq!(settle(&fake).unwrap(), None, "{mark:?}");
        assert_eq!(fake.mark.borrow().as_deref(), Some("new-1"));
        check_ours(Path::new(SHARED), &fake).unwrap();
    }
}

#[test]
fn a_folder_we_did_not_make_is_set_aside_and_made_again() {
    for mark in [None, Some("another")] {
        let first = format!("{SHARED}.set-aside-1");
        let fake = Fake::with(&[(SHARED, "planted"), (&first, "old")], mark);
        assert!(check_ours(Path::new(SHARED), &fake).is_err(), "{mark:?}");
        let aside = PathBuf::from(format!("{SHARED}.set-aside-2"));
        assert_eq!(settle(&fake).unwrap(), Some(aside.clone()), "{mark:?}");
        assert_eq!(fake.at(aside.to_str().unwrap()).unwrap(), "planted");
        assert_eq!(fake.at(&first).unwrap(), "old");
        assert_eq!(fake.at(SHARED).unwrap(), "new-1");
        assert_eq!(fake.mark.borrow().as_deref(), Some("new-1"));
    }
}

#[test]
fn what_cannot_be_set_aside_or_is_made_by_another_is_refused_and_never_marked() {
    let mut stuck = Fake::with(&[(SHARED, "planted")], None);
    stuck.stuck = true;
    let mut raced = Fake::with(&[], None);
    raced.raced = true;
    for fake in [stuck, raced] {
        let refused = settle(&fake);
        let said = refused.unwrap_err().to_string();
        assert!(
            said.contains(SHARED) && said.contains("as an administrator"),
            "{said}"
        );
        assert_eq!(fake.mark.borrow().as_deref(), None);
        assert_eq!(fake.made.get(), 0);
    }
}

/// Two elevated programs at their first start would otherwise set aside the folder each
/// other had just made and not yet marked.
#[test]
fn the_folder_is_made_or_set_aside_under_one_lock_and_not_at_all_without_it() {
    for fake in [
        Fake::with(&[], None),
        Fake::with(&[(SHARED, "planted")], None),
    ] {
        settle(&fake).unwrap();
        assert_eq!(fake.unlocked.get(), 0);
        assert!(!fake.held.get(), "given back");
    }
    let mut fake = Fake::with(&[(SHARED, "planted")], None);
    fake.locked_out = true;
    let said = settle(&fake).unwrap_err().to_string();
    assert!(said.contains(SHARED), "{said}");
    assert_eq!(fake.at(SHARED).unwrap(), "planted");
    assert_eq!(fake.made.get(), 0);
}

/// Decision 15: the name of the lock can be taken first by a program without rights,
/// which then stops no host once the folder is ours.
#[test]
fn the_folder_marked_as_ours_is_known_without_the_lock() {
    let mut fake = Fake::with(&[(SHARED, "a")], Some("a"));
    fake.locked_out = true;
    assert_eq!(settle(&fake).unwrap(), None);
    assert_eq!(
        (fake.at(SHARED).unwrap().as_str(), fake.made.get()),
        ("a", 0)
    );
}

/// What was seen before the lock is not acted on: another copy of the program may have
/// made the folder while this one waited.
#[test]
fn the_folder_is_looked_at_again_once_the_lock_is_had() {
    for folders in [&[][..], &[(SHARED, "planted")][..]] {
        let mut fake = Fake::with(folders, None);
        fake.settled_meanwhile = true;
        assert_eq!(settle(&fake).unwrap(), None);
        assert_eq!(fake.at(SHARED).unwrap(), "other");
        assert_eq!(fake.made.get(), 0);
    }
}
