//! The folder where the plugin hosts of one user write: only administrators and the
//! system read or change it. The nearest tests are those of `protection_ensure.rs`,
//! about the folder of the plugins, which the users read.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;
mod private;

use std::path::{Path, PathBuf};

use acl::*;
use disk::{DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::judge_tree;
use private::*;

#[test]
fn what_only_administrators_and_the_system_are_granted_passes() {
    judged(&made()).unwrap();
}

#[test]
fn any_grant_to_others_is_refused_even_to_read() {
    for (at, attributes) in [(HOSTS, DIRECTORY), (MINE, DIRECTORY), (LOG, 0x20)] {
        for (sid, inherit_only) in [(USERS, false), (EVERYONE, true), (AUTHENTICATED, false)] {
            let mut fake = made();
            let open = granting(private(), sid, 0x12_00a9, inherit_only);
            fake.set(at, attributes, open);
            let done = judged(&fake);
            assert!(not_private(&done, at), "{at} {sid}: {done:?}");
        }
    }
    let mut fake = made();
    let mut none = private();
    none.grants = None;
    fake.set(LOG, 0x20, none);
    assert!(
        not_private(&judged(&fake), LOG),
        "no list grants everything"
    );
}

/// A log rotated while the folder is walked is not there when it is read; what is there
/// and cannot be read still refuses, and so does a gone entry of the plugins.
#[test]
fn an_entry_gone_during_the_walk_is_skipped_and_nothing_else_is() {
    let old = format!("{MINE}/old");
    let inner = format!("{old}/b.log");
    let mut fake = made();
    fake.folder(&old);
    fake.file(&inner);
    fake.set(&old, DIRECTORY, private());
    fake.set(&inner, 0x20, private());
    for gone in [LOG, old.as_str()] {
        fake.gone = [PathBuf::from(gone)].into();
        judged(&fake).unwrap();
    }
    fake.gone.clear();
    fake.unreadable = [PathBuf::from(LOG)].into();
    let done = judged(&fake);
    assert!(done.is_err(), "{done:?}");
    fake.unreadable.clear();
    fake.gone = [PathBuf::from(MINE)].into();
    assert!(judged(&fake).is_err(), "the folder itself");
    let mut plugins = Fake::installed();
    plugins.folder("/disk/ProgramData/infopanel-rs/plugins/a");
    plugins.gone = [PathBuf::from("/disk/ProgramData/infopanel-rs/plugins/a")].into();
    let done = judge_tree(
        Path::new("/disk/ProgramData/infopanel-rs/plugins"),
        &plugins,
    );
    assert!(done.is_err(), "{done:?}");
}

/// Only what the reading does not find is passed over: a name, an attribute or a
/// permission that refuses still does, though the entry is gone a moment later.
#[test]
fn an_entry_that_is_refused_is_not_passed_over_because_it_is_leaving() {
    let dotted = format!("{MINE}/a.");
    let mut fake = made();
    fake.file(&dotted);
    fake.set(&dotted, 0x20, private());
    fake.gone = [PathBuf::from(&dotted)].into();
    assert!(not_private(&judged(&fake), &dotted), "a name with a dot");
    for (attributes, security) in [
        (REPARSE_POINT, private()),
        (0x20, granting(private(), USERS, 0x12_00a9, false)),
    ] {
        let mut fake = made();
        fake.set(LOG, attributes, security);
        fake.leaving = [PathBuf::from(LOG)].into();
        let done = judged(&fake);
        assert!(not_private(&done, LOG), "{attributes}: {done:?}");
    }
}
