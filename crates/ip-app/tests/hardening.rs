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
