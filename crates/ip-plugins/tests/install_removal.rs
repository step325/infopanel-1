//! Removing a plugin and tidying up after an install that was interrupted. The original
//! deletes in place and only logs a failure (`PluginMonitor.cs:223-248`).

#![allow(clippy::unwrap_used, clippy::panic)]

mod files_common;

use files_common::TempDir;
#[cfg(unix)]
use files_common::zip_of;
#[cfg(unix)]
use ip_plugins::install_archive;
use ip_plugins::{
    InstallError, Origin, PluginFolders, discover_plugins, recover_installs, uninstall_plugin,
};

fn folders(root: &TempDir) -> PluginFolders {
    PluginFolders {
        bundled: root.path().join("app/plugins"),
        external: root.path().join("plugins"),
    }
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
    assert!(recover_installs(&root.path().join("plugins")).is_empty());
    assert_eq!(root.names("plugins"), ["InfoPanel.A", "InfoPanel.B"]);
    assert_eq!(root.read("plugins/InfoPanel.A/InfoPanel.A.dll"), "kept");
    assert!(recover_installs(&root.path().join("missing")).is_empty());
}

#[test]
fn an_uninstalled_plugin_does_not_come_back_from_the_leftover_of_an_update() {
    let root = TempDir::new();
    root.write("plugins/InfoPanel.A/InfoPanel.A.dll", "new");
    // What an update could not delete.
    root.write("plugins/.old.InfoPanel.A/left.dll", "old");
    let folders = folders(&root);
    let package = discover_plugins(&folders).packages.remove(0);
    uninstall_plugin(&folders.external, &package).unwrap();
    assert!(recover_installs(&folders.external).is_empty());
    assert!(root.names("plugins").is_empty());
}

/// Makes a folder that cannot be emptied, as one with a locked DLL on Windows.
#[cfg(unix)]
fn lock(folder: &std::path::Path, locked: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = if locked { 0o500 } else { 0o700 };
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode)).unwrap();
}

#[cfg(unix)]
#[test]
fn a_leftover_that_cannot_be_deleted_does_not_stop_the_restores() {
    let root = TempDir::new();
    for name in ["A", "B", "C"] {
        root.write(&format!("plugins/.old.InfoPanel.{name}/x"), "");
    }
    root.write("plugins/.removed.InfoPanel.L/locked/file", "");
    let external = root.path().join("plugins");
    let stuck = external.join(".removed.InfoPanel.L");
    lock(&stuck.join("locked"), true);
    let problems = recover_installs(&external);
    lock(&stuck.join("locked"), false);
    let paths: Vec<_> = problems.into_iter().map(|problem| problem.path).collect();
    assert_eq!(paths, [stuck]);
    let left = [
        ".removed.InfoPanel.L",
        "InfoPanel.A",
        "InfoPanel.B",
        "InfoPanel.C",
    ];
    assert_eq!(root.names("plugins"), left);
}

#[cfg(unix)]
#[test]
fn the_previous_folder_left_by_an_update_is_not_taken_for_one_to_restore() {
    let root = TempDir::new();
    root.write("plugins/InfoPanel.A/InfoPanel.A.dll", "old");
    root.write("plugins/InfoPanel.A/locked/file", "");
    let external = root.path().join("plugins");
    lock(&external.join("InfoPanel.A/locked"), true);
    let zip = zip_of(&[("InfoPanel.A/InfoPanel.A.dll", "new")]);
    let done = install_archive(&external, zip, None);
    let names = root.names("plugins");
    for name in names.iter().filter(|name| name.starts_with('.')) {
        lock(&external.join(name).join("locked"), false);
    }
    done.unwrap();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names[0].starts_with(".removed.InfoPanel.A"), "{names:?}");
}
