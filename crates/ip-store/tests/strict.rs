//! The strict mode refuses links, not the ordinary work of the program. Run on every
//! system: the same on Windows, where it has only been seen under Wine.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Duration;

use common::{TempDir, guid, names, profile, profiles, put, read};
use ip_model::{DisplayItem, DisplayItems, ImageItem};
use ip_store::{DataDir, FirstRun, Prune, Store, StoreError, first_run, fresh_settings, leads_to};

#[test]
fn everything_works_in_folders_that_are_real() {
    let folder = TempDir::new();
    let original = folder.join("InfoPanel");
    put(original.join("assets/a/logo.png"), "logo");
    let data = DataDir::strict(folder.join("deep/data"));
    std::fs::create_dir_all(folder.join("deep")).unwrap();
    assert_eq!(
        first_run(&data, &original).unwrap(),
        FirstRun::Copied { files: 1 }
    );
    let store = Store::new(data);
    store.save_settings(&Default::default()).unwrap();
    store.save_profiles(&profiles(&[1])).unwrap();
    store.save_profiles(&profiles(&[1, 2])).unwrap();
    store.save_items(&guid(1), &Default::default()).unwrap();
    store.save_autosave(&guid(1), &Default::default()).unwrap();
    let picture = folder.join("picture.png");
    put(&picture, "picture");
    store.add_asset(&guid(1), &picture).unwrap();
    store.add_asset(&guid(1), &picture).unwrap();
    assert_eq!(store.copy_assets(&guid(1), &guid(2)).unwrap(), 1);
    // A picture named by an absolute path, as version 114 kept them.
    let mut image = ImageItem::default();
    image.image.file_path = Some(picture.to_str().unwrap().to_owned());
    let named = DisplayItems {
        items: vec![DisplayItem::Image(image)],
        ..DisplayItems::default()
    };
    store.save_items(&guid(1), &named).unwrap();
    let mut settings = fresh_settings();
    settings.version = 114;
    let upgraded = store.upgrade(&mut settings).unwrap();
    assert_eq!((upgraded.skipped, upgraded.missing_images.len()), (0, 0));
    let out = TempDir::new();
    let archive = store.export(&profile(1), out.path()).unwrap();
    let imported = store.import(&archive).unwrap();
    assert_eq!(imported.skipped, 0);
    put(store.dir().root().join("settings.xml.999-0.tmp"), "left");
    assert_eq!(store.remove_leftovers().unwrap(), 1);
    put(store.dir().items(&guid(9)), "orphan");
    let Prune::Done(report) = store.prune().unwrap() else {
        panic!("skipped");
    };
    assert!(report.failed.is_empty());
    assert!(!report.moved.is_empty());
    std::thread::sleep(Duration::from_millis(1100));
    assert_eq!(store.empty_trash(Duration::ZERO).unwrap(), 1);
    store.remove_autosaves(&guid(1)).unwrap();
}

#[test]
fn a_data_folder_not_made_yet_is_made_one_level_at_a_time() {
    let folder = TempDir::new();
    let store = Store::new(DataDir::strict(folder.join("a/b/data")));
    store.save_items(&guid(1), &Default::default()).unwrap();
    assert!(store.dir().items(&guid(1)).is_file());
}

/// What the writers outside this crate, such as the log, are given.
#[test]
fn the_check_is_offered_to_who_writes_beside_the_store() {
    let folder = TempDir::new();
    let data = DataDir::strict(folder.join("data"));
    let log = data.root().join("logs/today.log");
    data.check_no_link(&log).unwrap();
    assert!(!data.root().exists(), "a check makes nothing");
    data.prepare_write(&log).unwrap();
    assert_eq!(names(data.root()), ["logs/"]);
    put(&log, "one");
    data.prepare_write(&log).unwrap();
    assert_eq!(read(&log), b"one");
    // Nothing outside the data folder is vouched for.
    for outside in [
        folder.join("elsewhere.log"),
        data.root().join("logs/../../elsewhere.log"),
    ] {
        for refused in [data.prepare_write(&outside), data.check_no_link(&outside)] {
            assert!(matches!(refused, Err(StoreError::LinkInTheWay(_))));
        }
    }
}

#[test]
fn a_file_where_a_folder_goes_is_refused() {
    let folder = TempDir::new();
    let data = DataDir::strict(folder.join("data"));
    put(data.root().join("profiles"), "a file");
    let store = Store::new(data);
    let refused = store.save_items(&guid(1), &Default::default());
    assert!(matches!(refused, Err(StoreError::LinkInTheWay(_))));
}

/// The destination judged at the start is the one kept: not asked again to the disk.
#[cfg(unix)]
#[test]
fn a_data_folder_is_taken_only_where_it_was_judged_to_lead() {
    let folder = TempDir::new();
    let root = folder.join("user/evil/data");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(folder.join("elsewhere/data")).unwrap();
    let judged = leads_to(&root);
    assert!(DataDir::strict_at(&root, &judged).unwrap().is_strict());
    std::fs::rename(folder.join("user/evil"), folder.join("user/old")).unwrap();
    std::os::unix::fs::symlink(folder.join("elsewhere"), folder.join("user/evil")).unwrap();
    match DataDir::strict_at(&root, &judged) {
        Err(StoreError::LinkInTheWay(found)) => assert_eq!(found, root),
        other => panic!("{other:?}"),
    }
}

/// A disk taken away is not a link to remove, and may come back.
#[cfg(unix)]
#[test]
fn a_data_folder_that_cannot_be_reached_is_an_error_of_the_system() {
    let folder = TempDir::new();
    std::fs::create_dir(folder.join("disk")).unwrap();
    std::os::unix::fs::symlink(folder.join("disk"), folder.join("mount")).unwrap();
    let data = DataDir::strict(folder.join("mount/data"));
    let log = data.root().join("today.log");
    data.prepare_write(&log).unwrap();
    std::fs::rename(folder.join("disk"), folder.join("unplugged")).unwrap();
    for refused in [data.prepare_write(&log), data.check_no_link(&log)] {
        assert!(matches!(refused, Err(StoreError::Io { .. })), "{refused:?}");
    }
    assert!(!folder.join("disk").exists(), "made again where it was");
    std::fs::rename(folder.join("unplugged"), folder.join("disk")).unwrap();
    data.prepare_write(&log).unwrap();
}

/// Where a link to nowhere leads is written as before it was there: it must not pass for
/// the folder that was judged. As a junction to a volume with no letter on Windows.
#[cfg(unix)]
#[test]
fn a_folder_above_swapped_for_a_link_to_nowhere_is_refused() {
    let folder = TempDir::new();
    let root = folder.join("user/evil/data");
    std::fs::create_dir_all(&root).unwrap();
    let judged = leads_to(&root);
    let data = DataDir::strict(&root);
    std::fs::rename(folder.join("user/evil"), folder.join("user/old")).unwrap();
    std::os::unix::fs::symlink(folder.join("gone"), folder.join("user/evil")).unwrap();
    let log = root.join("today.log");
    for refused in [
        DataDir::strict_at(&root, &judged).map(drop),
        data.check_no_link(&log),
        data.prepare_write(&log),
    ] {
        assert!(matches!(refused, Err(StoreError::Io { .. })), "{refused:?}");
    }
    assert!(!folder.join("gone").exists());
}
