//! The real Task Scheduler, with a task of a test name that is removed at the end. Under
//! Wine this proves that the calls are well formed and the definition is read, not that
//! real Windows starts the program at logon. On Windows it needs an administrator, and
//! the failure of the registration says so.

#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::panic)]

use ip_platform::{Autostart, TASK_NAME};

/// Removes the task also when an assertion fails.
struct Removed(Autostart);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = self.0.disable();
    }
}

#[test]
fn the_task_is_created_updated_and_removed() {
    let name = format!("{TASK_NAME}-test-{}", std::process::id());
    let task = Removed(Autostart::named(&name).unwrap());
    let program = std::env::current_exe().unwrap();
    assert!(!task.0.is_enabled().unwrap());
    task.0.disable().unwrap();
    task.0.enable(&program, 5).unwrap();
    assert!(task.0.is_enabled().unwrap());
    task.0.enable(&program, 0).unwrap();
    assert!(task.0.is_enabled().unwrap());
    task.0.disable().unwrap();
    assert!(!task.0.is_enabled().unwrap());
}
