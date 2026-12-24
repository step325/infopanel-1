//! A folder that the system tells, but that is not a place of a disk.

use super::*;

/// The folders of the user come from `HKCU`, which a program without rights writes:
/// anything but the full path of a drive, meaning what it says, refuses.
#[test]
fn a_folder_that_is_not_a_full_path_of_a_drive_refuses() {
    let strange = [
        "",
        r"relative\x",
        r"\rooted\x",
        r"C:relative",
        r"C:\a\..\b",
        r"%FOO%\x",
        r"C:\%FOO%\x",
        r"\\server\share\x",
        r"\\?\C:\x",
    ];
    for folder in [
        Folder::ProgramData,
        Folder::Profile,
        Folder::RoamingAppData,
        Folder::LocalAppData,
    ] {
        for path in strange {
            let mut fake = Fake::new(&PLANTED);
            fake.odd = Some((folder, path));
            let refused = replace(&mut fake.block(), &fake).map_err(|error| error.to_string());
            let named = |said: &String| said.contains(&format!("{folder:?}"));
            assert!(refused.as_ref().is_err_and(named), "{path}: {refused:?}");
        }
    }
}
