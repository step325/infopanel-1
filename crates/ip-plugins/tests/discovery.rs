//! Which plugin folders there are (`PluginMonitor.cs:302-350`), deduced from the source.

#![allow(clippy::unwrap_used)]

mod files_common;

use std::path::{MAIN_SEPARATOR, Path};

use files_common::TempDir;
use ip_plugins::{Origin, PluginFolders, PluginPackage, discover_plugins, write_hub};

fn folders(root: &TempDir) -> PluginFolders {
    PluginFolders {
        bundled: root.path().join("app/plugins"),
        external: root.path().join("data/plugins"),
    }
}

fn names(packages: &[PluginPackage]) -> Vec<(&str, Origin)> {
    packages
        .iter()
        .map(|p| (p.folder_name.as_str(), p.origin))
        .collect()
}

#[test]
fn only_the_two_bundled_packages_are_taken_from_the_folder_of_the_program() {
    let root = TempDir::new();
    for name in ["InfoPanel.StopWatch", "InfoPanel.Extras", "InfoPanel.Other"] {
        root.write(&format!("app/plugins/{name}/{name}.dll"), "");
    }
    let found = discover_plugins(&folders(&root));
    let bundled = Origin::Bundled;
    let expected = [
        ("InfoPanel.Extras", bundled),
        ("InfoPanel.StopWatch", bundled),
    ];
    assert_eq!(names(&found.packages), expected);
}

#[test]
fn the_bundled_plugins_are_looked_for_beside_the_program() {
    let folders = PluginFolders::beside(Path::new("app"), "data/plugins");
    assert_eq!(folders.bundled, Path::new("app").join("plugins"));
    assert_eq!(folders.external, Path::new("data/plugins"));
}

#[test]
fn a_bundled_plugin_is_saved_with_the_relative_path_the_original_writes() {
    let root = TempDir::new();
    root.write("app/plugins/InfoPanel.Extras/InfoPanel.Extras.dll", "");
    let found = discover_plugins(&folders(&root));
    let s = MAIN_SEPARATOR;
    let expected = format!("plugins{s}InfoPanel.Extras{s}InfoPanel.Extras.dll");
    assert_eq!(found.packages[0].state_key, expected);
    let spec = found.packages[0].host_spec();
    assert_eq!(spec.state_key, expected);
    assert!(spec.dll_path.starts_with(root.path()));
}

#[test]
fn an_added_plugin_is_saved_with_its_full_path_after_the_bundled_ones() {
    let root = TempDir::new();
    root.write(
        "app/plugins/InfoPanel.StopWatch/InfoPanel.StopWatch.dll",
        "",
    );
    root.write("data/plugins/InfoPanel.Zed/InfoPanel.Zed.dll", "");
    root.write("data/plugins/InfoPanel.Abc/InfoPanel.Abc.dll", "");
    root.write("data/plugins/stray.txt", "");
    let found = discover_plugins(&folders(&root));
    let folder_names: Vec<_> = names(&found.packages).into_iter().map(|n| n.0).collect();
    assert_eq!(
        folder_names,
        ["InfoPanel.StopWatch", "InfoPanel.Abc", "InfoPanel.Zed"]
    );
    let abc = &found.packages[1];
    let dll = root
        .path()
        .join("data/plugins")
        .join("InfoPanel.Abc")
        .join("InfoPanel.Abc.dll");
    assert_eq!(Path::new(&abc.state_key), dll);
    assert_eq!(abc.dll_path, dll);
}

#[test]
fn a_dll_written_with_another_case_is_found_and_the_saved_path_follows_the_folder() {
    // `InfoPanel.OBS.zip` of the catalogue holds `InfoPanel.Obs.dll`; Windows does not care.
    let root = TempDir::new();
    root.write("data/plugins/InfoPanel.OBS/InfoPanel.Obs.dll", "");
    let found = discover_plugins(&folders(&root));
    let package = &found.packages[0];
    assert!(package.dll_path.ends_with("InfoPanel.Obs.dll"));
    assert!(package.state_key.ends_with("InfoPanel.OBS.dll"));
}

#[test]
fn the_name_and_the_catalogue_origin_are_read_from_the_folder() {
    let root = TempDir::new();
    root.write(
        "data/plugins/InfoPanel.A/PluginInfo.ini",
        "[PluginInfo]\nName=Alpha\n",
    );
    root.write("data/plugins/InfoPanel.A/.hub", " owner/InfoPanel.A \r\n");
    root.write("data/plugins/InfoPanel.B/InfoPanel.B.dll", "");
    let found = discover_plugins(&folders(&root));
    assert_eq!(found.packages[0].display_name(), "Alpha");
    assert_eq!(found.packages[0].hub.as_deref(), Some("owner/InfoPanel.A"));
    assert_eq!(found.packages[1].display_name(), "InfoPanel.B");
    assert_eq!(found.packages[1].info, None);
}

#[test]
fn one_unreadable_manifest_does_not_take_the_other_plugins_away() {
    // In the original it ends the search and no plugin can be started any more.
    let root = TempDir::new();
    // A folder where a file is expected: it exists and cannot be read.
    root.write("data/plugins/InfoPanel.A/PluginInfo.ini/x", "");
    root.write("data/plugins/InfoPanel.B/InfoPanel.B.dll", "");
    let found = discover_plugins(&folders(&root));
    assert_eq!(found.packages.len(), 2);
    assert_eq!(found.problems.len(), 1);
    assert!(found.problems[0].path.ends_with("PluginInfo.ini"));
}

#[test]
fn missing_folders_and_the_leftovers_of_an_install_give_no_plugin() {
    let root = TempDir::new();
    assert!(discover_plugins(&folders(&root)).packages.is_empty());
    root.write("data/plugins/.staging.InfoPanel.A.1/InfoPanel.A.dll", "");
    root.write("data/plugins/.old.InfoPanel.A/InfoPanel.A.dll", "");
    let found = discover_plugins(&folders(&root));
    assert!(found.packages.is_empty());
    assert!(found.problems.is_empty());
}

#[test]
fn the_hub_file_holds_only_the_text_given() {
    let root = TempDir::new();
    write_hub(root.path(), "owner/InfoPanel.A").unwrap();
    assert_eq!(root.read(".hub"), "owner/InfoPanel.A");
}
