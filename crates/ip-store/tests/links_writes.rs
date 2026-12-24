//! The elevated program never writes through a link: the ways a review found to have it
//! copy a file of the user into a folder of administrators, and every other write.
//! Observed with symbolic links on Linux; junctions of Windows are inferred.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use common::{TempDir, guid, model_data, names, profile, profiles, put, read, zip_of};
use ip_store::{DataDir, Store};
use links::{SECRET, Scene, link, save_images};

/// A picture the user can name in a profile.
fn picture() -> (TempDir, std::path::PathBuf) {
    let folder = TempDir::new();
    let path = folder.join("logo.png");
    put(&path, "logo");
    (folder, path)
}

#[test]
fn the_upgrade_does_not_copy_into_a_linked_assets_folder_of_a_profile() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    let linked = format!("assets/{}", guid(1));
    scene.lead_out(&linked);
    scene.refused(scene.upgrade(1, &[&logo]), &linked);
}

#[test]
fn no_file_is_added_to_a_linked_assets_folder_of_a_profile() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    let linked = format!("assets/{}", guid(2));
    scene.lead_out(&linked);
    scene.refused(scene.store.add_asset(&guid(2), &logo), &linked);
    put(scene.data(&format!("assets/{}/a.png", guid(1))), "a");
    scene.refused(scene.store.copy_assets(&guid(1), &guid(2)), &linked);
}

#[test]
fn a_linked_assets_folder_refuses_every_way_in() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    scene.lead_out("assets");
    scene.refused(scene.store.add_asset(&guid(1), &logo), "assets");
    scene.refused(scene.upgrade(1, &[&logo]), "assets");

    let archives = TempDir::new();
    let archive = archives.join("a.infopanel");
    let document = ip_model::write_profile(&profile(1), &Default::default());
    let items = model_data("oracle/every_type.xml");
    let entries: [(&str, &[u8]); 3] = [
        ("Profile.xml", &document),
        ("DisplayItems.xml", &items),
        ("assets/a.png", b"a"),
    ];
    zip_of(&archive, &entries);
    scene.refused(scene.store.import(&archive), "assets");
}

#[test]
fn nothing_is_saved_into_a_linked_profiles_folder() {
    let scene = Scene::new();
    scene.lead_out("profiles");
    let items = Default::default();
    scene.refused(scene.store.save_items(&guid(1), &items), "profiles");
    scene.lead_out("autosave");
    scene.refused(scene.store.save_autosave(&guid(1), &items), "autosave");
}

#[test]
fn a_linked_data_folder_refuses_every_save() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    let linked = scene.root.join("linked");
    link(&scene.outside, &linked);
    // A separator at the end would have the link followed.
    for written in [linked.clone(), linked.join("")] {
        let store = Store::new(DataDir::strict(written));
        let refusals = [
            store.save_settings(&Default::default()).unwrap_err(),
            store.save_profiles(&profiles(&[1])).unwrap_err(),
            store.save_items(&guid(1), &Default::default()).unwrap_err(),
            store.add_asset(&guid(1), &logo).unwrap_err(),
        ];
        for refusal in refusals {
            let text = refusal.to_string();
            assert!(text.contains("linked") && text.contains("link"), "{text}");
        }
        scene.untouched();
    }
}

#[test]
fn a_file_that_is_a_link_is_not_written_nor_backed_up() {
    let scene = Scene::new();
    link(scene.outside.join("secret.png"), scene.data("settings.xml"));
    let saved = scene.store.save_settings(&Default::default());
    scene.refused(saved, "settings.xml");
    assert!(!scene.data("settings.xml.bak").exists());

    let name = format!("assets/{}/logo.png", guid(1));
    link(scene.outside.join("secret.png"), scene.data(&name));
    let (_folder, logo) = picture();
    scene.refused(scene.store.add_asset(&guid(1), &logo), &name);

    link(scene.outside.join("secret.png"), scene.data("plugins.bin"));
    scene.refused(scene.store.save_plugin_states(b"off"), "plugins.bin");
    std::fs::remove_file(scene.data("plugins.bin")).unwrap();
    scene.store.save_plugin_states(b"off").unwrap();
    assert_eq!(read(scene.data("plugins.bin")), b"off");
}

#[test]
fn a_dangling_link_is_not_written_through() {
    let scene = Scene::new();
    link(
        scene.outside.join("new.xml"),
        scene.data("settings.xml.bak"),
    );
    put(scene.data("settings.xml"), "<Settings />");
    let saved = scene.store.save_settings(&Default::default());
    scene.refused(saved, "settings.xml.bak");
}

#[test]
fn what_is_loaded_is_not_restored_from_nor_moved_through_a_link() {
    let scene = Scene::new();
    link(scene.outside.join("secret.png"), scene.data("settings.xml"));
    scene.refused(scene.store.load_settings(), "settings.xml");

    // A backup that is a link would have the elevated program copy what it points to.
    let document = ip_model::write_profiles(&profiles(&[1]));
    let elsewhere = TempDir::new();
    put(elsewhere.join("list.xml"), &document);
    link(elsewhere.join("list.xml"), scene.data("profiles.xml.bak"));
    scene.refused(scene.store.load_profiles(), "profiles.xml.bak");
    assert!(!scene.data("profiles.xml").exists());
}

/// A hard link is no link to the system: what protects is that a temporary file is
/// always made anew.
#[test]
fn a_file_planted_at_a_temporary_name_is_never_written_into() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    let assets = scene.data(&format!("assets/{}", guid(1)));
    std::fs::create_dir_all(&assets).unwrap();
    let victim = scene.outside.join("secret.png");
    for n in 0..3000 {
        let name = format!("logo.png.{}-{n}.tmp", std::process::id());
        std::fs::hard_link(&victim, assets.join(name)).unwrap();
    }
    assert!(scene.store.add_asset(&guid(1), &logo).is_err());
    assert_eq!(read(&victim), SECRET);
    // The settings, the profiles and the elements are written the same way.
    for n in 0..3000 {
        let name = format!("settings.xml.{}-{n}.tmp", std::process::id());
        std::fs::hard_link(&victim, scene.data(&name)).unwrap();
    }
    assert!(scene.store.save_settings(&Default::default()).is_err());
    assert_eq!(read(&victim), SECRET);
}

#[test]
fn an_archive_is_not_made_of_what_a_link_leads_to() {
    let scene = Scene::new();
    let out = TempDir::new();
    let linked = format!("assets/{}", guid(1));
    scene.lead_out(&linked);
    scene.refused(scene.store.export(&profile(1), out.path()), &linked);
    scene.lead_out("profiles");
    scene.refused(scene.store.export(&profile(2), out.path()), "profiles");
    assert!(names(out.path()).is_empty(), "no archive, whole or half");
}

/// Linux is not elevated: a linked data folder is the choice of the user.
#[test]
fn without_the_strict_mode_links_are_followed_as_before() {
    let scene = Scene::new();
    let (_folder, logo) = picture();
    let linked = scene.root.join("linked");
    link(&scene.outside, &linked);
    let store = Store::new(DataDir::new(&linked));
    store.save_settings(&Default::default()).unwrap();
    store.add_asset(&guid(1), &logo).unwrap();
    save_images(&store, 1, &[&logo]);
    store.save_autosave(&guid(1), &Default::default()).unwrap();
    assert!(scene.outside.join("settings.xml").is_file());
    let copy = format!("autosave/profiles/{}.xml", guid(1));
    assert!(scene.outside.join(copy).is_file());
}
