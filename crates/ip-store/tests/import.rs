//! `SharedModel.ImportProfile`.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

mod common;

use common::{TempDir, data, guid, model_data, names, profile, put, read, store, unzip, zip_of};
use ip_store::{Store, StoreError};

fn profile_xml() -> Vec<u8> {
    ip_model::write_profile(&profile(1), &Default::default())
}

fn items_xml() -> Vec<u8> {
    model_data("oracle/every_type.xml")
}

/// Imports and checks that nothing at all was left in the data folder.
fn refused(store: &Store, entries: &[(&str, &[u8])]) -> StoreError {
    let out = TempDir::new();
    let archive = out.join("a.infopanel");
    zip_of(&archive, entries);
    let error = store.import(&archive).unwrap_err();
    assert!(names(store.dir().root()).is_empty(), "{error}");
    error
}

/// Observed: archives written by .NET, with the separators of Windows and a folder
/// entry, and with those of the other systems.
#[test]
fn archives_written_by_dotnet_are_imported() {
    for name in ["windows.infopanel", "slash.infopanel"] {
        let (folder, store) = store();
        let done = store.import(&data(name)).unwrap();

        assert_eq!(done.profile.name, "[Import] My screen: 1/2");
        assert_eq!((done.profile.width, done.profile.height), (1920, 480));
        assert!(done.profile.active);
        assert_ne!(
            done.profile.guid.to_string(),
            "b1480583-5510-4f08-9ecb-acc427ab1afe"
        );
        let id = done.profile.guid;
        assert_eq!(read(store.dir().items(&id)), items_xml(), "{name}");
        assert_eq!(
            done.items.items.len(),
            ip_model::read_display_items(&items_xml())
                .unwrap()
                .items
                .len()
        );
        let assets = store.dir().assets(&id);
        assert_eq!(names(&assets), ["frame & 1.png", "logo.png"]);
        assert_eq!(read(assets.join("logo.png")), b"not really a png");
        assert_eq!(read(assets.join("frame & 1.png")), vec![b'f'; 4096]);
        // The list of profiles is for the caller to save, and nothing else is left.
        assert!(!folder.join("profiles.xml").exists());
        assert_eq!(names(folder.path()).len(), 6);
    }
}

#[test]
fn what_is_exported_is_imported_back() {
    let (_folder, store) = store();
    let out = TempDir::new();
    put(store.dir().items(&guid(1)), items_xml());
    put(store.dir().assets(&guid(1)).join("a.png"), "a");
    let archive = store.export(&profile(1), out.path()).unwrap();

    let done = store.import(&archive).unwrap();

    assert_eq!(done.profile.name, "[Import] Profile 1");
    assert_eq!(read(store.dir().items(&done.profile.guid)), items_xml());
    assert_eq!(
        read(store.dir().assets(&done.profile.guid).join("a.png")),
        b"a"
    );
    assert_eq!(unzip(&archive).len(), 3);
}

#[test]
fn entry_names_are_compared_without_case() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let archive = out.join("a.infopanel");
    zip_of(
        &archive,
        &[
            ("PROFILE.XML", &profile_xml()),
            ("displayitems.Xml", &items_xml()),
            ("ASSETS\\A.png", b"a"),
            ("Assets/nested/b.png", b"b"),
            ("assets\\empty\\", b""),
            ("readme.txt", b"ignored"),
        ],
    );
    let done = store.import(&archive).unwrap();
    // As the program does, a nested file is taken by its name alone.
    let assets = store.dir().assets(&done.profile.guid);
    assert_eq!(names(&assets), ["A.png", "b.png"]);
}

#[test]
fn an_archive_without_assets_is_imported() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let archive = out.join("a.infopanel");
    let entries = [
        ("Profile.xml", profile_xml()),
        ("DisplayItems.xml", items_xml()),
    ];
    zip_of(
        &archive,
        &entries.each_ref().map(|(n, b)| (*n, b.as_slice())),
    );
    let done = store.import(&archive).unwrap();
    assert!(!store.dir().assets(&done.profile.guid).exists());
    assert!(store.dir().items(&done.profile.guid).exists());
}

/// The C# program says "Profile Imported" all the same.
#[test]
fn both_documents_are_required() {
    let (_folder, store) = store();
    let only_items = [("DisplayItems.xml", items_xml())];
    let only_items = only_items.each_ref().map(|(n, b)| (*n, b.as_slice()));
    let error = refused(&store, &only_items);
    assert!(matches!(error, StoreError::Incomplete("Profile.xml")));
    let error = refused(&store, &[("Profile.xml", &profile_xml())]);
    assert!(matches!(error, StoreError::Incomplete("DisplayItems.xml")));
}

/// The C# program imports an empty profile from unreadable items.
#[test]
fn unreadable_documents_are_refused() {
    let (_folder, store) = store();
    let good = (profile_xml(), items_xml());
    for (profile, items) in [(good.0.as_slice(), &b"<broken"[..]), (b"<broken", &good.1)] {
        let entries = [("Profile.xml", profile), ("DisplayItems.xml", items)];
        let error = refused(&store, &entries);
        assert!(matches!(error, StoreError::Unreadable { .. }), "{error}");
    }
}

#[test]
fn a_file_that_is_not_an_archive_is_refused() {
    let (_folder, store) = store();
    let out = TempDir::new();
    put(out.join("a.infopanel"), "not a zip");
    let refused = store.import(&out.join("a.infopanel"));
    assert!(matches!(refused, Err(StoreError::Zip(_))));
    assert!(store.import(&out.join("absent.infopanel")).is_err());
    assert!(names(store.dir().root()).is_empty());
}
