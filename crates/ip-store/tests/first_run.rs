//! The first start copies the folder of the C# program, which is never written.
mod common;

use common::{TempDir, names, put, read, snapshot, starting};
use ip_store::{DataDir, FirstRun, StoreError, first_run};

/// A folder as the C# program leaves it.
fn original(folder: &TempDir) -> std::path::PathBuf {
    let original = folder.join("InfoPanel");
    for name in [
        "settings.xml",
        "profiles.xml",
        "profiles/a.xml",
        "profiles/a.xml.tmp",
        "assets/a/logo.png",
        "autosave/profiles/a.xml",
        "plugins/x.config.json",
        "plugins.bin",
        "auth.bin",
        "logs/infopanel.log",
        "updates/InfoPanelSetup.exe",
    ] {
        put(original.join(name), name);
    }
    original
}

#[test]
fn the_folder_of_the_program_is_copied_once_and_left_untouched() {
    let folder = TempDir::new();
    let original = original(&folder);
    let before = snapshot(&original);
    let data = DataDir::new(folder.join("infopanel-rs"));

    let done = first_run(&data, &original).unwrap();

    assert_eq!(done, FirstRun::Copied { files: 7 });
    assert_eq!(snapshot(&original), before);
    // Secrets, logs, downloads and leftovers of writes stay where they are.
    let expected = [
        "assets/",
        "assets/a/",
        "assets/a/logo.png",
        "autosave/",
        "autosave/profiles/",
        "autosave/profiles/a.xml",
        "plugins.bin",
        "plugins/",
        "plugins/x.config.json",
        "profiles.xml",
        "profiles/",
        "profiles/a.xml",
        "settings.xml",
    ];
    assert_eq!(names(data.root()), expected);
    assert_eq!(
        read(data.root().join("assets/a/logo.png")),
        b"assets/a/logo.png"
    );

    put(original.join("settings.xml"), "changed later");
    assert_eq!(first_run(&data, &original).unwrap(), FirstRun::Existing);
    assert_eq!(read(data.settings()), b"settings.xml");
}

/// The start with Windows of the original is its own task, not ours: the settings and
/// their backup arrive with it off, and nothing else of them changes.
#[test]
fn the_start_with_windows_of_the_original_arrives_off() {
    let folder = TempDir::new();
    let original = folder.join("InfoPanel");
    let settings = "<Settings>\r\n  <AutoStart>true</AutoStart>\r\n  \
                    <AutoStartDelay>5</AutoStartDelay>\r\n</Settings>";
    let elements = "<AutoStart>true</AutoStart>";
    put(original.join("settings.xml"), settings);
    put(
        original.join("settings.xml.bak"),
        "<AutoStart> 1 </AutoStart>",
    );
    put(original.join("profiles/a.xml"), elements);
    let before = snapshot(&original);
    let data = DataDir::new(folder.join("infopanel-rs"));

    let done = first_run(&data, &original).unwrap();

    assert_eq!(done, FirstRun::Copied { files: 3 });
    let off = settings.replace("<AutoStart>true<", "<AutoStart>false<");
    assert_eq!(read(data.settings()), off.as_bytes());
    let backup = read(data.root().join("settings.xml.bak"));
    assert_eq!(backup, b"<AutoStart>false</AutoStart>");
    let copied = read(data.root().join("profiles/a.xml"));
    assert_eq!(copied, elements.as_bytes(), "the settings alone");
    assert_eq!(snapshot(&original), before);
}

#[test]
fn without_the_program_nothing_is_created() {
    let folder = TempDir::new();
    let data = DataDir::new(folder.join("infopanel-rs"));
    let done = first_run(&data, &folder.join("InfoPanel")).unwrap();
    assert_eq!(done, FirstRun::NoOriginal);
    assert!(!data.root().exists());
}

#[test]
fn a_data_folder_that_overlaps_the_original_is_refused() {
    let folder = TempDir::new();
    let original = original(&folder);
    let before = snapshot(&original);
    for data in [
        original.clone(),
        original.join("profiles/mine"),
        folder.path().to_path_buf(),
        folder.join("InfoPanel/../InfoPanel"),
    ] {
        let refused = first_run(&DataDir::new(&data), &original);
        assert!(
            matches!(refused, Err(StoreError::OverlapsOriginal(_))),
            "{data:?}"
        );
    }
    assert_eq!(snapshot(&original), before);
}

#[cfg(unix)]
#[test]
fn a_link_to_the_original_is_refused_too() {
    let folder = TempDir::new();
    let original = original(&folder);
    let link = folder.join("link");
    std::os::unix::fs::symlink(&original, &link).unwrap();
    let refused = first_run(&DataDir::new(&link), &original);
    assert!(matches!(refused, Err(StoreError::OverlapsOriginal(_))));
}

/// A copy cut short must not pass for a finished first start.
#[cfg(unix)]
#[test]
fn a_copy_that_fails_leaves_no_data_folder_and_is_tried_again() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new();
    let original = original(&folder);
    let locked = original.join("profiles/a.xml");
    let lock = |mode| {
        let permissions = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&locked, permissions).unwrap();
    };
    let data = DataDir::new(folder.join("infopanel-rs"));

    lock(0o000);
    assert!(first_run(&data, &original).is_err());
    assert!(!data.root().exists());
    assert!(starting(folder.path(), "infopanel-rs").is_empty());

    lock(0o644);
    let done = first_run(&data, &original).unwrap();
    assert_eq!(done, FirstRun::Copied { files: 7 });
}

#[test]
fn the_leftovers_of_an_interrupted_copy_are_redone() {
    let folder = TempDir::new();
    let original = original(&folder);
    put(folder.join("infopanel-rs.first-run/stale"), "stale");
    let data = DataDir::new(folder.join("infopanel-rs"));
    first_run(&data, &original).unwrap();
    assert!(!data.root().join("stale").exists());
    assert!(!folder.join("infopanel-rs.first-run").exists());
}
