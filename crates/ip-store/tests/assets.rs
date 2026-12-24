//! Images and videos brought into the folder of a profile.
mod common;

use common::{TempDir, guid, names, put, read, store};
use ip_store::{StoreError, new_guid};

#[test]
fn a_chosen_file_is_copied_under_its_name() {
    let (_folder, store) = store();
    let pictures = TempDir::new();
    let logo = pictures.join("logo.png");
    put(&logo, "first");

    assert_eq!(store.add_asset(&guid(1), &logo).unwrap(), "logo.png");
    assert_eq!(store.add_asset(&guid(1), &logo).unwrap(), "logo.png");

    let assets = store.dir().assets(&guid(1));
    assert_eq!(read(assets.join("logo.png")), b"first");
    assert_eq!(names(&assets), ["logo.png"]);
    assert_eq!(read(&logo), b"first");
}

/// The C# program overwrites, so that older items show the new picture.
#[test]
fn another_file_with_the_same_name_does_not_replace_the_first() {
    let (_folder, store) = store();
    let pictures = TempDir::new();
    let (one, two, three) = (
        pictures.join("a/clip.mp4"),
        pictures.join("b/clip.mp4"),
        pictures.join("c/clip.mp4"),
    );
    put(&one, "one");
    put(&two, "two");
    put(&three, "six");

    assert_eq!(store.add_asset(&guid(1), &one).unwrap(), "clip.mp4");
    assert_eq!(store.add_asset(&guid(1), &two).unwrap(), "clip (2).mp4");
    assert_eq!(store.add_asset(&guid(1), &three).unwrap(), "clip (3).mp4");
    assert_eq!(store.add_asset(&guid(1), &two).unwrap(), "clip (2).mp4");
    assert_eq!(read(store.dir().assets(&guid(1)).join("clip.mp4")), b"one");
}

#[test]
fn a_name_windows_cannot_hold_is_refused() {
    let (_folder, store) = store();
    let pictures = TempDir::new();
    for name in ["CON.png", "a:b.png", "trailing.", "com1"] {
        let path = pictures.join(name);
        put(&path, "x");
        let refused = store.add_asset(&guid(1), &path);
        assert!(matches!(refused, Err(StoreError::UnsafeName(_))), "{name}");
    }
    assert!(!store.dir().assets(&guid(1)).exists());
}

#[test]
fn the_assets_of_a_profile_are_copied_to_another() {
    let (_folder, store) = store();
    let from = store.dir().assets(&guid(1));
    put(from.join("a.png"), "a");
    put(from.join("b.mp4"), "b");

    assert_eq!(store.copy_assets(&guid(1), &guid(2)).unwrap(), 2);
    assert_eq!(store.copy_assets(&guid(3), &guid(4)).unwrap(), 0);

    let to = store.dir().assets(&guid(2));
    assert_eq!(names(&to), ["a.png", "b.mp4"]);
    assert_eq!(read(to.join("b.mp4")), b"b");
    assert_eq!(names(&from), ["a.png", "b.mp4"]);
    assert!(!store.dir().assets(&guid(4)).exists());
}

#[test]
fn new_identifiers_are_random_version_4_ones() {
    let (one, two) = (new_guid().unwrap(), new_guid().unwrap());
    assert_ne!(one, two);
    let text = one.to_string();
    assert_eq!(&text[14..15], "4");
    assert!("89ab".contains(&text[19..20]));
}
