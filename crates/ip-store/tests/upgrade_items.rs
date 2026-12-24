//! Version 114 kept the absolute paths of the images (`Upgrade_File_Structure_From_1_1_4`).
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

mod common;

use common::{TempDir, guid, put, read, store};
use ip_model::{DisplayItem, DisplayItems, GroupItem, ImageItem, TextItem};
use ip_store::{DataDir, Store, fresh_settings};

fn image(path: &std::path::Path) -> DisplayItem {
    let mut item = ImageItem::default();
    item.image.file_path = Some(path.to_str().unwrap().to_owned());
    DisplayItem::Image(item)
}

/// The file name and whether it is relative, for every image, groups included.
fn images(items: &[DisplayItem]) -> Vec<(String, bool)> {
    let mut found = Vec::new();
    for item in items {
        match item {
            DisplayItem::Image(it) => {
                let path = it.image.file_path.clone().unwrap_or_default();
                found.push((path, it.image.relative_path));
            }
            DisplayItem::Group(it) => found.extend(images(&it.items)),
            _ => {}
        }
    }
    found
}

fn upgrade(store: &Store) -> ip_store::Upgrade {
    let mut settings = fresh_settings();
    settings.version = 114;
    let done = store.upgrade(&mut settings).unwrap();
    assert_eq!(settings.version, 131);
    done
}

#[test]
fn images_are_copied_into_the_assets_of_their_profile() {
    let (_folder, store) = store();
    let pictures = TempDir::new();
    let (one, two) = (pictures.join("a/logo.png"), pictures.join("b/logo.png"));
    put(&one, "first");
    put(&two, "second");
    let gone = pictures.join("gone.png");
    let group = GroupItem {
        items: vec![image(&two)],
        ..GroupItem::default()
    };
    let list = DisplayItems {
        items: vec![
            image(&one),
            DisplayItem::Group(group),
            image(&gone),
            image(&one),
        ],
        ..DisplayItems::default()
    };
    store.save_items(&guid(1), &list).unwrap();

    let done = upgrade(&store);

    let saved = store.load_items(&guid(1)).unwrap().value().unwrap();
    let gone = gone.to_str().unwrap().to_owned();
    let expected = [
        ("logo.png".to_owned(), true),
        // The C# overwrites the first image with the second: here both are kept.
        ("logo (2).png".to_owned(), true),
        (gone.clone(), false),
        ("logo.png".to_owned(), true),
    ];
    assert_eq!(images(&saved.items), expected);
    let assets = store.dir().assets(&guid(1));
    assert_eq!(read(assets.join("logo.png")), b"first");
    assert_eq!(read(assets.join("logo (2).png")), b"second");
    assert_eq!(done.missing_images, [std::path::PathBuf::from(gone)]);
}

#[test]
fn a_file_without_images_to_copy_is_not_rewritten_and_an_unreadable_one_stays() {
    let (folder, store) = store();
    let text = DisplayItems {
        // An image not chosen yet is not a missing file (`ConfigModel.cs:1060-1062`).
        items: vec![
            DisplayItem::Text(TextItem::default()),
            image(std::path::Path::new("")),
        ],
        ..DisplayItems::default()
    };
    store.save_items(&guid(1), &text).unwrap();
    let broken = store.dir().items(&guid(2));
    put(&broken, "broken");
    put(folder.join("profiles/notes.txt"), "not a profile");

    let done = upgrade(&store);

    assert_eq!(done.unread, std::slice::from_ref(&broken));
    assert_eq!(read(&broken), b"broken");
    assert!(done.missing_images.is_empty());
    assert!(
        !store
            .dir()
            .items(&guid(1))
            .with_extension("xml.bak")
            .exists()
    );
}

/// A profile may name another computer or a device: never looked at, in either mode.
/// The first path names a real file on Linux, so a look at it would copy it.
#[test]
fn a_path_of_a_server_or_a_device_is_skipped_before_the_disk() {
    for strict in [false, true] {
        let folder = TempDir::new();
        let pictures = TempDir::new();
        put(pictures.join("logo.png"), "picture");
        let doubled = format!("/{}", pictures.join("logo.png").to_str().unwrap());
        let named = [
            doubled.as_str(),
            r"\\server\share\x.png",
            "//server/x.png",
            r"\\?\UNC\server\share\x.png",
            r"\\.\pipe\x.png",
        ];
        let data = if strict {
            DataDir::strict(folder.join("data"))
        } else {
            DataDir::new(folder.join("data"))
        };
        let store = Store::new(data);
        let list = DisplayItems {
            items: named.map(|path| image(path.as_ref())).into(),
            ..DisplayItems::default()
        };
        store.save_items(&guid(1), &list).unwrap();

        let done = upgrade(&store);

        assert_eq!(done.skipped, named.len(), "strict: {strict}");
        assert_eq!(done.missing_images, named.map(std::path::PathBuf::from));
        assert!(!store.dir().assets(&guid(1)).exists(), "strict: {strict}");
    }
}
