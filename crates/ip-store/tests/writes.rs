//! Writing: atomic, faithful, with the previous version kept.
mod common;

use std::time::{Duration, SystemTime};

use common::{guid, model_data, profiles, put, read, starting, store};
use ip_model::Profiles;
use ip_store::{Loaded, StoreError};

/// Observed: files written by .NET come back the same byte for byte.
#[test]
fn what_dotnet_wrote_is_saved_as_it_was() {
    let (folder, store) = store();
    let items = store.dir().items(&guid(1));
    put(folder.join("settings.xml"), model_data("settings.xml"));
    put(folder.join("profiles.xml"), model_data("profiles.xml"));
    put(&items, model_data("displayitems.xml"));

    let settings = store.load_settings().unwrap().value().unwrap();
    store.save_settings(&settings).unwrap();
    let list = store.load_profiles().unwrap().value().unwrap();
    store.save_profiles(&list).unwrap();
    let loaded = store.load_items(&guid(1)).unwrap().value().unwrap();
    store.save_items(&guid(1), &loaded).unwrap();

    assert_eq!(
        read(folder.join("settings.xml")),
        model_data("settings.xml")
    );
    assert_eq!(
        read(folder.join("profiles.xml")),
        model_data("profiles.xml")
    );
    assert_eq!(read(&items), model_data("displayitems.xml"));
    // Nothing changed, so there is no previous version to keep.
    assert!(starting(folder.path(), "settings.xml.").is_empty());
}

#[test]
fn a_save_keeps_the_previous_version_and_no_temporary_file() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    let first = read(folder.join("profiles.xml"));
    store.save_profiles(&profiles(&[1, 2])).unwrap();
    assert_eq!(read(folder.join("profiles.xml.bak")), first);
    let second = read(folder.join("profiles.xml"));
    // Saving the same again must not replace the previous version with the current one.
    store.save_profiles(&profiles(&[1, 2])).unwrap();
    assert_eq!(read(folder.join("profiles.xml.bak")), first);
    assert_ne!(first, second);
    assert_eq!(starting(folder.path(), "profiles.xml").len(), 2);
}

#[test]
fn a_damaged_file_is_set_aside_and_never_becomes_the_backup() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    store.save_profiles(&profiles(&[1, 2])).unwrap();
    let backup = read(folder.join("profiles.xml.bak"));
    put(folder.join("profiles.xml"), b"<ArrayOfProfile><Prof");

    store.save_profiles(&profiles(&[3])).unwrap();

    assert_eq!(read(folder.join("profiles.xml.bak")), backup);
    let aside = starting(folder.path(), "profiles.xml.corrupt-");
    assert_eq!(read(&aside[0]), b"<ArrayOfProfile><Prof");
}

#[test]
fn a_list_without_profiles_is_refused() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    let saved = read(folder.join("profiles.xml"));
    let refused = store.save_profiles(&Profiles::default());
    assert!(matches!(refused, Err(StoreError::NoProfiles)));
    assert_eq!(read(folder.join("profiles.xml")), saved);
}

#[test]
fn a_target_that_cannot_be_replaced_leaves_no_temporary_file() {
    let (folder, store) = store();
    put(
        folder.join("profiles.xml/inside"),
        b"a folder where the file goes",
    );
    assert!(store.save_profiles(&profiles(&[1])).is_err());
    assert_eq!(starting(folder.path(), "profiles.xml").len(), 1);
}

/// Stands for a full disk: the temporary file cannot be written.
#[cfg(unix)]
#[test]
fn a_write_that_fails_leaves_the_file_as_it_was() {
    use std::os::unix::fs::PermissionsExt;
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    let saved = read(folder.join("profiles.xml"));
    let lock = |mode| {
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(folder.path(), permissions).unwrap();
    };
    lock(0o555);
    let written = store.save_profiles(&profiles(&[1, 2]));
    lock(0o755);
    assert!(written.is_err());
    assert_eq!(read(folder.join("profiles.xml")), saved);
    assert!(matches!(store.load_profiles(), Ok(Loaded::Read(_))));
}

/// What a killed process leaves: its names are never used again, so they would pile up.
#[test]
fn temporary_files_of_a_killed_process_are_removed() {
    let (folder, store) = store();
    let id = guid(1);
    let left = [
        format!("import-{id}.tmp/big.mp4"),
        "settings.xml.999-0.tmp".to_owned(),
        format!("profiles/{id}.xml.999-1.tmp"),
        format!("assets/{id}/a.png.999-2.tmp"),
        format!("autosave/profiles/{id}.xml.999-3.tmp"),
    ];
    let kept = [
        "settings.xml".to_owned(),
        "notes.tmp".to_owned(),
        "import-mine.tmp/a".to_owned(),
        format!("assets/{id}/take.2.tmp"),
    ];
    for name in left.iter().chain(&kept) {
        put(folder.join(name), "content");
    }

    assert_eq!(store.remove_leftovers().unwrap(), left.len());

    assert!(!folder.join(&format!("import-{id}.tmp")).exists());
    assert!(left.iter().all(|name| !folder.join(name).exists()));
    assert!(kept.iter().all(|name| folder.join(name).exists()));
}

/// Nearest: `a_damaged_file_is_set_aside_and_never_becomes_the_backup`, which keeps the
/// damaged copy; only those of the automatic copy can be removed.
#[test]
fn only_the_damaged_automatic_copies_of_a_profile_are_removed() {
    let (folder, store) = store();
    // No folder yet: nothing to remove.
    store.remove_damaged_autosaves(&guid(1)).unwrap();
    let copy = store.dir().autosave_items(&guid(1));
    let beside = |end: &str| {
        let mut name = copy.clone().into_os_string();
        name.push(end);
        std::path::PathBuf::from(name)
    };
    let damaged = [beside(".corrupt-1"), beside(".corrupt-1766000000")];
    let mut kept = vec![copy.clone(), beside(".bak"), beside(".corrupt-")];
    kept.extend([".corrupt-1x", ".corrupt-1-2", ".bak.corrupt-1"].map(beside));
    kept.push(store.dir().autosave_items(&guid(2)));
    kept.push(store.dir().items(&guid(1)).with_extension("xml.corrupt-1"));
    kept.push(beside(".corrupt-2").join("inside.corrupt-3"));
    for path in damaged.iter().chain(&kept) {
        put(path, b"x");
    }
    #[cfg(unix)]
    let link = {
        let link = beside(".corrupt-4");
        std::os::unix::fs::symlink(folder.join("elsewhere"), &link).unwrap();
        put(folder.join("elsewhere"), b"x");
        link
    };

    store.remove_damaged_autosaves(&guid(1)).unwrap();
    assert!(damaged.iter().all(|path| !path.exists()));
    assert!(kept.iter().all(|path| path.is_file()));
    #[cfg(unix)]
    assert!(link.is_symlink() && folder.join("elsewhere").is_file());
}

/// The backup is as old as what it holds, not as the save that made it: a file restored
/// from it must not pass for newer than an automatic copy made in between.
#[test]
fn the_backup_keeps_the_date_of_what_it_holds() {
    let (folder, store) = store();
    store.save_profiles(&profiles(&[1])).unwrap();
    let file = folder.join("profiles.xml");
    let written = SystemTime::now() - Duration::from_secs(7200);
    let opened = std::fs::File::options().write(true).open(&file);
    opened.unwrap().set_modified(written).unwrap();
    let copied = SystemTime::now() - Duration::from_secs(3600);

    store.save_profiles(&profiles(&[1, 2])).unwrap();
    let date = |path| std::fs::metadata(path).unwrap().modified().unwrap();
    assert_eq!(date(folder.join("profiles.xml.bak")), written);

    put(&file, b"<ArrayOfProfile><Prof");
    assert!(matches!(store.load_profiles(), Ok(Loaded::Restored { .. })));
    assert!(date(file) < copied);
}
