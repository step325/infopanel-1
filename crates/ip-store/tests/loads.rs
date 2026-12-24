//! Reading: absent, read, recovered and damaged are different things.
mod common;

use std::time::{Duration, SystemTime};

use common::{guid, model_data, profiles, put, read, starting, store};
use ip_store::{Damage, Loaded, Peeked};

const BROKEN: &[u8] = b"<Settings><UiWidth>12";

#[test]
fn an_absent_file_is_missing() {
    let (_folder, store) = store();
    assert!(matches!(store.load_settings(), Ok(Loaded::Missing)));
    assert!(matches!(store.load_profiles(), Ok(Loaded::Missing)));
    assert!(matches!(store.load_items(&guid(1)), Ok(Loaded::Missing)));
}

#[test]
fn a_damaged_file_is_replaced_by_its_backup() {
    let (folder, store) = store();
    put(folder.join("settings.xml"), BROKEN);
    put(folder.join("settings.xml.bak"), model_data("settings.xml"));
    let written = SystemTime::now() - Duration::from_secs(3600);
    let backup = std::fs::File::options()
        .write(true)
        .open(folder.join("settings.xml.bak"));
    backup.unwrap().set_modified(written).unwrap();
    let loaded = store.load_settings().unwrap();
    let Loaded::Restored { value, damaged } = loaded else {
        panic!("not restored: {loaded:?}");
    };
    assert_eq!(value.version, 131);
    assert_eq!(read(damaged.unwrap()), BROKEN);
    assert_eq!(
        read(folder.join("settings.xml")),
        model_data("settings.xml")
    );
    // The file is as old as what it holds.
    let restored = std::fs::metadata(folder.join("settings.xml")).unwrap();
    assert_eq!(restored.modified().unwrap(), written);
}

#[test]
fn a_missing_file_is_taken_from_its_backup() {
    let (folder, store) = store();
    put(folder.join("profiles.xml.bak"), model_data("profiles.xml"));
    let loaded = store.load_profiles().unwrap();
    assert!(matches!(loaded, Loaded::Restored { damaged: None, .. }));
    assert_eq!(
        read(folder.join("profiles.xml")),
        model_data("profiles.xml")
    );
}

#[test]
fn without_a_backup_a_damaged_file_is_kept_under_a_name_that_says_it() {
    let (folder, store) = store();
    let items = store.dir().items(&guid(1));
    put(&items, BROKEN);
    let loaded = store.load_items(&guid(1)).unwrap();
    let Loaded::Damaged { aside, damage } = loaded else {
        panic!("not damaged: {loaded:?}");
    };
    assert!(matches!(damage, Damage::Unreadable(_)));
    assert!(aside.to_str().unwrap().contains(".xml.corrupt-"));
    assert_eq!(read(&aside), BROKEN);
    assert!(!items.exists());
    // It does not become a mere absence at the next start.
    let again = store.load_items(&guid(1)).unwrap();
    assert!(matches!(
        again,
        Loaded::Damaged {
            damage: Damage::Earlier,
            ..
        }
    ));
    assert_eq!(starting(&folder.join("profiles"), "").len(), 1);
}

#[test]
fn two_damaged_files_are_both_kept() {
    let (folder, store) = store();
    for content in [BROKEN, b"".as_slice()] {
        put(folder.join("settings.xml"), content);
        let loaded = store.load_settings().unwrap();
        assert!(matches!(loaded, Loaded::Damaged { .. }));
    }
    assert_eq!(starting(folder.path(), "settings.xml.corrupt-").len(), 2);
}

/// The C# program crashes on such a list (`ConfigModel.cs:994`).
#[test]
fn a_list_without_profiles_is_damaged() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    store.save_profiles(&profiles(&[1, 2])).unwrap();
    let empty = br#"<?xml version="1.0" encoding="utf-8"?><ArrayOfProfile />"#;
    put(folder.join("profiles.xml"), empty);
    let loaded = store.load_profiles().unwrap();
    let Loaded::Restored { value, .. } = loaded else {
        panic!("not restored: {loaded:?}");
    };
    assert_eq!(value.profiles.len(), 1);
}

#[test]
fn a_file_that_cannot_be_opened_is_an_error_and_is_not_moved() {
    let (folder, store) = store();
    put(folder.join("settings.xml/inside"), b"not a file");
    assert!(store.load_settings().is_err());
    assert!(folder.join("settings.xml/inside").exists());
}

/// For who does not hold the data folder: the file and then its backup are read, and
/// everything stays where it is.
#[test]
fn a_look_at_files_moves_and_restores_nothing() {
    let (folder, store) = store();
    assert!(matches!(store.peek_settings(), Ok(Peeked::Missing)));
    put(folder.join("settings.xml"), BROKEN);
    assert!(matches!(store.peek_settings(), Ok(Peeked::Damaged(_))));
    put(folder.join("profiles.xml.bak"), model_data("profiles.xml"));
    assert!(matches!(store.peek_profiles(), Ok(Peeked::Backup(_))));
    assert_eq!(read(folder.join("settings.xml")), BROKEN);
    assert!(!folder.join("profiles.xml").exists());
    assert!(starting(folder.path(), "settings.xml.corrupt-").is_empty());
    // Set aside by the program that runs: still not a mere absence.
    store.load_settings().unwrap();
    assert!(matches!(
        store.peek_settings(),
        Ok(Peeked::Damaged(Damage::Earlier))
    ));
    put(store.dir().items(&guid(1)), BROKEN);
    assert!(matches!(store.peek_items(&guid(1)), Ok(Peeked::Damaged(_))));
    assert_eq!(read(store.dir().items(&guid(1))), BROKEN);
}

/// What the save label of the design page shows for a list just opened.
#[test]
fn the_time_of_the_items_of_a_profile_is_that_of_their_file() {
    let (folder, store) = store();
    assert_eq!(store.items_modified(&guid(1)), None);
    let written = SystemTime::now() - Duration::from_secs(7200);
    let path = folder.join(&format!("profiles/{}.xml", guid(1)));
    put(&path, model_data("displayitems.xml"));
    let file = std::fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(written).unwrap();
    let kept = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(store.items_modified(&guid(1)), Some(kept));
}

/// The Logs page: the end of a long file, from the start of a line.
#[test]
fn the_end_of_a_file_is_read_from_the_start_of_a_line() {
    let (folder, store) = store();
    let path = folder.join("logs/a.log");
    assert_eq!(store.dir().read_tail(&path, 8).unwrap(), None);
    put(&path, "one\ntwo\nthree\n");
    let tail = |limit| {
        let tail = store.dir().read_tail(&path, limit).unwrap().unwrap();
        (String::from_utf8(tail.bytes).unwrap(), tail.cut)
    };
    assert_eq!(tail(100), ("one\ntwo\nthree\n".to_owned(), false));
    assert_eq!(tail(u64::MAX), tail(14));
    // Cut inside a line: what is left of it is dropped.
    assert_eq!(tail(8), ("three\n".to_owned(), true));
    // Cut between two lines: the whole line is kept.
    assert_eq!(tail(10), ("two\nthree\n".to_owned(), true));
}
