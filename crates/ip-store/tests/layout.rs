//! Where the files are.
mod common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use common::guid;
use ip_store::{DataDir, Folders, Platform, StoreError};

/// Deduced from `ConfigModel` and `FileUtil`: the names of the C# program.
#[test]
fn paths_follow_the_layout_of_the_program() {
    let dir = DataDir::new("/base");
    let id = "11111111-1111-1111-1111-111111111102";
    let at = |name: String| Path::new("/base").join(name);
    assert_eq!(dir.root(), Path::new("/base"));
    assert_eq!(dir.settings(), at("settings.xml".into()));
    assert_eq!(dir.profile_list(), at("profiles.xml".into()));
    assert_eq!(dir.profiles(), at("profiles".into()));
    assert_eq!(dir.items(&guid(2)), at(format!("profiles/{id}.xml")));
    assert_eq!(dir.assets_root(), at("assets".into()));
    assert_eq!(dir.assets(&guid(2)), at(format!("assets/{id}")));
    assert_eq!(
        dir.autosave_items(&guid(2)),
        at(format!("autosave/profiles/{id}.xml"))
    );
    assert_eq!(dir.plugin_states(), at("plugins.bin".into()));
}

fn folders(platform: Platform, set: &[(&str, &str)]) -> Result<Folders, StoreError> {
    Folders::find(platform, |wanted| {
        let found = set.iter().find(|(name, _)| *name == wanted);
        found.map(|(_, value)| OsString::from(value))
    })
}

fn pair(data: &str, original: &str) -> Folders {
    Folders {
        data: PathBuf::from(data),
        original: PathBuf::from(original),
    }
}

#[test]
fn windows_has_a_folder_of_its_own_beside_that_of_the_program() {
    let found = folders(Platform::Windows, &[("LOCALAPPDATA", "/local")]).unwrap();
    assert_eq!(found, pair("/local/infopanel-rs", "/local/InfoPanel"));
    let profile = folders(Platform::Windows, &[("USERPROFILE", "/home/u")]).unwrap();
    assert_eq!(
        profile.data,
        Path::new("/home/u/AppData/Local/infopanel-rs")
    );
    assert!(folders(Platform::Windows, &[]).is_err());
}

/// The rules of the Linux port (`DataDirectory.cs`) give the folder to copy.
#[test]
fn linux_uses_xdg_data_home_then_home() {
    let home = [("HOME", "/home/u")];
    let found = folders(Platform::Linux, &home).unwrap();
    let share = "/home/u/.local/share";
    let expected = pair(
        &format!("{share}/infopanel-rs"),
        &format!("{share}/InfoPanel"),
    );
    assert_eq!(found, expected);
    let xdg = [("HOME", "/home/u"), ("XDG_DATA_HOME", "/data")];
    let found = folders(Platform::Linux, &xdg).unwrap();
    assert_eq!(found, pair("/data/infopanel-rs", "/data/InfoPanel"));
    let relative = [("HOME", "/home/u"), ("XDG_DATA_HOME", "data")];
    assert_eq!(folders(Platform::Linux, &relative).unwrap(), expected);
    assert!(folders(Platform::Linux, &[("XDG_DATA_HOME", "data")]).is_err());
}

#[test]
fn the_folders_can_be_moved() {
    let set = [
        ("HOME", "/home/u"),
        ("INFOPANEL_RS_DATA_DIR", "/mine"),
        ("INFOPANEL_DATA_DIR", "/theirs"),
    ];
    assert_eq!(
        folders(Platform::Linux, &set).unwrap(),
        pair("/mine", "/theirs")
    );
    let windows = [
        ("LOCALAPPDATA", "/local"),
        ("INFOPANEL_RS_DATA_DIR", "/mine"),
    ];
    let found = folders(Platform::Windows, &windows).unwrap();
    // The C# program for Windows cannot be moved.
    assert_eq!(found, pair("/mine", "/local/InfoPanel"));
}
