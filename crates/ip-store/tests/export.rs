//! `SharedModel.ExportProfile`.
mod common;

use std::path::Path;

use common::{TempDir, data, guid, model_data, names, profile, put, read, store, unzip};
use ip_model::{Guid, Profile, TargetWindow, read_display_items, read_profile};
use ip_store::{StoreError, is_profile_archive};

/// The profile of the oracle (`tools/oracle/archive`), placed somewhere on a desktop.
fn exported() -> Profile {
    Profile {
        name: "My screen: 1/2".into(),
        width: 1920,
        height: 480,
        show_fps: true,
        background_color: "#80000000".into(),
        font: "Segoe UI".into(),
        font_size: 48,
        color: "#FF00FF00".into(),
        open_gl: true,
        font_scale: 1.5,
        // None of this leaves with the profile.
        window_x: 40,
        active: false,
        topmost: true,
        target_window: Some(TargetWindow::default()),
        trigger_process_names: Some("game.exe".into()),
        ..profile(1)
    }
}

/// Observed: `Profile.xml` as .NET writes it, but for the random identifier.
#[test]
fn the_profile_is_written_as_the_program_writes_it() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let archive = store.export(&exported(), out.path()).unwrap();

    let entries = unzip(&archive);
    let written = String::from_utf8(entries[0].1.clone()).unwrap();
    let (read_back, _) = read_profile(written.as_bytes()).unwrap();
    assert_ne!(read_back.guid, guid(1));
    assert_ne!(read_back.guid, Guid::default());
    let oracle = String::from_utf8(read(data("export_profile.xml"))).unwrap();
    let oracle = if cfg!(windows) {
        oracle
    } else {
        oracle.replace("\r\n", "\n")
    };
    let id = "b1480583-5510-4f08-9ecb-acc427ab1afe";
    assert_eq!(written.replace(&read_back.guid.to_string(), id), oracle);
}

#[test]
fn the_archive_holds_the_saved_items_and_every_asset() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let items = model_data("oracle/every_type.xml");
    put(store.dir().items(&guid(1)), &items);
    put(store.dir().assets(&guid(1)).join("logo.png"), "logo");
    put(store.dir().assets(&guid(1)).join("é & 1.mp4"), "video");
    put(
        store.dir().assets(&guid(1)).join("sub/ignored"),
        "not one level",
    );

    let archive = store.export(&exported(), out.path()).unwrap();

    let entries = unzip(&archive);
    let listed: Vec<_> = entries.iter().map(|(name, _)| name.as_str()).collect();
    // Forward slashes, which the program accepts.
    let expected = [
        "Profile.xml",
        "DisplayItems.xml",
        "assets/logo.png",
        "assets/é & 1.mp4",
    ];
    assert_eq!(listed, expected);
    assert_eq!(entries[1].1, items);
    assert_eq!(entries[3].1, b"video");
    let name = archive.file_name().unwrap().to_str().unwrap().to_owned();
    let seconds = name.strip_prefix("My_screen__1_2-").unwrap();
    let seconds = seconds.strip_suffix(".infopanel").unwrap();
    assert!(seconds.parse::<u64>().unwrap() > 1_700_000_000);
    assert_eq!(names(out.path()), [name]);
}

/// The C# program leaves the entry out, and the archive cannot be imported.
#[test]
fn a_profile_never_saved_exports_an_empty_list() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let archive = store.export(&exported(), out.path()).unwrap();
    let entries = unzip(&archive);
    let list = read_display_items(&entries[1].1).unwrap();
    assert!(list.items.is_empty());
}

#[test]
fn damaged_items_are_not_exported() {
    let (_folder, store) = store();
    let out = TempDir::new();
    put(store.dir().items(&guid(1)), "broken");
    for _ in 0..2 {
        let refused = store.export(&exported(), out.path());
        assert!(matches!(refused, Err(StoreError::DamagedItems(_))));
    }
    assert!(names(out.path()).is_empty());
}

/// Not even from the backup: the last changes would be lost without a word. The next
/// reading of the items restores it, and says so.
#[test]
fn an_export_restores_and_moves_nothing() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let items = store.dir().items(&guid(1));
    put(&items, "broken");
    let backup = items.with_extension("xml.bak");
    put(&backup, model_data("oracle/every_type.xml"));
    for gone in [false, true] {
        if gone {
            std::fs::remove_file(&items).unwrap();
        }
        let before = names(store.dir().root());
        let refused = store.export(&exported(), out.path());
        assert!(
            matches!(refused, Err(StoreError::DamagedItems(_))),
            "{gone}"
        );
        assert_eq!(names(store.dir().root()), before);
    }
    assert!(names(out.path()).is_empty());
}

/// The C# program replaces the first archive (`SharedModel.cs:1237-1238`).
#[test]
fn a_second_export_does_not_replace_the_first() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let first = store.export(&exported(), out.path()).unwrap();
    let second = store.export(&exported(), out.path()).unwrap();
    assert_ne!(first, second);
    assert!(is_profile_archive(&second));
    assert_eq!(names(out.path()).len(), 2);
}

#[test]
fn a_folder_that_is_not_there_is_an_error() {
    let (folder, store) = store();
    assert!(store.export(&exported(), &folder.join("nowhere")).is_err());
    assert!(!folder.join("nowhere").exists());
}

/// The C# page compares the extension with its case, and ignores `.INFOPANEL`.
#[test]
fn the_extension_is_recognised_in_any_case() {
    for name in ["a.infopanel", "B.INFOPANEL", "/x/c.InfoPanel"] {
        assert!(is_profile_archive(Path::new(name)), "{name}");
    }
    for name in ["a.sensorpanel", "infopanel", "a.infopanel.zip"] {
        assert!(!is_profile_archive(Path::new(name)), "{name}");
    }
}

/// Writes an archive for `tools/oracle/archive read`, which says what the C# program
/// takes from it:
/// `IP_STORE_SAMPLE=<folder> cargo test -p ip-store --test export -- --ignored`
#[test]
#[ignore = "writes a sample for the .NET oracle"]
fn a_sample_archive_for_the_oracle() {
    let Some(out) = std::env::var_os("IP_STORE_SAMPLE") else {
        return;
    };
    let (_folder, store) = store();
    put(
        store.dir().items(&guid(1)),
        model_data("oracle/every_type.xml"),
    );
    put(store.dir().assets(&guid(1)).join("é & 1.png"), "image");
    store.export(&exported(), Path::new(&out)).unwrap();
}
