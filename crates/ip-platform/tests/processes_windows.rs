//! The processes listed by the real system. Which window is in front depends on the
//! machine, so it is only asked for.

#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::process::{Command, Stdio};

use ip_platform::{foreground_process, running_processes};

#[test]
fn a_program_that_runs_is_listed_without_extension_and_this_one_is_not() {
    let own = std::env::current_exe().unwrap();
    let own = own.file_stem().unwrap().to_str().unwrap();
    // `cmd` waits on its input, which is held open.
    let mut child = Command::new("cmd")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let listed = running_processes();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        listed.iter().any(|name| name.eq_ignore_ascii_case("cmd")),
        "{listed:?}"
    );
    assert!(
        listed
            .iter()
            .all(|name| !name.to_lowercase().ends_with(".exe")),
        "{listed:?}"
    );
    assert!(!listed.iter().any(|name| name == own), "{listed:?}");
    if let Some(front) = foreground_process() {
        assert!(!front.is_empty());
    }
}
