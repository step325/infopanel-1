//! Images nobody mentions are moved away; in doubt they stay.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{guid, profiles, put, store};
use ip_model::{
    DisplayItem, DisplayItems, GaugeImage, GaugeItem, GroupItem, ImageItem, ImageType,
    write_display_items,
};
use ip_store::{Prune, PruneReport, Store};

fn image(file: &str) -> ImageItem {
    let mut item = ImageItem::default();
    item.image.file_path = Some(file.to_owned());
    item.image.relative_path = true;
    item
}

fn items(items: Vec<DisplayItem>) -> DisplayItems {
    DisplayItems {
        items,
        ..DisplayItems::default()
    }
}

/// Saves profile 1 with these items and these asset files, then prunes.
fn pruned(store: &Store, list: &DisplayItems, assets: &[&str]) -> PruneReport {
    store.save_profiles(&profiles(&[1])).unwrap();
    store.save_items(&guid(1), list).unwrap();
    for name in assets {
        put(store.dir().assets(&guid(1)).join(name), "asset");
    }
    prune(store)
}

fn prune(store: &Store) -> PruneReport {
    let Prune::Done(report) = store.prune().unwrap() else {
        panic!("skipped");
    };
    report
}

fn has(store: &Store, name: &str) -> bool {
    store.dir().assets(&guid(1)).join(name).exists()
}

#[test]
fn what_images_gauges_and_groups_show_is_kept() {
    let (_folder, store) = store();
    let gauge = GaugeItem {
        images: vec![GaugeImage::Image(image("frame.png"))],
        ..GaugeItem::default()
    };
    let group = GroupItem {
        items: vec![DisplayItem::Image(image("deep & <co>.png"))],
        ..GroupItem::default()
    };
    // Shown by address now, but the file is still its own.
    let mut address = image("previous.png");
    address.image.image_type = ImageType::Url;
    let list = items(vec![
        DisplayItem::Image(image("Logo.PNG")),
        DisplayItem::Gauge(gauge),
        DisplayItem::Group(group),
        DisplayItem::Image(address),
    ]);
    let kept = ["logo.png", "frame.png", "deep & <co>.png", "previous.png"];
    let assets = [&kept[..], &["rame.png", "unused.png"]].concat();

    let report = pruned(&store, &list, &assets);

    assert_eq!(report.moved.len(), 2);
    assert!(kept.iter().all(|name| has(&store, name)));
    assert!(!has(&store, "rame.png") && !has(&store, "unused.png"));
}

#[test]
fn what_an_item_of_an_unknown_type_mentions_is_kept() {
    let (_folder, store) = store();
    let xml = r#"<?xml version="1.0" encoding="utf-8"?><ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><DisplayItem xsi:type="FutureDisplayItem"><Source>C:\data\assets\x\future.bin</Source></DisplayItem></ArrayOfDisplayItem>"#;
    let list = ip_model::read_display_items(xml.as_bytes()).unwrap();
    pruned(&store, &list, &["future.bin"]);
    assert!(has(&store, "future.bin"));
}

/// The previous version and the copy of the editor can be brought back.
#[test]
fn what_the_backup_and_the_autosave_mention_is_kept() {
    let (_folder, store) = store();
    store
        .save_items(
            &guid(1),
            &items(vec![DisplayItem::Image(image("before.png"))]),
        )
        .unwrap();
    let autosave = write_display_items(&items(vec![DisplayItem::Image(image("unsaved.png"))]));
    put(store.dir().autosave_items(&guid(1)), autosave);
    let list = items(vec![DisplayItem::Image(image("now.png"))]);
    let report = pruned(&store, &list, &["before.png", "unsaved.png", "now.png"]);
    assert!(report.moved.is_empty());
}

#[test]
fn assets_stay_when_the_items_cannot_be_relied_on() {
    let (_folder, store) = store();
    let path = store.dir().items(&guid(1));
    store.save_profiles(&profiles(&[1])).unwrap();
    put(store.dir().assets(&guid(1)).join("logo.png"), "asset");
    // No items file, then an unreadable one, then one set aside and replaced.
    assert_eq!(prune(&store).assets_kept, [guid(1)]);
    put(&path, "broken");
    assert_eq!(prune(&store).assets_kept, [guid(1)]);
    store.load_items(&guid(1)).unwrap();
    store.save_items(&guid(1), &items(Vec::new())).unwrap();
    assert_eq!(prune(&store).assets_kept, [guid(1)]);
    assert!(has(&store, "logo.png"));
}

#[test]
fn assets_stay_when_the_autosave_cannot_be_read() {
    let (_folder, store) = store();
    put(store.dir().autosave_items(&guid(1)), "broken");
    let report = pruned(&store, &items(Vec::new()), &["logo.png"]);
    assert_eq!(report.assets_kept, [guid(1)]);
    assert!(has(&store, "logo.png"));
}
