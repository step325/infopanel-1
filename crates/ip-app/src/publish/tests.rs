//! The publisher alone: the nearest test, `run.rs`, sees the frames of a window and not
//! what was published.
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;

use ip_editor::EditSession;
use ip_model::{DisplayItem, DisplayItems, Guid, ImageItem, Profile};
use ip_store::{DataDir, Store};

use super::Publisher;
use crate::logging::Log;
use crate::startup::Mode;

fn picture(name: &str) -> DisplayItem {
    let mut item = ImageItem::default();
    item.image.file_path = Some(name.to_owned());
    item.image.relative_path = true;
    DisplayItem::Image(item)
}

/// A saved profile with one picture, in a data folder of its own.
fn saved(folder: &Path) -> (Store, Profile) {
    drop(std::fs::remove_dir_all(folder));
    let store = Store::new(DataDir::new(folder));
    let profile = Profile {
        guid: Guid::from_bytes([3; 16]),
        ..Profile::default()
    };
    let list = DisplayItems {
        items: vec![picture("a.png")],
        ..DisplayItems::default()
    };
    store.save_items(&profile.guid, &list).unwrap();
    (store, profile)
}

#[test]
fn a_session_is_published_without_the_file_and_a_new_picture_is_read_again() {
    let folder = std::env::temp_dir().join(format!("ip-app-publish-{}", std::process::id()));
    let (store, profile) = saved(&folder);
    let assets = folder.join("assets");
    let mut publisher = Publisher::new(assets.clone(), Log::silent());
    let published = |publisher: &Publisher| publisher.scenes.get(profile.guid).unwrap();

    assert!(
        publisher
            .publish(&store, None, &profile, Mode::Tool)
            .is_empty()
    );
    let first = published(&publisher);
    assert_eq!(first.items.len(), 1);
    // Nothing changed: the scene stays the one it was.
    publisher.publish(&store, None, &profile, Mode::Tool);
    assert!(Arc::ptr_eq(&first, &published(&publisher)));

    // The editor's list, with a second picture, and no file read: it still holds one.
    let edited = DisplayItems {
        items: vec![picture("a.png"), picture("b.png")],
        ..DisplayItems::default()
    };
    let session = EditSession::new(profile.clone(), edited);
    let stale = publisher.publish(&store, Some(&session), &profile, Mode::Tool);
    assert_eq!(published(&publisher).items.len(), 2);
    let expected = assets.join(profile.guid.to_string()).join("b.png");
    assert_eq!(stale, [expected.to_string_lossy().into_owned()]);

    // A change of the profile alone makes nothing stale.
    let wider = Profile {
        width: 77,
        ..profile.clone()
    };
    assert!(
        publisher
            .publish(&store, Some(&session), &wider, Mode::Tool)
            .is_empty()
    );
    assert_eq!(published(&publisher).profile.width, 77);
    publisher.retain(&Default::default());
    assert!(publisher.scenes.get(profile.guid).is_none());
    drop(std::fs::remove_dir_all(&folder));
}
