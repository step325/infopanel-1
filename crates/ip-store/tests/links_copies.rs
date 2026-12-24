//! The elevated program follows no link when it copies what a profile or the original
//! names: it can read what the user cannot. Observed with symbolic links on Linux;
//! junctions of Windows are inferred.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use common::{TempDir, guid, names, put, read, snapshot};
use ip_store::{DataDir, FirstRun, Store, first_run};
use links::{Scene, link};

/// A folder of the C# program in which links lead to what the user cannot read.
fn original(scene: &Scene) -> std::path::PathBuf {
    let original = scene.root.join("InfoPanel");
    put(original.join("settings.xml"), "settings");
    link(
        scene.outside.join("secret.png"),
        original.join("profiles.xml.bak"),
    );
    link(&scene.outside, original.join("assets/a"));
    link(scene.outside.join("gone"), original.join("plugins"));
    original
}

#[test]
fn the_first_copy_skips_and_counts_the_links_of_the_original() {
    let scene = Scene::new();
    let original = original(&scene);
    let data = DataDir::strict(scene.root.join("new"));
    let done = first_run(&data, &original).unwrap();
    let wanted = FirstRun::CopiedInPart {
        files: 1,
        skipped: 3,
    };
    assert_eq!(done, wanted);
    assert_eq!(names(data.root()), ["assets/", "settings.xml"]);
}

#[test]
fn a_data_folder_or_a_staging_folder_that_is_a_link_is_refused() {
    let scene = Scene::new();
    let original = scene.root.join("InfoPanel");
    put(original.join("settings.xml"), "settings");
    for (data, linked) in [
        ("one", "one"),
        ("two", "two.first-run"),
        ("three/", "three"),
    ] {
        link(&scene.outside, scene.root.join(linked));
        let refused = first_run(&DataDir::strict(scene.root.join(data)), &original);
        let refusal = refused.unwrap_err().to_string();
        assert!(refusal.contains(linked), "{refusal}");
        scene.untouched();
        assert!(scene.root.join(linked).is_symlink(), "{linked} was removed");
    }
}

/// Where the picture of the profile is reached through a link, on the way or at the end.
#[test]
fn the_upgrade_takes_no_picture_through_a_link() {
    let scene = Scene::new();
    let pictures = TempDir::new();
    link(&scene.outside, pictures.join("folder"));
    link(scene.outside.join("secret.png"), pictures.join("file.png"));
    put(pictures.join("own.png"), "own");
    let through = pictures.join("folder/secret.png");
    let last = pictures.join("file.png");

    let done = scene.upgrade(1, &[&through, &last, &pictures.join("own.png")]);

    let done = done.unwrap();
    assert_eq!(done.skipped, 2);
    assert_eq!(done.missing_images, [through.clone(), last]);
    let assets = scene.data(&format!("assets/{}", guid(1)));
    assert_eq!(names(&assets), ["own.png"]);
    let saved = scene.store.load_items(&guid(1)).unwrap().value().unwrap();
    let kept = format!("{:?}", saved.items.first().unwrap());
    assert!(kept.contains(through.to_str().unwrap()), "{kept}");
}

/// A path that depends on where the program was started, or climbs, is refused.
#[test]
fn the_upgrade_takes_only_plain_absolute_paths() {
    let scene = Scene::new();
    let pictures = TempDir::new();
    put(pictures.join("in/own.png"), "own");
    let climbs = pictures.join("in/../in/own.png");
    let done = scene.upgrade(1, &[&climbs]).unwrap();
    assert_eq!((done.skipped, done.missing_images.len()), (1, 1));
    assert!(!scene.data("assets").exists());
}

#[test]
fn without_the_strict_mode_the_upgrade_and_the_first_copy_follow_links() {
    let scene = Scene::new();
    let original = original(&scene);
    let data = DataDir::new(scene.root.join("new"));
    let done = first_run(&data, &original).unwrap();
    assert_eq!(done, FirstRun::Copied { files: 3 });
    assert_eq!(read(data.root().join("assets/a/secret.png")), links::SECRET);

    let store = Store::new(DataDir::new(scene.data("")));
    links::save_images(&store, 1, &[&original.join("assets/a/secret.png")]);
    assert_eq!(links::upgrade(&store).unwrap().skipped, 0);
    let assets = scene.data(&format!("assets/{}", guid(1)));
    assert_eq!(snapshot(&assets).len(), 1);
}

/// Nearest: `no_file_is_added_to_a_linked_assets_folder_of_a_profile`, where the link
/// is where the copy goes; here it is where it comes from, as a duplicate or a paste.
#[test]
fn the_assets_of_a_profile_are_not_read_through_a_link() {
    let scene = Scene::new();
    let linked = format!("assets/{}", guid(1));
    scene.lead_out(&linked);
    scene.refused(scene.store.copy_assets(&guid(1), &guid(2)), &linked);
    let source = scene.data(&linked).join("secret.png");
    scene.refused(scene.store.add_asset(&guid(2), &source), &linked);
    assert!(!scene.data(&format!("assets/{}", guid(2))).exists());
    // One file that is a link, in a folder that is real.
    let file = format!("assets/{}/secret.png", guid(3));
    link(scene.outside.join("secret.png"), scene.data(&file));
    scene.refused(scene.store.copy_assets(&guid(3), &guid(4)), &file);
    let copy = format!("assets/{}/secret.png", guid(4));
    assert!(!scene.data(&copy).exists(), "copied through the link");
}

/// Nearest: `a_link_on_the_way_of_the_upgrade_stops_the_start` of `ip-app`, where only
/// the saving refuses. Here nothing needs saving: the listing itself is refused.
#[test]
fn the_upgrade_does_not_even_list_profiles_that_are_a_link() {
    let scene = Scene::new();
    put(scene.outside.join(format!("{}.xml", guid(1))), "unreadable");
    scene.lead_out("profiles");
    match links::upgrade(&scene.store) {
        Err(ip_store::StoreError::LinkInTheWay(found)) => {
            assert_eq!(found, scene.data("profiles"));
        }
        other => panic!("{other:?}"),
    }
}
