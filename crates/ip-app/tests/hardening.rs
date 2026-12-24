//! What an elevated program does not take from who started it: the environment, here and
//! in its .NET helpers. That the program rebuilds it is seen on Windows alone, run under
//! Wine.

#![allow(clippy::unwrap_used)]

mod common;

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;

use ip_app::app::run_hardened;
use ip_platform::PlatformError;

fn run(hardened: Result<(), PlatformError>) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let line = [OsString::from("--version")];
    let code = run_hardened(hardened, line, &mut out, &mut err);
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (code, text(out), text(err))
}

#[test]
fn without_a_rebuilt_environment_nothing_is_done() {
    let failed = PlatformError::System {
        action: "rebuild the environment of the process",
        source: io::Error::other("the variable \"X\" is not as rebuilt"),
    };
    let (code, out, err) = run(Err(failed));
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains("nothing was started"), "{err}");
    assert!(err.contains("the variable \"X\""), "{err}");
    let (code, out, err) = run(Ok(()));
    assert!(
        code == 0 && out.starts_with("infopanel-rs ") && err.is_empty(),
        "{out} {err}"
    );
}

/// The two helpers are .NET programs, which run the code named by
/// `DOTNET_STARTUP_HOOKS` before their own: their projects turn that off.
#[test]
fn the_dotnet_helpers_run_no_startup_hook() {
    let dotnet = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../dotnet");
    for project in ["InfoPanel.Sensors.Libre", "InfoPanel.Plugins.Host.Rs"] {
        let file = dotnet.join(project).join(format!("{project}.csproj"));
        let text = fs::read_to_string(file).unwrap();
        let off = "<StartupHookSupport>false</StartupHookSupport>";
        assert!(text.contains(off), "{project}");
    }
}

/// With nothing usable in the variables that name the folders, the program still works:
/// it asked the system. Real Windows asks an administrator to start it.
#[cfg(windows)]
#[test]
fn the_program_asks_the_system_for_its_folders_and_not_the_environment() {
    use common::{DEMO, Scratch, wiring};

    let scratch = Scratch::new();
    let data = wiring(&scratch).folders.data;
    let picture = scratch.path().join("out.png");
    let mut program = std::process::Command::new(env!("CARGO_BIN_EXE_infopanel-rs"));
    program
        .args(["--render-once", DEMO])
        .arg(&picture)
        .args(["--demo-sensors", "--data-dir"])
        .arg(&data);
    for name in ["LOCALAPPDATA", "USERPROFILE", "ProgramData"] {
        program.env(name, "relative");
    }
    let done = program.output().unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{said}");
    assert!(picture.is_file());
}

/// Windows looks for the libraries the program imports before its first instruction, with
/// the `PATH` the user chose: where it looks is written in the program itself. Wine does
/// not read that field, so its effect is still to be observed on real Windows.
#[cfg(all(windows, target_env = "msvc"))]
#[test]
fn what_the_program_imports_is_looked_for_beside_it_and_in_system32_alone() {
    let program = fs::read(env!("CARGO_BIN_EXE_infopanel-rs")).unwrap();
    // `LOAD_LIBRARY_SEARCH_APPLICATION_DIR` and `LOAD_LIBRARY_SEARCH_SYSTEM32`.
    assert_eq!(dependent_load_flags(&program), 0x200 | 0x800);
}

/// `DependentLoadFlags` of the load configuration of a 64 bit executable.
#[cfg(all(windows, target_env = "msvc"))]
fn dependent_load_flags(image: &[u8]) -> u16 {
    let half = |at: usize| u16::from_le_bytes(image[at..at + 2].try_into().unwrap());
    let word = |at: usize| u32::from_le_bytes(image[at..at + 4].try_into().unwrap()) as usize;
    let header = word(0x3c);
    let optional = header + 24;
    assert_eq!(half(optional), 0x20b, "not a 64 bit image");
    // The tenth data directory, then the section that holds what it points to.
    let config = word(optional + 112 + 10 * 8);
    let sections = optional + usize::from(half(header + 20));
    let holds = |at: &usize| (word(at + 12)..word(at + 12) + word(at + 8)).contains(&config);
    let section = (0..usize::from(half(header + 6)))
        .map(|index| sections + index * 40)
        .find(holds)
        .unwrap();
    half(word(section + 20) + config - word(section + 12) + 0x4e)
}
