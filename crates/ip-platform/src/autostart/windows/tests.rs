//! The real Task Scheduler, with a task of a test name that is removed at the end. The
//! registration is called past the check of the folder, which no folder of a test passes.
//! Under Wine this proves that the calls are well formed and the definition is read, not
//! that real Windows starts the program at logon. On Windows it needs an administrator,
//! and the failure of the registration says so.

#![allow(clippy::unwrap_used)]

use std::path::Path;

use super::super::refusal::Registered;
use super::{delete, exists, register, registered};
use crate::{Autostart, PlatformError, TASK_NAME};

/// Removes the task also when an assertion fails.
struct Removed(String);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = delete(&self.0);
    }
}

#[test]
fn the_task_is_created_updated_and_removed() {
    let task = Removed(format!("{TASK_NAME}-test-{}", std::process::id()));
    let program = std::env::current_exe().unwrap();
    assert!(!exists(&task.0).unwrap());
    delete(&task.0).unwrap();
    register(&task.0, &program, 5).unwrap();
    assert!(exists(&task.0).unwrap());
    register(&task.0, &program, 0).unwrap();
    assert!(exists(&task.0).unwrap());
    delete(&task.0).unwrap();
    assert!(!exists(&task.0).unwrap());
}

/// Wine writes the definition anew without the command (seen with Wine 11.23), so there
/// the task is only known not to be that of the program. That real Windows gives the
/// command back is to be observed on Windows only, where this test asks for it.
#[test]
fn the_task_is_read_as_there_and_on_windows_with_its_program() {
    let task = Removed(format!("{TASK_NAME}-test-read-{}", std::process::id()));
    assert_eq!(registered(&task.0).unwrap(), Registered::Nothing);
    let windows = std::env::var_os("windir").unwrap();
    let wine = Path::new(&windows).join(r"system32\winecfg.exe").exists();
    let odd = Path::new(r"C:\Program Files\a & b's\x.exe");
    for program in [std::env::current_exe().unwrap().as_path(), odd] {
        register(&task.0, program, 5).unwrap();
        let expected = match wine {
            true => Registered::Other,
            false => Registered::Program(program.to_path_buf()),
        };
        assert_eq!(registered(&task.0).unwrap(), expected);
    }
}

/// Nothing of a test passes the check, under Wine or in the folder of a build.
#[test]
fn a_refusal_removes_the_task_written_before() {
    let task = Removed(format!("{TASK_NAME}-test-refused-{}", std::process::id()));
    let autostart = Autostart::named(&task.0).unwrap();
    let program = std::env::current_exe().unwrap();
    let refused = |error: &PlatformError| {
        matches!(
            error,
            PlatformError::OutsideProgramFiles(_) | PlatformError::UnprotectedProgram(_)
        )
    };
    register(&task.0, &program, 0).unwrap();
    let enabled = autostart.enable(&program, 0);
    assert!(enabled.as_ref().is_err_and(refused), "{enabled:?}");
    assert!(!exists(&task.0).unwrap());

    register(&task.0, &program, 0).unwrap();
    assert!(autostart.revoke_unless_protected(&program).unwrap());
    assert!(!exists(&task.0).unwrap());
    assert!(!autostart.revoke_unless_protected(&program).unwrap());
}
