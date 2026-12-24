//! The elevated program never moves nor removes through a link. Observed with symbolic
//! links on Linux; junctions of Windows are inferred.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use std::time::Duration;

use common::{guid, names, profiles, put};
use ip_store::{DataDir, Prune, Store, StoreError};
use links::{Scene, link};

/// A scene whose folder outside also holds what a cleaning would take for its own.
fn with_victims(victims: &[&str]) -> (Scene, Vec<String>) {
    let scene = Scene::new();
    for victim in victims {
        put(scene.outside.join(victim), "victim");
    }
    let before = names(&scene.outside);
    (scene, before)
}

#[test]
fn pruning_moves_nothing_out_of_a_linked_folder() {
    let orphan = format!("{}.xml", guid(9));
    let (scene, before) = with_victims(&[&orphan]);
    scene.store.save_profiles(&profiles(&[1])).unwrap();
    scene.lead_out("profiles");
    let done = scene.store.prune().unwrap();
    let Prune::Done(report) = done else {
        panic!("{done:?}");
    };
    assert_eq!(report.failed, [scene.data("profiles").join(orphan)]);
    assert!(report.moved.is_empty());
    assert_eq!(names(&scene.outside), before);
}

#[test]
fn nothing_is_moved_into_a_linked_trash() {
    let scene = Scene::new();
    put(scene.data("profiles.xml.corrupt-1"), "damaged");
    scene.lead_out("trash");
    let report = scene.store.dismiss_damaged_list().unwrap();
    assert_eq!(report.failed, [scene.data("profiles.xml.corrupt-1")]);
    scene.untouched();
}

#[test]
fn a_linked_trash_is_not_emptied() {
    let (scene, before) = with_victims(&["5/old"]);
    scene.lead_out("trash");
    scene.refused_keeping(scene.store.empty_trash(Duration::ZERO), "trash", &before);
}

/// What `remove_dir_all` does with a link inside: it removes the link alone.
#[test]
fn emptying_the_trash_does_not_enter_a_link() {
    let scene = Scene::new();
    link(&scene.outside, scene.data("trash/5/assets"));
    assert_eq!(scene.store.empty_trash(Duration::ZERO).unwrap(), 1);
    scene.untouched();
}

#[test]
fn leftovers_are_not_removed_through_a_link() {
    let (scene, before) = with_victims(&["a.png.999-2.tmp"]);
    let linked = format!("assets/{}", guid(1));
    scene.lead_out(&linked);
    scene.refused_keeping(scene.store.remove_leftovers(), &linked, &before);
}

#[test]
fn automatic_copies_are_not_removed_through_a_link() {
    let copy = format!("profiles/{}.xml", guid(1));
    let damaged = format!("{copy}.corrupt-5");
    let (scene, before) = with_victims(&[&copy, &damaged]);
    scene.lead_out("autosave");
    let store = &scene.store;
    scene.refused_keeping(store.remove_autosaves(&guid(1)), "autosave", &before);
    let removed = store.remove_damaged_autosaves(&guid(1));
    scene.refused_keeping(removed, "autosave", &before);
}

#[test]
fn automatic_copies_are_removed_with_their_damaged_ones() {
    let scene = Scene::new();
    let copy = format!("autosave/profiles/{}.xml", guid(1));
    for name in [
        copy.clone(),
        format!("{copy}.bak"),
        format!("{copy}.corrupt-5"),
    ] {
        put(scene.data(&name), "copy");
    }
    scene.store.remove_autosaves(&guid(1)).unwrap();
    assert_eq!(
        names(&scene.data("autosave/profiles")),
        Vec::<String>::new()
    );
    scene.store.remove_autosaves(&guid(2)).unwrap();
}

/// A folder above the data folder swapped for a link while the program runs: nothing is
/// written or removed where it now leads. Nearest: `a_linked_data_folder_refuses_every_save`,
/// where the link is the data folder itself and is there from the start.
#[test]
fn a_folder_above_turned_into_a_link_refuses_writes_and_removals() {
    let scene = Scene::new();
    let above = scene.root.join("my");
    let data = above.join("data");
    std::fs::create_dir_all(&data).unwrap();
    let store = Store::new(DataDir::strict(&data));
    store.save_autosave(&guid(1), &Default::default()).unwrap();
    // Where the link leads there is a folder that looks the part.
    let elsewhere = scene.root.join("elsewhere");
    let copy = format!("data/autosave/profiles/{}.xml", guid(1));
    put(elsewhere.join(&copy), "victim");
    let before = names(&elsewhere);
    std::fs::rename(&above, scene.root.join("was")).unwrap();
    link(&elsewhere, &above);
    for refused in [
        store.save_settings(&Default::default()).unwrap_err(),
        store.save_items(&guid(1), &Default::default()).unwrap_err(),
        store.remove_autosaves(&guid(1)).unwrap_err(),
    ] {
        let found = matches!(&refused, StoreError::LinkInTheWay(at) if *at == data);
        assert!(found, "{refused:?}");
    }
    assert_eq!(names(&elsewhere), before);
    // Put back, the program goes on.
    std::fs::remove_file(&above).unwrap();
    std::fs::rename(scene.root.join("was"), &above).unwrap();
    store.save_settings(&Default::default()).unwrap();
}

/// A link that was there at the start is the way the user chose with `--data-dir`.
#[test]
fn a_data_folder_reached_through_a_link_from_the_start_is_written() {
    let scene = Scene::new();
    std::fs::create_dir(scene.root.join("real")).unwrap();
    link(scene.root.join("real"), scene.root.join("alias"));
    let store = Store::new(DataDir::strict(scene.root.join("alias/data")));
    store.save_settings(&Default::default()).unwrap();
    store.save_autosave(&guid(1), &Default::default()).unwrap();
    store.remove_autosaves(&guid(1)).unwrap();
    assert!(scene.root.join("real/data/settings.xml").is_file());
}
