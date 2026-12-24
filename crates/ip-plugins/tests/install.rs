//! Installing, updating and removing on disk. The original overwrites in place
//! (`PluginMonitor.cs:106-248`); staging, swapping and keeping the user's files are ours.

#![allow(clippy::unwrap_used, clippy::panic)]

mod files_common;

use std::io::Cursor;

use files_common::{TempDir, data, zip_of};
use ip_plugins::{InstallError, OpenedArchive, install_archive, install_pending_zips, install_zip};

const DLL: &str = "InfoPanel.A/InfoPanel.A.dll";

#[test]
fn archives_of_dotnet_are_extracted_with_their_folders() {
    for (file, fallback) in [
        ("dotnet-structured.zip", None),
        ("dotnet-flat.zip", Some("InfoPanel.Demo")),
    ] {
        let root = TempDir::new();
        let external = root.path().join("plugins");
        let zip = Cursor::new(data(file));
        let done = install_archive(&external, zip, fallback).unwrap();
        assert_eq!(done.folder, external.join("InfoPanel.Demo"));
        assert!(!done.replaced);
        assert_eq!(
            root.read("plugins/InfoPanel.Demo/runtimes/native.dll"),
            "native"
        );
        assert_eq!(
            root.read("plugins/InfoPanel.Demo/InfoPanel.Demo.dll").len(),
            4000
        );
        assert_eq!(root.names("plugins"), ["InfoPanel.Demo"]);
    }
}

/// A plugin installed, with what the user and the catalogue added to it.
fn used_plugin() -> TempDir {
    let root = TempDir::new();
    for (file, content) in [
        ("InfoPanel.A.dll", "old"),
        ("Gone.dll", "old library"),
        ("InfoPanel.A.deps.json", "old"),
        ("PluginInfo.ini", "old"),
        ("InfoPanel.A.dll.ini", "my key"),
        // Configurations of the catalogue also go by other names.
        ("config.ini", "my channel"),
        ("state/cache.json", "mine"),
        (".hub", "owner/InfoPanel.A"),
    ] {
        root.write(&format!("plugins/InfoPanel.A/{file}"), content);
    }
    root
}

/// The update of [`used_plugin`] to a version that ships defaults of its own.
fn update(root: &TempDir) {
    let zip = zip_of(&[
        (DLL, "new"),
        ("InfoPanel.A/InfoPanel.A.dll.ini", "default key"),
        ("InfoPanel.A/config.ini", "default channel"),
        ("InfoPanel.A/PluginInfo.ini", "new"),
        ("InfoPanel.A/icon.png", "png"),
    ]);
    let done = install_archive(&root.path().join("plugins"), zip, None).unwrap();
    assert!(done.replaced);
}

#[test]
fn an_update_drops_old_program_files_and_keeps_those_of_the_user() {
    let root = used_plugin();
    update(&root);
    assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "new");
    // A plugin ships a default configuration: the original overwrites the user's with it.
    assert_eq!(
        root.read("plugins/InfoPanel.A/InfoPanel.A.dll.ini"),
        "my key"
    );
    assert_eq!(root.read("plugins/InfoPanel.A/config.ini"), "my channel");
    // The new default is left beside it; the manifest is not a configuration.
    let fresh = root.read("plugins/InfoPanel.A/config.ini.new");
    assert_eq!(fresh, "default channel");
    assert_eq!(root.read("plugins/InfoPanel.A/PluginInfo.ini"), "new");
    assert_eq!(root.read("plugins/InfoPanel.A/state/cache.json"), "mine");
    let kept = [
        ".hub",
        "InfoPanel.A.dll",
        "InfoPanel.A.dll.ini",
        "InfoPanel.A.dll.ini.new",
        "PluginInfo.ini",
        "config.ini",
        "config.ini.new",
        "icon.png",
        "state",
    ];
    assert_eq!(root.names("plugins/InfoPanel.A"), kept);
    assert_eq!(root.names("plugins"), ["InfoPanel.A"]);
}

#[test]
fn the_default_set_aside_by_an_update_does_not_come_back_over_the_new_one() {
    let root = used_plugin();
    update(&root);
    let zip = zip_of(&[(DLL, "new"), ("InfoPanel.A/config.ini", "newer default")]);
    install_archive(&root.path().join("plugins"), zip, None).unwrap();
    assert_eq!(root.read("plugins/InfoPanel.A/config.ini"), "my channel");
    let fresh = root.read("plugins/InfoPanel.A/config.ini.new");
    assert_eq!(fresh, "newer default");
}

#[test]
fn only_the_ini_files_of_the_plugin_folder_itself_are_taken_for_configurations() {
    let root = TempDir::new();
    for (file, content) in [
        ("InfoPanel.A.dll", "old"),
        ("lang/it.ini", "v1 strings"),
        ("lang/mine.ini", "added by the user"),
    ] {
        root.write(&format!("plugins/InfoPanel.A/{file}"), content);
    }
    // Translations, themes and tables are of the version.
    let zip = zip_of(&[(DLL, "new"), ("InfoPanel.A/lang/it.ini", "v2 strings")]);
    install_archive(&root.path().join("plugins"), zip, None).unwrap();
    assert_eq!(root.read("plugins/InfoPanel.A/lang/it.ini"), "v2 strings");
    let names = root.names("plugins/InfoPanel.A/lang");
    assert_eq!(names, ["it.ini", "mine.ini"]);
}

#[test]
fn an_update_keeps_the_case_of_the_folder_so_that_its_saved_path_does_not_change() {
    let root = TempDir::new();
    root.write("plugins/InfoPanel.Abc/InfoPanel.Abc.dll", "old");
    let zip = zip_of(&[("InfoPanel.ABC/InfoPanel.ABC.dll", "new")]);
    let done = install_archive(&root.path().join("plugins"), zip, None).unwrap();
    assert_eq!(done.folder_name, "InfoPanel.Abc");
    assert_eq!(root.names("plugins"), ["InfoPanel.Abc"]);
}

#[test]
fn a_refused_or_failed_archive_leaves_the_installed_plugin_as_it_was() {
    let root = TempDir::new();
    root.write("plugins/InfoPanel.A/InfoPanel.A.dll", "old");
    let external = root.path().join("plugins");
    // The second is accepted by name and fails while being written: a file and a folder.
    for entries in [
        [(DLL, "new"), ("../escaped", "x")],
        [(DLL, "new"), ("InfoPanel.A/InfoPanel.A.dll/inner", "x")],
    ] {
        assert!(install_archive(&external, zip_of(&entries), None).is_err());
        assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "old");
        assert_eq!(root.names("plugins"), ["InfoPanel.A"]);
    }
    assert!(!root.path().join("escaped").exists());
    // Judged under another name than the one it installs: nothing is written.
    let opened = OpenedArchive::new(zip_of(&[(DLL, "new")]), None).unwrap();
    assert_eq!(opened.folder_name(), "InfoPanel.A");
    let refused = opened.install(&external, &["InfoPanel.B"]);
    let other = matches!(refused, Err(InstallError::OtherFolder(_)));
    assert!(other, "{refused:?}");
    assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "old");
    assert_eq!(root.names("plugins"), ["InfoPanel.A"]);
}

#[test]
fn a_zip_chosen_by_hand_names_a_flat_plugin_and_is_not_deleted() {
    let root = TempDir::new();
    let zip = root.path().join("downloads/InfoPanel.A.zip");
    std::fs::create_dir_all(zip.parent().unwrap()).unwrap();
    std::fs::write(&zip, zip_of(&[("InfoPanel.A.dll", "a")]).into_inner()).unwrap();
    let done = install_zip(&root.path().join("plugins"), &zip).unwrap();
    assert_eq!(done.folder_name, "InfoPanel.A");
    assert!(zip.exists());
}

#[test]
fn each_archive_left_in_the_folder_is_installed_on_its_own() {
    let root = TempDir::new();
    root.write("plugins/InfoPanel.Bad.zip", "not a zip");
    root.write("plugins/notes.zip", "left alone");
    let good = zip_of(&[(DLL, "a")]).into_inner();
    std::fs::write(root.path().join("plugins/InfoPanel.Good.zip"), good).unwrap();
    let results = install_pending_zips(&root.path().join("plugins"));
    assert_eq!(results.len(), 2);
    // The original stops at the broken one and extracts nothing after it.
    assert!(results[0].1.is_err());
    assert!(results[1].1.is_ok());
    let left = ["InfoPanel.A", "InfoPanel.Bad.zip", "notes.zip"];
    assert_eq!(root.names("plugins"), left);
}
