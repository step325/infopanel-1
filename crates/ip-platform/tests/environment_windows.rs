//! The real replacement of the environment, under Wine. What real Windows puts in the
//! environment of a process, and what it removes, is still to be observed there.
//!
//! One test only: it changes the environment of the whole process.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

use std::env;
use std::path::PathBuf;
use std::process::Command;

use ip_platform::harden_environment;
use windows_sys::Win32::System::Environment::{GetEnvironmentVariableW, SetEnvironmentVariableW};

unsafe extern "C" {
    /// Sets a variable in the copy of the C runtime and in that of Windows.
    fn _wputenv_s(name: *const u16, value: *const u16) -> i32;
    fn _wgetenv(name: *const u16) -> *const u16;
    fn getenv(name: *const u8) -> *const u8;
}

const CHILD: &str = "IP_PLATFORM_CHILD";
/// Kept under Wine alone, where this runs.
const OF_WINE: &str = "WINEUSERNAME";
const HERE: &str = "nothing_of_what_was_inherited_is_left_here_nor_in_a_child";

/// Folders that the system tells as it had given them to the process.
const AS_BEFORE: [&str; 8] = [
    "ProgramData",
    "PUBLIC",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "CommonProgramFiles",
    "USERPROFILE",
    "APPDATA",
    "LOCALAPPDATA",
];

const PLANTED: [(&str, &str); 7] = [
    ("DOTNET_STARTUP_HOOKS", r"C:\planted\hook.dll"),
    ("CORECLR_ENABLE_PROFILING", "1"),
    ("CORECLR_PROFILER_PATH", r"C:\planted\profiler.dll"),
    ("__COMPAT_LAYER", "RunAsInvoker"),
    ("INFOPANEL_RS_DATA_DIR", r"C:\planted\data"),
    ("PATH", r"C:\planted;C:\windows\system32"),
    ("SystemRoot", r"C:\planted"),
];

/// Every name the new environment can hold.
const REBUILT: [&str; 23] = [
    "ALLUSERSPROFILE",
    "APPDATA",
    "COMPUTERNAME",
    "COMSPEC",
    "COMMONPROGRAMFILES",
    "LOCALAPPDATA",
    "NUMBER_OF_PROCESSORS",
    "OS",
    "PATH",
    "PATHEXT",
    "PROCESSOR_ARCHITECTURE",
    "PROGRAMDATA",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "PROGRAMW6432",
    "PUBLIC",
    "SYSTEMDRIVE",
    "SYSTEMROOT",
    "TEMP",
    "TMP",
    "USERNAME",
    "USERPROFILE",
    "WINDIR",
];

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// Whether each of the two copies of the C runtime, which libraries in this process
/// read, has the variable.
fn in_the_runtime(name: &str) -> [bool; 2] {
    let (narrow, named) = (format!("{name}\0"), wide(name));
    // SAFETY: NUL terminated names; the answers are only compared with null.
    unsafe {
        [
            !getenv(narrow.as_ptr()).is_null(),
            !_wgetenv(named.as_ptr()).is_null(),
        ]
    }
}

fn hidden_is_set() -> bool {
    let mut buffer = [0_u16; 64];
    // SAFETY: a NUL terminated name and a buffer of the length told.
    unsafe { GetEnvironmentVariableW(wide("=Q:").as_ptr(), buffer.as_mut_ptr(), 64) != 0 }
}

fn variable(name: &str) -> String {
    env::var(name).unwrap()
}

/// What holds after the replacement, here and in a child. A child is given by Wine,
/// which starts it, more variables of its own: `WINE...` are let through there.
fn assert_rebuilt(child: bool) {
    for (name, value) in PLANTED {
        let now = env::var(name).ok();
        assert_ne!(now.as_deref(), Some(value), "{name}");
    }
    for (name, _) in &PLANTED[..5] {
        assert_eq!(env::var_os(name), None, "{name}");
    }
    assert!(!hidden_is_set());
    for (name, _) in env::vars_os() {
        let name = name.to_string_lossy().to_ascii_uppercase();
        // The names starting with `=` are the current folders of the drives.
        let known = REBUILT.contains(&name.as_str())
            || name.starts_with('=')
            || name == OF_WINE
            || (child && (name.starts_with("WINE") || name == CHILD));
        assert!(known, "{name}");
    }
    let windows = variable("SystemRoot");
    let system32 = PathBuf::from(&windows).join("system32");
    let wanted = [
        system32.clone(),
        windows.clone().into(),
        system32.join("wbem"),
    ];
    let path: Vec<_> = env::split_paths(&variable("PATH")).collect();
    assert_eq!(path.len(), 3, "{path:?}");
    for (found, wanted) in path.iter().zip(&wanted) {
        assert!(found.as_os_str().eq_ignore_ascii_case(wanted), "{path:?}");
    }
    assert_eq!(variable("windir"), windows);
    assert_eq!(variable("SystemDrive"), windows[..2]);
    let local = PathBuf::from(variable("LOCALAPPDATA"));
    assert!(local.is_absolute(), "{local:?}");
    assert_eq!(PathBuf::from(variable("TEMP")), local.join("Temp"));
    assert_eq!(env::temp_dir(), local.join("Temp").join(""));
    for name in REBUILT {
        assert!(!variable(name).is_empty(), "{name}");
    }
}

#[test]
fn nothing_of_what_was_inherited_is_left_here_nor_in_a_child() {
    if env::var_os(CHILD).is_some() {
        assert_rebuilt(true);
        return;
    }
    // Read before anything is planted: what each folder of the system has to be.
    let before = AS_BEFORE.map(variable);
    for (name, value) in PLANTED {
        let (named, held) = (wide(name), wide(value));
        // SAFETY: two NUL terminated strings; this test is alone in its process.
        let done = unsafe { _wputenv_s(named.as_ptr(), held.as_ptr()) };
        assert_eq!(done, 0);
        assert_eq!(variable(name), value);
        assert_eq!(in_the_runtime(name), [true; 2], "{name}");
    }
    let (drive, folder) = (wide("=Q:"), wide(r"Q:\planted"));
    // SAFETY: two NUL terminated strings, alive for the call.
    let set = unsafe { SetEnvironmentVariableW(drive.as_ptr(), folder.as_ptr()) };
    assert_ne!(set, 0);
    assert!(hidden_is_set());

    let wine_user = variable(OF_WINE);

    harden_environment().unwrap();

    assert_eq!(variable(OF_WINE), wine_user);
    assert_rebuilt(false);
    for (name, was) in AS_BEFORE.iter().zip(&before) {
        let now = variable(name);
        assert!(now.eq_ignore_ascii_case(was), "{name}: {now}, was {was}");
    }
    for (name, _) in &PLANTED[..5] {
        assert_eq!(in_the_runtime(name), [false; 2], "{name}");
    }
    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", HERE])
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(child.success());
}
