//! The real Task Scheduler, with a task of a test name that is removed at the end. The
//! registration is called past the check of the folder, which no folder of a test passes.
//! Under Wine this proves that the calls are well formed and the definition is read, not
//! that real Windows starts the program at logon. On Windows it needs an administrator,
//! and the failure of the registration says so.

#![allow(clippy::unwrap_used)]

use super::{delete, exists, register};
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
