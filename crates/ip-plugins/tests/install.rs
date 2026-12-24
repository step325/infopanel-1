//! Installing, updating and removing on disk. The original overwrites in place
//! (`PluginMonitor.cs:106-248`); staging, swapping and keeping the user's files are ours.

#![allow(clippy::unwrap_used, clippy::panic)]

mod files_common;

use std::io::Cursor;

use files_common::{TempDir, data, zip_of};
use ip_plugins::{
    InstallError, Origin, PluginFolders, discover_plugins, install_archive, install_pending_zips,
    install_zip, recover_installs, uninstall_plugin,
};

const DLL: &str = "InfoPanel.A/InfoPanel.A.dll";

fn folders(root: &TempDir) -> PluginFolders {
    PluginFolders {
        bundled: root.path().join("app/plugins"),
        external: root.path().join("plugins"),
    }
}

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

#[test]
fn an_update_drops_old_program_files_and_keeps_those_of_the_user() {
    let root = TempDir::new();
    for (file, content) in [
        ("InfoPanel.A.dll", "old"),
        ("Gone.dll", "old library"),
        ("InfoPanel.A.deps.json", "old"),
        ("PluginInfo.ini", "old"),
        ("InfoPanel.A.dll.ini", "my key"),
        ("state/cache.json", "mine"),
        (".hub", "owner/InfoPanel.A"),
    ] {
        root.write(&format!("plugins/InfoPanel.A/{file}"), content);
    }
    let zip = zip_of(&[
        (DLL, "new"),
        ("InfoPanel.A/InfoPanel.A.dll.ini", "default key"),
        ("InfoPanel.A/icon.png", "png"),
    ]);
    let done = install_archive(&root.path().join("plugins"), zip, None).unwrap();
    assert!(done.replaced);
    assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "new");
    // A plugin ships a default configuration: the original overwrites the user's with it.
    assert_eq!(
        root.read("plugins/InfoPanel.A/InfoPanel.A.dll.ini"),
        "my key"
    );
    assert_eq!(root.read("plugins/InfoPanel.A/state/cache.json"), "mine");
    let kept = [
        ".hub",
        "InfoPanel.A.dll",
        "InfoPanel.A.dll.ini",
        "icon.png",
        "state",
    ];
    assert_eq!(root.names("plugins/InfoPanel.A"), kept);
    assert_eq!(root.names("plugins"), ["InfoPanel.A"]);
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

#[test]
fn uninstalling_removes_an_added_plugin_only() {
    let root = TempDir::new();
    root.write("app/plugins/InfoPanel.Extras/InfoPanel.Extras.dll", "");
    root.write("plugins/InfoPanel.A/InfoPanel.A.dll", "");
    let folders = folders(&root);
    for package in discover_plugins(&folders).packages {
        let result = uninstall_plugin(&folders.external, &package);
        match package.origin {
            Origin::Bundled => assert!(matches!(result, Err(InstallError::Bundled))),
            Origin::External => result.unwrap(),
        }
    }
    assert!(root.names("plugins").is_empty());
    assert!(root.path().join("app/plugins/InfoPanel.Extras").exists());
}

#[test]
fn a_folder_that_is_not_directly_inside_the_plugin_folder_is_never_deleted() {
    let root = TempDir::new();
    root.write("plugins2/InfoPanel.A/InfoPanel.A.dll", "");
    let elsewhere = PluginFolders {
        bundled: root.path().join("none"),
        external: root.path().join("plugins2"),
    };
    let package = discover_plugins(&elsewhere).packages.remove(0);
    let result = uninstall_plugin(&root.path().join("plugins"), &package);
    assert!(matches!(result, Err(InstallError::NotInPluginFolder)));
    assert!(package.folder.exists());
}

#[test]
fn an_interrupted_update_is_undone_and_leftovers_are_removed() {
    let root = TempDir::new();
    root.write("plugins/.old.InfoPanel.A/InfoPanel.A.dll", "kept");
    root.write("plugins/.old.InfoPanel.B/x", "");
    root.write("plugins/InfoPanel.B/InfoPanel.B.dll", "");
    root.write("plugins/.staging.InfoPanel.C.7/x", "");
    root.write("plugins/.removed.InfoPanel.D/x", "");
    recover_installs(&root.path().join("plugins")).unwrap();
    assert_eq!(root.names("plugins"), ["InfoPanel.A", "InfoPanel.B"]);
    assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "kept");
    recover_installs(&root.path().join("missing")).unwrap();
}
