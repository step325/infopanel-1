//! The rebuilding over a made up system, on any platform. That Windows removes and sets
//! the variables is in `tests/environment_windows.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{Block, Folder, Machine, replace};

mod fake;
mod strange;
use fake::{Fake, Vars};

/// What a user without rights can leave in the environment of an elevated program, and
/// the variables of this program that choose a folder.
const PLANTED: [(&str, &str); 9] = [
    ("DOTNET_STARTUP_HOOKS", r"C:\Users\u\hook.dll"),
    ("CORECLR_ENABLE_PROFILING", "1"),
    ("CORECLR_PROFILER_PATH", r"C:\Users\u\profiler.dll"),
    ("__COMPAT_LAYER", "RunAsInvoker"),
    ("Path", r"C:\Users\u\bin;C:\Windows\System32"),
    ("SystemRoot", r"C:\Users\u\Windows"),
    ("INFOPANEL_RS_DATA_DIR", r"C:\Users\u\elsewhere"),
    ("INFOPANEL_SVG_FONT", "Comic Sans MS"),
    ("=C:", r"C:\Users\u"),
];

fn joined(folder: &str, name: &str) -> String {
    Path::new(folder).join(name).to_string_lossy().into_owned()
}

/// The names and the values are those of the decision; how the parts are joined is that
/// of the platform of the test.
#[test]
fn only_what_the_system_tells_is_left() {
    let fake = Fake::new(&PLANTED);
    replace(&mut fake.block(), &fake).unwrap();
    let system32 = r"C:\Windows\System32";
    let path = format!(r"{system32};C:\Windows;{}", joined(system32, "Wbem"));
    let temp = joined(r"C:\Users\u\AppData\Local", "Temp");
    let expected = [
        ("SystemRoot", r"C:\Windows".to_owned()),
        ("windir", r"C:\Windows".to_owned()),
        ("SystemDrive", "C:".to_owned()),
        ("ComSpec", joined(system32, "cmd.exe")),
        ("PATH", path),
        (
            "PATHEXT",
            ".COM;.EXE;.BAT;.CMD;.VBS;.VBE;.JS;.JSE;.WSF;.WSH;.MSC".to_owned(),
        ),
        ("OS", "Windows_NT".to_owned()),
        ("NUMBER_OF_PROCESSORS", "12".to_owned()),
        ("PROCESSOR_ARCHITECTURE", "AMD64".to_owned()),
        ("ProgramData", r"C:\ProgramData".to_owned()),
        ("ALLUSERSPROFILE", r"C:\ProgramData".to_owned()),
        ("PUBLIC", r"C:\Users\Public".to_owned()),
        ("ProgramFiles", r"C:\Program Files".to_owned()),
        ("ProgramFiles(x86)", r"C:\Program Files (x86)".to_owned()),
        ("ProgramW6432", r"C:\Program Files".to_owned()),
        (
            "CommonProgramFiles",
            r"C:\Program Files\Common Files".to_owned(),
        ),
        ("USERPROFILE", r"C:\Users\u".to_owned()),
        ("APPDATA", r"C:\Users\u\AppData\Roaming".to_owned()),
        ("LOCALAPPDATA", r"C:\Users\u\AppData\Local".to_owned()),
        ("TEMP", temp.clone()),
        ("TMP", temp),
        ("USERNAME", "u".to_owned()),
        ("COMPUTERNAME", "PC".to_owned()),
    ];
    let expected: Vars = expected
        .into_iter()
        .map(|(name, value)| (name.into(), value.into()))
        .collect();
    assert_eq!(fake.variables(), expected);
}

/// A folder of the system can be written in the registry with `%SystemDrive%` or
/// `%USERPROFILE%` in it: nothing inherited is there any more when it is asked for, and
/// what it expands is.
#[test]
fn a_folder_is_asked_for_with_what_it_expands_already_rebuilt() {
    let fake = Fake::new(&PLANTED);
    replace(&mut fake.block(), &fake).unwrap();
    let log = fake.log.borrow();
    let at = |line: &str| {
        let found = log.iter().position(|said| said == line);
        found.unwrap_or_else(|| panic!("{line}: {log:?}"))
    };
    for (name, _) in PLANTED {
        assert!(at(&format!("remove {name}")) < at("ask Windows"), "{log:?}");
    }
    assert!(at("set SystemRoot") < at("ask ProgramData"));
    assert!(at("set SystemDrive") < at("ask ProgramData"));
    assert!(at("set SystemDrive") < at("ask Profile"));
    assert!(at("set ProgramData") < at("ask Profile"));
    assert!(at("set USERPROFILE") < at("ask RoamingAppData"));
    assert!(at("set USERPROFILE") < at("ask LocalAppData"));
}

/// Wine tells the user apart by `WINEUSERNAME`: it stays there, and only there.
#[test]
fn the_variable_wine_needs_stays_under_wine_only() {
    for under_wine in [false, true] {
        let mut fake = Fake::new(&[("WINEUSERNAME", "u"), ("WINEDLLOVERRIDES", "a=n")]);
        fake.wine = under_wine;
        replace(&mut fake.block(), &fake).unwrap();
        let left = |name: &str| fake.variables().iter().any(|(found, _)| found == name);
        assert_eq!(left("WINEUSERNAME"), under_wine);
        assert!(!left("WINEDLLOVERRIDES"));
    }
}

#[test]
fn a_folder_that_the_system_does_not_tell_refuses() {
    for folder in fake::ALL {
        let mut fake = Fake::new(&PLANTED);
        fake.untold = Some(folder);
        let refused = replace(&mut fake.block(), &fake);
        let said = refused.unwrap_err().to_string();
        assert!(said.contains(&format!("{folder:?}")), "{said}");
    }
    // A folder of Windows without the letter of a drive gives no `SystemDrive`.
    let mut fake = Fake::new(&[]);
    fake.windows = r"\\server\windows";
    assert!(replace(&mut fake.block(), &fake).is_err());
}

/// What the system says no name of is left out: an absent variable chooses nothing.
#[test]
fn what_is_not_told_beside_the_folders_is_left_out() {
    let mut fake = Fake::new(&[("USERNAME", "planted"), ("COMPUTERNAME", "planted")]);
    fake.nameless = true;
    replace(&mut fake.block(), &fake).unwrap();
    let names: Vec<_> = fake.variables().into_iter().map(|(name, _)| name).collect();
    for name in ["USERNAME", "COMPUTERNAME", "PROCESSOR_ARCHITECTURE"] {
        assert!(!names.iter().any(|found| found == name), "{names:?}");
    }
}

#[test]
fn a_variable_that_cannot_be_removed_refuses_and_is_named() {
    for name in ["DOTNET_STARTUP_HOOKS", "=C:"] {
        let mut fake = Fake::new(&PLANTED);
        fake.stuck = Some(name);
        let said = replace(&mut fake.block(), &fake).unwrap_err().to_string();
        assert!(said.contains(name), "{said}");
    }
}

/// A second entry of a name, in another case, that stays beside the one set.
#[test]
fn an_inherited_value_beside_the_rebuilt_one_refuses() {
    let mut fake = Fake::new(&[("Path", r"C:\Users\u\bin"), ("PATH", r"C:\Users\u\bin")]);
    fake.stuck = Some("PATH");
    let said = replace(&mut fake.block(), &fake).unwrap_err().to_string();
    assert!(said.to_ascii_uppercase().contains("PATH"), "{said}");
}

#[test]
fn a_value_that_the_system_refuses_or_drops_is_an_error() {
    for dropped in [false, true] {
        let mut fake = Fake::new(&PLANTED);
        fake.refused = Some("LOCALAPPDATA");
        fake.silently = dropped;
        assert!(replace(&mut fake.block(), &fake).is_err(), "{dropped}");
    }
}

#[test]
fn an_environment_that_cannot_be_read_refuses() {
    let mut fake = Fake::new(&PLANTED);
    fake.unreadable = true;
    assert!(replace(&mut fake.block(), &fake).is_err());
}
