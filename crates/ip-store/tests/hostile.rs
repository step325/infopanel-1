//! Archives made to write where they must not, or to fill the disk.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

mod common;

use common::{TempDir, model_data, names, profile, put, zip_of};
use ip_store::{DataDir, ImportLimits, Store, StoreError};

fn documents() -> [(&'static str, Vec<u8>); 2] {
    let profile = ip_model::write_profile(&profile(1), &Default::default());
    let items = model_data("oracle/every_type.xml");
    [("Profile.xml", profile), ("DisplayItems.xml", items)]
}

/// A data folder two levels down, so that an escape would be seen.
fn nested() -> (TempDir, Store) {
    let outer = TempDir::new();
    put(outer.join("in/data/settings.xml"), "there before");
    let store = Store::new(DataDir::new(outer.join("in/data")));
    (outer, store)
}

/// Imports the two documents and `extra`, with the limits given.
fn refused(extra: &[(&str, &[u8])], limits: ImportLimits) -> StoreError {
    let (outer, store) = nested();
    let archives = TempDir::new();
    let archive = archives.join("a.infopanel");
    let documents = documents();
    let mut entries: Vec<_> = documents.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    entries.extend_from_slice(extra);
    zip_of(&archive, &entries);
    let error = store.import_with(&archive, limits).unwrap_err();
    assert_eq!(
        names(outer.path()),
        ["in/", "in/data/", "in/data/settings.xml"],
        "{error}"
    );
    error
}

#[test]
fn a_path_that_leads_outside_refuses_the_whole_archive() {
    for name in [
        "assets/../../x",
        r"assets\..\..\x",
        r"assets/..\x",
        "assets/..",
        "assets/.. ",
        "assets/C:x",
        r"assets\C:\x",
        "assets/a.png:stream",
        "assets/CON.png",
        "assets/nul",
        "assets/a\0b",
        "assets/trailing.",
        "../x",
        "/etc/x",
        r"\\server\share\x",
        "C:/x",
        "sub/../../x",
    ] {
        let good: (&str, &[u8]) = ("assets/good.png", b"good");
        let error = refused(&[good, (name, b"evil")], ImportLimits::default());
        assert!(
            matches!(error, StoreError::UnsafeName(_)),
            "{name}: {error}"
        );
    }
}

/// The sizes an archive declares are not believed: what comes out is counted.
#[test]
fn an_archive_that_grows_too_large_is_refused() {
    let zeros = vec![0_u8; 1 << 20];
    let limits = ImportLimits {
        bytes: 500_000,
        ..ImportLimits::default()
    };
    let error = refused(&[("assets/bomb.png", &zeros)], limits);
    assert!(matches!(error, StoreError::TooLarge));
    // The limit is on the whole, not on each file.
    let half = vec![0_u8; 300_000];
    let error = refused(&[("assets/a.png", &half), ("assets/b.png", &half)], limits);
    assert!(matches!(error, StoreError::TooLarge));
}

#[test]
fn an_archive_with_too_many_entries_is_refused() {
    let limits = ImportLimits {
        entries: 3,
        ..ImportLimits::default()
    };
    let error = refused(&[("assets/a.png", b"a"), ("assets/b.png", b"b")], limits);
    assert!(matches!(error, StoreError::TooLarge));
}

/// A failure half way removes what was already extracted.
#[test]
fn a_file_that_cannot_be_written_leaves_nothing() {
    let long = format!("assets/{}.png", "n".repeat(300));
    let good: (&str, &[u8]) = ("assets/good.png", b"good");
    let error = refused(&[good, (&long, b"x")], ImportLimits::default());
    assert!(matches!(error, StoreError::Io { .. }), "{error}");
}
