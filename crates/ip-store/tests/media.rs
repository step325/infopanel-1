//! Only images and videos enter the assets of a profile, in both modes.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;

use std::path::Path;

use common::{TempDir, guid, model_data, names, profile, put, store, zip_of};
use ip_model::{DisplayItem, DisplayItems, ImageItem};
use ip_store::{DataDir, FirstRun, MEDIA_EXTENSIONS, StoreError, first_run, fresh_settings};

const ACCEPTED: [&str; 4] = ["foto.PNG", "clip.Mp4", "a.exe.jpg", "picture.jpeg"];
/// Names Windows would take for another file, ending with a dot or a space, among them.
const REFUSED: [&str; 9] = [
    "plugin.dll",
    "ffmpeg.exe",
    "noextension",
    "a.png.exe",
    "png",
    ".png",
    "a.png ",
    "a.dll.",
    "a.bmp",
];

/// A folder holding every name above.
fn pictures() -> TempDir {
    let folder = TempDir::new();
    for name in ACCEPTED.iter().chain(&REFUSED) {
        put(folder.join(name), name);
    }
    folder
}

#[test]
fn the_extensions_are_those_the_interface_offers() {
    let wanted = [
        "jpg", "jpeg", "png", "svg", "gif", "webp", "mp4", "mkv", "webm", "avi", "mov",
    ];
    assert_eq!(MEDIA_EXTENSIONS, wanted);
}

#[test]
fn only_an_image_or_a_video_is_added() {
    let (_folder, store) = store();
    let pictures = pictures();
    for name in REFUSED {
        let refused = store.add_asset(&guid(1), &pictures.join(name));
        // The names Windows cannot hold are refused for that first.
        let expected = matches!(
            refused,
            Err(StoreError::NotAnImage(_) | StoreError::UnsafeName(_))
        );
        assert!(expected, "{name}: {refused:?}");
    }
    assert!(!store.dir().assets(&guid(1)).exists());
    for name in ACCEPTED {
        assert_eq!(
            store.add_asset(&guid(1), &pictures.join(name)).unwrap(),
            name
        );
    }
}

#[test]
fn the_refusal_says_which_files_are_accepted() {
    let (_folder, store) = store();
    let pictures = pictures();
    let refused = store.add_asset(&guid(1), &pictures.join("plugin.dll"));
    let text = refused.unwrap_err().to_string();
    for wanted in ["plugin.dll", "jpg, jpeg, png", "webm, avi, mov"] {
        assert!(text.contains(wanted), "{text}");
    }
}

fn image(path: &Path) -> DisplayItem {
    let mut item = ImageItem::default();
    item.image.file_path = Some(path.to_str().unwrap().to_owned());
    DisplayItem::Image(item)
}

#[test]
fn the_upgrade_skips_and_counts_other_files() {
    let (_folder, store) = store();
    let pictures = pictures();
    let paths = ["plugin.dll", "foto.PNG", "a.png.exe", "gone.png"];
    let list = DisplayItems {
        items: paths.map(|name| image(&pictures.join(name))).to_vec(),
        ..DisplayItems::default()
    };
    store.save_items(&guid(1), &list).unwrap();
    let mut settings = fresh_settings();
    settings.version = 114;

    let done = store.upgrade(&mut settings).unwrap();

    // The file that is not there is missing, not refused.
    assert_eq!(done.skipped, 2);
    let missing = ["plugin.dll", "a.png.exe", "gone.png"];
    assert_eq!(done.missing_images, missing.map(|name| pictures.join(name)));
    assert_eq!(names(&store.dir().assets(&guid(1))), ["foto.PNG"]);
}

#[test]
fn an_archive_brings_in_only_images_and_videos() {
    let (_folder, store) = store();
    let out = TempDir::new();
    let document = ip_model::write_profile(&profile(1), &Default::default());
    let items = model_data("oracle/every_type.xml");
    let documents: [(&str, &[u8]); 2] = [("Profile.xml", &document), ("DisplayItems.xml", &items)];
    let archive = out.join("a.infopanel");
    let mut entries = documents.to_vec();
    entries.extend([
        ("assets/x.dll", &b"x"[..]),
        ("assets/ffmpeg.exe", b"x"),
        ("assets/deep/a.png.exe", b"x"),
        ("assets/foto.PNG", b"x"),
    ]);
    zip_of(&archive, &entries);

    let done = store.import(&archive).unwrap();

    assert_eq!(done.skipped, 3);
    let assets = store.dir().assets(&done.profile.guid);
    assert_eq!(names(&assets), ["foto.PNG"]);

    let mut entries = documents.to_vec();
    entries.push(("assets/x.dll", b"x"));
    zip_of(&archive, &entries);
    let done = store.import(&archive).unwrap();
    assert_eq!(done.skipped, 1);
    assert!(!store.dir().assets(&done.profile.guid).exists());
}

#[test]
fn a_duplicate_takes_only_images_and_videos() {
    let (_folder, store) = store();
    let from = store.dir().assets(&guid(1));
    put(from.join("a.png"), "a");
    put(from.join("x.dll"), "x");
    assert_eq!(store.copy_assets(&guid(1), &guid(2)).unwrap(), 1);
    assert_eq!(names(&store.dir().assets(&guid(2))), ["a.png"]);
}

#[test]
fn the_first_copy_filters_the_assets_alone() {
    let folder = TempDir::new();
    let original = folder.join("InfoPanel");
    for name in [
        "settings.xml",
        "plugins/x.dll",
        "profiles/assets/y.dll",
        "Assets/a/logo.png",
        "Assets/a/x.dll",
        "Assets/a/deep/ffmpeg.exe",
        "Assets/loose.txt",
    ] {
        put(original.join(name), name);
    }
    for (root, strict) in [("one", false), ("two", true)] {
        let data = if strict {
            DataDir::strict(folder.join(root))
        } else {
            DataDir::new(folder.join(root))
        };
        let done = first_run(&data, &original).unwrap();
        let wanted = FirstRun::CopiedInPart {
            files: 4,
            skipped: 3,
        };
        assert_eq!(done, wanted, "{root}");
        let expected = [
            "Assets/",
            "Assets/a/",
            "Assets/a/deep/",
            "Assets/a/logo.png",
            "plugins/",
            "plugins/x.dll",
            "profiles/",
            "profiles/assets/",
            "profiles/assets/y.dll",
            "settings.xml",
        ];
        assert_eq!(names(data.root()), expected);
    }
}
