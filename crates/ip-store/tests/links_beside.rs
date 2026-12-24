//! The file the program writes beside its data folder, such as the number of its process:
//! written and removed only while the folder leads where it was judged to. Observed with
//! symbolic links on Linux; junctions of Windows are inferred.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use common::{TempDir, put, read};
use ip_store::{DataDir, StoreError};
use links::{SECRET, Scene, link};

/// Nearest: `a_data_folder_is_taken_only_where_it_was_judged_to_lead` of `strict.rs`,
/// which judges at the start. Here the folder above is swapped afterwards.
#[test]
fn nothing_beside_the_data_folder_changes_once_a_folder_above_it_is_a_link() {
    let root = TempDir::new();
    std::fs::create_dir_all(root.join("user/evil/data")).unwrap();
    std::fs::create_dir_all(root.join("elsewhere/data")).unwrap();
    put(root.join("elsewhere/data.pid"), SECRET);
    let data = DataDir::strict(root.join("user/evil/data"));
    std::fs::rename(root.join("user/evil"), root.join("user/old")).unwrap();
    link(root.join("elsewhere"), root.join("user/evil"));
    for refused in [data.write_beside("pid", b"1"), data.remove_beside("pid")] {
        assert!(
            matches!(refused, Err(StoreError::LinkInTheWay(_))),
            "{refused:?}"
        );
        assert_eq!(read(root.join("elsewhere/data.pid")), SECRET);
    }
}

#[test]
fn a_file_beside_the_data_folder_is_removed_and_nothing_else_of_that_name() {
    let scene = Scene::new();
    let data = scene.store.dir();
    let beside = scene.root.join("data.pid");
    data.write_beside("pid", b"7").unwrap();
    data.remove_beside("pid").unwrap();
    assert!(!beside.exists());
    // One that is not there is removed already.
    data.remove_beside("pid").unwrap();
    // A link at the name stays, and so does what it names.
    link(scene.outside.join("secret.png"), &beside);
    data.remove_beside("pid").unwrap();
    assert!(beside.is_symlink());
    scene.untouched();
}
