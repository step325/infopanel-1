//! The current folder is that of every thread: it is changed in a process of its own.
//! The nearest test is that of `--data-dir` in `tests/startup.rs`, which moves nowhere.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::process::Command;

use ip_platform::Claim;
use ip_platform::claim;

use super::work_in;
use crate::app::run_cli;

/// The folder the other process is to move to; unset, it does nothing.
const FOLDER: &str = "IP_APP_TEST_FOLDER";

#[test]
fn moves_and_keeps_the_paths_already_told() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    let before = std::env::current_dir().unwrap();
    let found = crate::startup::folders(Some(Path::new("elsewhere"))).unwrap();
    work_in(&folder).unwrap();
    let now = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(now, folder.canonicalize().unwrap());
    assert_eq!(found.data, before.join("elsewhere"));
    assert!(work_in(&folder.join("not-there")).is_err());
}

/// The folder where the other process is to start the program a second time; unset, it
/// does nothing.
const SECOND: &str = "IP_APP_TEST_SECOND_START";

/// The first one, here, shows its windows when asked: the second ends at its claim, the
/// first thing it does that another run can see.
#[test]
fn a_second_start_is_beside_the_program_at_its_claim() {
    let Some(scratch) = std::env::var_os(SECOND).map(PathBuf::from) else {
        return;
    };
    let Ok(Claim::First(mut first)) = claim(&scratch.join("data")) else {
        panic!("the data folder is taken");
    };
    first.on_show(|| true).unwrap();
    let line = ["--data-dir", "data"].map(Into::into);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    // Done only if the relative folder is still the one of where it was started.
    let code = run_cli(line, &mut out, &mut err);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
    let program = std::env::current_exe().unwrap();
    let program = program.parent().unwrap().canonicalize().unwrap();
    let now = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(now, program);
}

/// Runs `test` alone in a process started in `from`, with `variable` set to `value`.
fn apart(test: &str, variable: &str, value: &Path, from: &Path) {
    let name = format!("startup::place::tests::{test}");
    let done = Command::new(std::env::current_exe().unwrap())
        .args([name.as_str(), "--exact"])
        .env(variable, value)
        .current_dir(from)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
}

#[test]
fn the_folder_of_the_program_becomes_the_current_one() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = manifest.join("tests");
    apart(
        "moves_and_keeps_the_paths_already_told",
        FOLDER,
        &tests,
        manifest,
    );
    let name = format!("ip-app-second-{}", std::process::id());
    let scratch = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&scratch).unwrap();
    let second = "a_second_start_is_beside_the_program_at_its_claim";
    apart(second, SECOND, &scratch, &scratch);
    drop(std::fs::remove_dir_all(&scratch));
}
