//! A folder that the system tells, but that is not a place of a disk.

use super::*;

/// Anything but the full path of a drive, meaning what it says.
const STRANGE: [&str; 11] = [
    "",
    r"relative\x",
    r"\rooted\x",
    r"C:relative",
    r"C:\a\..\b",
    r"C:\a/../b",
    r"C:\a/./b",
    r"%FOO%\x",
    r"C:\%FOO%\x",
    r"\\server\share\x",
    r"\\?\C:\x",
];

/// The folders of the user come from `HKCU`, which a program without rights writes: a
/// strange one refuses, but for the roaming data.
#[test]
fn a_folder_that_is_not_a_full_path_of_a_drive_refuses() {
    let needed = |folder: &&Folder| **folder != Folder::RoamingAppData;
    for &folder in fake::ALL.iter().filter(needed) {
        for path in STRANGE {
            let mut fake = Fake::new(&PLANTED);
            fake.odd = Some((folder, path));
            let refused = replace(&mut fake.block(), &fake).map_err(|error| error.to_string());
            let named = |said: &String| said.contains(&format!("{folder:?}"));
            assert!(refused.as_ref().is_err_and(named), "{path}: {refused:?}");
        }
    }
}

/// Windows lets the roaming data of the user live on another computer (folder
/// redirection): the program starts, and what it starts is told the usual folder under
/// that of the user, never the strange one.
#[test]
fn a_roaming_folder_elsewhere_gives_way_to_the_one_under_the_profile() {
    let usual = joined(&joined(r"C:\Users\u", "AppData"), "Roaming");
    let redirected = r"\\server\home\mario\AppData\Roaming";
    for path in STRANGE.into_iter().chain([redirected]) {
        let mut fake = Fake::new(&PLANTED);
        fake.odd = Some((Folder::RoamingAppData, path));
        replace(&mut fake.block(), &fake).unwrap();
        let variables = fake.variables();
        let found = variables.iter().find(|(name, _)| name == "APPDATA");
        let told = found.map(|(_, value)| value.to_string_lossy().into_owned());
        assert_eq!(told.as_deref(), Some(usual.as_str()), "{path}");
    }
}
