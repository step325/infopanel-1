//! The elevated program reads nothing of its data folder through a link: what it reads
//! there reaches the user, in the log or saved again. The nearest tests are those of
//! `links_writes.rs`, where the link is met by what writes. Symbolic links of Linux.
#![cfg(unix)]
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

mod common;
#[path = "common/links.rs"]
mod links;

use common::guid;
use links::{Scene, link};

/// `name` in the data folder, leading to a file of others.
fn linked(name: &str) -> Scene {
    let scene = Scene::new();
    link(scene.outside.join("secret.png"), scene.data(name));
    scene
}

#[test]
fn no_document_nor_its_backup_is_loaded_or_looked_at_through_a_link() {
    let items = format!("profiles/{}.xml", guid(1));
    for document in ["settings.xml", "profiles.xml", items.as_str()] {
        // Without the file itself the backup is what is read.
        for name in [document.to_owned(), format!("{document}.bak")] {
            let scene = linked(&name);
            let store = &scene.store;
            match document {
                "settings.xml" => {
                    scene.refused(store.peek_settings(), &name);
                    scene.refused(store.load_settings(), &name);
                }
                "profiles.xml" => {
                    scene.refused(store.peek_profiles(), &name);
                    scene.refused(store.load_profiles(), &name);
                }
                _ => {
                    scene.refused(store.peek_items(&guid(1)), &name);
                    scene.refused(store.load_items(&guid(1)), &name);
                }
            }
        }
    }
}

#[test]
fn the_upgrade_reads_no_items_file_that_is_a_link() {
    let name = format!("profiles/{}.xml", guid(1));
    let scene = linked(&name);
    scene.refused(links::upgrade(&scene.store), &name);
}

#[test]
fn the_pruning_reads_no_list_that_is_a_link() {
    let scene = linked("profiles.xml");
    scene.refused(scene.store.prune(), "profiles.xml");
}

#[test]
fn the_plugins_turned_off_are_not_read_through_a_link() {
    let scene = linked("plugins.bin");
    scene.refused(scene.store.load_plugin_states(), "plugins.bin");
}

/// No file turns nothing off; one that cannot be read is an error and not an empty list,
/// which would then be saved over it.
#[test]
fn a_list_of_plugins_that_is_not_there_is_empty_and_one_not_read_is_an_error() {
    let scene = Scene::new();
    assert!(scene.store.load_plugin_states().unwrap().is_empty());
    std::fs::create_dir(scene.data("plugins.bin")).unwrap();
    assert!(scene.store.load_plugin_states().is_err());
}

#[test]
fn the_end_of_a_file_that_is_a_link_is_not_read() {
    let scene = linked("logs/a.log");
    let path = scene.data("logs/a.log");
    scene.refused(scene.store.dir().read_tail(&path, 100), "logs/a.log");
}
