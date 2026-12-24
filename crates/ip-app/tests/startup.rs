//! The data folder at the start: first run, first profile, settings, damaged files.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;

use common::{DEMO, Scratch, copy_tree, demo_folder, files, folders, logged};
use ip_app::logging::{Limits, Log};
use ip_app::startup::{
    Mode, find_profile, initial_profile, load_profiles, load_scene, load_settings, open_store,
};
use ip_model::{DisplayItem, Listed, Profile, Profiles, Settings, write_settings};
use ip_store::{CURRENT_VERSION, FirstRun};

fn log(scratch: &Scratch) -> Log {
    Log::to_folder(&scratch.path().join("log"), Limits::default())
}

#[test]
fn without_data_to_copy_the_program_starts_with_profile_1() {
    let scratch = Scratch::new();
    let (store, first) = open_store(&folders(&scratch)).unwrap();
    assert_eq!(first, FirstRun::NoOriginal);
    let profiles = load_profiles(&store, Mode::Run, &log(&scratch)).unwrap();
    assert_eq!(profiles.profiles.len(), 1);
    let profile = initial_profile(&profiles).unwrap();
    assert_eq!(profile.name, "Profile 1");
    assert!(profile.active);
    assert!(!profile.font.is_empty(), "the first family of the PC");
    let scene = load_scene(&store, profile, Mode::Run, &log(&scratch)).unwrap();
    let texts: Vec<_> = scene.items.iter().map(described).collect();
    let expected = [
        ("Go to Design tab to start your journey.", 50, 100),
        ("Drag this panel to reposition.", 50, 150),
    ];
    for ((name, x, y, font, italic, size), wanted) in texts.iter().zip(expected) {
        assert_eq!((name.as_str(), *x, *y), wanted);
        assert_eq!((font.as_str(), *italic, *size), ("Arial", true, 20));
    }
    assert_eq!(texts.len(), 2);
    // Saved: the next start reads the same profile.
    let again = load_profiles(&store, Mode::Run, &log(&scratch)).unwrap();
    let again = initial_profile(&again).unwrap();
    assert_eq!((again.guid, &again.font), (profile.guid, &profile.font));
}

fn described(item: &DisplayItem) -> (String, i32, i32, String, bool, i32) {
    let mut copy = item.clone();
    let style = copy.style_mut().unwrap().clone();
    let base = item.base().unwrap();
    let name = base.name.clone();
    (
        name,
        base.x,
        base.y,
        style.font,
        style.italic,
        style.font_size,
    )
}

#[test]
fn the_folder_of_the_original_is_copied_and_never_written() {
    let scratch = Scratch::new();
    let folders = folders(&scratch);
    copy_tree(&demo_folder(), &folders.original);
    // The original starts with Windows by a task of its own (12-35).
    let mut theirs = Settings::default();
    theirs.ui.auto_start = true;
    let file = folders.original.join("settings.xml");
    fs::write(file, write_settings(&theirs)).unwrap();
    let before = files(&folders.original);
    let (store, first) = open_store(&folders).unwrap();
    assert!(matches!(first, FirstRun::Copied { files: 9 }), "{first:?}");
    let log = log(&scratch);
    let settings = load_settings(&store, Mode::Run, &log).unwrap();
    assert_eq!(settings.version, CURRENT_VERSION);
    assert!(
        !settings.ui.auto_start,
        "the task of the original is not ours"
    );
    let profiles = load_profiles(&store, Mode::Run, &log).unwrap();
    assert_eq!(initial_profile(&profiles).unwrap().name, "Demo");
    assert_eq!(files(&folders.original), before);
    assert!(folders.data.join("settings.xml").is_file());
}

#[test]
fn a_tool_creates_nothing_but_the_first_copy() {
    let scratch = Scratch::new();
    let (store, _) = open_store(&folders(&scratch)).unwrap();
    let log = log(&scratch);
    load_settings(&store, Mode::Tool, &log).unwrap();
    assert!(load_profiles(&store, Mode::Tool, &log).is_err());
    assert!(files(&folders(&scratch).data).is_empty());
}

#[test]
fn a_damaged_list_of_profiles_is_kept_aside_and_told() {
    let scratch = Scratch::new();
    let folders = folders(&scratch);
    fs::create_dir_all(&folders.data).unwrap();
    fs::write(folders.data.join("profiles.xml"), b"<nothing").unwrap();
    let (store, _) = open_store(&folders).unwrap();
    let profiles = load_profiles(&store, Mode::Run, &log(&scratch)).unwrap();
    assert_eq!(profiles.profiles.len(), 1);
    let kept = files(&folders.data);
    assert!(kept.iter().any(|(_, bytes)| bytes == b"<nothing"));
    let text = logged(&scratch.path().join("log"));
    assert!(
        text.contains("[WRN]") && text.contains("profiles.xml"),
        "{text}"
    );
}

#[test]
fn damaged_elements_give_an_empty_profile_and_are_not_written_over() {
    let scratch = Scratch::new();
    let folders = folders(&scratch);
    copy_tree(&demo_folder(), &folders.data);
    let items = folders.data.join("profiles").join(format!("{DEMO}.xml"));
    fs::write(&items, b"<broken").unwrap();
    let (store, _) = open_store(&folders).unwrap();
    let log = log(&scratch);
    let profiles = load_profiles(&store, Mode::Run, &log).unwrap();
    let demo = initial_profile(&profiles).unwrap();
    assert!(
        load_scene(&store, demo, Mode::Run, &log)
            .unwrap()
            .items
            .is_empty()
    );
    let kept = files(&folders.data.join("profiles"));
    assert!(
        kept.iter().all(|(_, bytes)| bytes == b"<broken"),
        "{kept:?}"
    );
    assert!(logged(&scratch.path().join("log")).contains("[WRN]"));
}

fn profile(name: &str, active: bool, number: u8) -> Listed<Profile> {
    Listed::Known(Profile {
        guid: ip_model::Guid::from_bytes([number; 16]),
        name: name.to_owned(),
        active,
        ..Profile::default()
    })
}

fn list(profiles: Vec<Listed<Profile>>) -> Profiles {
    Profiles {
        profiles,
        ..Profiles::default()
    }
}

#[test]
fn the_initial_profile_is_the_first_active_else_the_first() {
    let name = |list: &Profiles| initial_profile(list).unwrap().name.clone();
    let some = list(vec![profile("a", false, 1), profile("b", true, 2)]);
    assert_eq!(name(&some), "b");
    let none = list(vec![profile("a", false, 1), profile("b", false, 2)]);
    assert_eq!(name(&none), "a");
    assert!(initial_profile(&list(Vec::new())).is_none());
}

#[test]
fn a_profile_is_asked_by_identifier_or_by_name() {
    let some = list(vec![profile("Desk", true, 1), profile("desk", true, 2)]);
    let found = |wanted: &str| find_profile(&some, wanted).map(|p| p.guid.as_bytes()[0]);
    let second = ip_model::Guid::from_bytes([2; 16]).to_string();
    assert_eq!(found(&second), Some(2));
    assert_eq!(found(&second.to_uppercase()), Some(2));
    assert_eq!(found("desk"), Some(2));
    assert_eq!(found("DESK"), Some(1));
    assert_eq!(found("other"), None);
}

/// `--data-dir`, relative too, is the folder the program uses, logs included.
#[test]
fn the_data_folder_asked_for_takes_the_place_of_that_of_the_user() {
    let found = ip_app::startup::folders(Some(std::path::Path::new("elsewhere"))).unwrap();
    let wanted = std::path::absolute("elsewhere").unwrap();
    assert_eq!(found.logs, wanted.join("logs"));
    assert_eq!(found.data, wanted);
}
