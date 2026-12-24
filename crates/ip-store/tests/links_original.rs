//! The first copy of the elevated program when the folder of the C# program is, or holds
//! its settings and profiles as, a link: refused, and still to come. Observed with
//! symbolic links on Linux; junctions of Windows are inferred.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use common::{guid, put};
use ip_store::{DataDir, FirstRun, StoreError, first_run};
use links::{Scene, link};

/// The refusal of `first_run` for what is at `at` in the folder of the C# program: it
/// says which, what to do, and leaves the first copy to come.
fn refused_original(scene: &Scene, original: &std::path::Path, at: &std::path::Path) {
    let data = DataDir::strict(scene.root.join("new"));
    for start in 1..=2 {
        let refused = first_run(&data, original).unwrap_err();
        let said = refused.to_string();
        let StoreError::LinkInTheOriginal { link, data: own } = refused else {
            panic!("start {start}: {said}");
        };
        assert_eq!((link.as_path(), own.as_path()), (at, data.root()));
        assert!(said.contains("pictures"), "{said}");
        for path in [at, data.root()] {
            assert!(said.contains(path.to_str().unwrap()), "{said}");
        }
        assert!(
            !data.root().exists(),
            "start {start}: the first copy is used up"
        );
        assert!(
            !scene.root.join("new.first-run").exists(),
            "half a copy is left"
        );
    }
    scene.untouched();
}

/// A junction to another disk, also one that is not plugged in: the user would find an
/// empty program in the place of their profiles.
#[test]
fn an_original_that_is_a_link_refuses_and_leaves_the_first_copy_to_come() {
    for to in ["outside", "gone"] {
        let scene = Scene::new();
        let linked = scene.root.join("InfoPanel");
        link(scene.root.join(to), &linked);
        refused_original(&scene, &linked, &linked);
    }
}

#[test]
fn a_link_in_the_place_of_the_settings_or_the_profiles_refuses_the_copy() {
    let items = format!("profiles/{}.xml", guid(1));
    for path in ["settings.xml", "Profiles.xml", "profiles", items.as_str()] {
        let scene = Scene::new();
        let original = scene.root.join("InfoPanel");
        put(original.join("assets/a.png"), "a");
        let linked = original.join(path);
        link(scene.outside.join("secret.png"), &linked);
        refused_original(&scene, &original, &linked);
    }
}

/// Without a way out the user has only to make the folder: the choice to start anew.
#[test]
fn a_data_folder_made_by_the_user_starts_without_the_old_data() {
    let scene = Scene::new();
    let linked = scene.root.join("InfoPanel");
    link(&scene.outside, &linked);
    let data = DataDir::strict(scene.root.join("new"));
    std::fs::create_dir(data.root()).unwrap();
    assert_eq!(first_run(&data, &linked).unwrap(), FirstRun::Existing);
}

/// What cannot be looked at is a refusal, not the absence of an original.
#[test]
fn an_original_that_cannot_be_looked_at_refuses() {
    use std::os::unix::fs::PermissionsExt;

    let scene = Scene::new();
    let locked = scene.root.join("locked");
    let original = locked.join("InfoPanel");
    put(original.join("settings.xml"), "settings");
    let mode = |mode| std::fs::set_permissions(&locked, PermissionsExt::from_mode(mode));
    mode(0o000).unwrap();
    let data = DataDir::strict(scene.root.join("new"));
    let done = first_run(&data, &original);
    mode(0o755).unwrap();
    assert!(done.is_err(), "{done:?}");
    assert!(!data.root().exists());
}

/// The copy would be made once and without the pictures, with nobody told.
#[test]
fn a_linked_folder_of_pictures_refuses_the_copy() {
    let profile = format!("assets/{}", guid(1));
    for path in ["Assets", profile.as_str()] {
        let scene = Scene::new();
        let original = scene.root.join("InfoPanel");
        put(original.join("settings.xml"), "settings");
        let linked = original.join(path);
        link(&scene.outside, &linked);
        refused_original(&scene, &original, &linked);
    }
}
