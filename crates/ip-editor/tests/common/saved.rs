//! A data folder with one profile, for the tests of saving.

use std::time::{Duration, Instant};

use ip_editor::{AutosaveRules, EditSession};
use ip_model::{Guid, Listed, Profile, Profiles};
use ip_store::{DataDir, Store};

use super::{TempDir, items, profile};

pub fn rules(enabled: bool) -> AutosaveRules {
    AutosaveRules {
        enabled,
        idle: Duration::from_secs(3),
    }
}

pub fn one() -> Profile {
    Profile {
        guid: Guid::from_bytes([7; 16]),
        ..profile()
    }
}

pub fn setup() -> (TempDir, Store) {
    let folder = TempDir::new();
    let store = Store::new(DataDir::new(folder.path()));
    store.save_items(&one().guid, &items("a")).unwrap();
    (folder, store)
}

pub fn opened(store: &Store) -> EditSession {
    EditSession::open(store, one()).unwrap().0
}

pub fn list() -> Profiles {
    Profiles {
        profiles: vec![Listed::Known(one())],
        ..Profiles::default()
    }
}

/// Lets the idle time pass, as the timer of the interface would.
pub fn idle(editor: &mut EditSession, store: &Store, rules: AutosaveRules) -> bool {
    let start = Instant::now();
    assert!(!editor.tick(store, rules, start).unwrap());
    editor.tick(store, rules, start + rules.idle).unwrap()
}
