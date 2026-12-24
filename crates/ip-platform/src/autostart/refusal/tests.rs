//! What a refusal does to the task, with a made up check and scheduler. The real ones
//! are tried in `autostart/windows/tests.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};

use super::{Registered, Scheduler, enable, revoke};
use crate::PlatformError;
use crate::error::system;

/// A scheduler with at most one task, and a check that accepts what `resolved` says.
#[derive(Default)]
struct Fake {
    resolved: Option<PathBuf>,
    task: RefCell<Option<(PathBuf, i32)>>,
    stuck: bool,
    mute: bool,
    /// The task cannot be written.
    full: bool,
    /// The task starts something that is not one program.
    garbled: bool,
    checks: Cell<u32>,
}

impl Fake {
    fn refusing() -> Self {
        let fake = Self::default();
        *fake.task.borrow_mut() = Some(("old.exe".into(), 0));
        fake
    }
}

fn broken() -> PlatformError {
    system("remove the task")(io::Error::other("no"))
}

impl Scheduler for Fake {
    fn check(&self, program: &Path) -> Result<PathBuf, PlatformError> {
        self.checks.set(self.checks.get() + 1);
        let refused = || PlatformError::OutsideProgramFiles(program.to_path_buf());
        self.resolved.clone().ok_or_else(refused)
    }

    fn register(&self, program: &Path, delay_seconds: i32) -> Result<(), PlatformError> {
        if self.full {
            return Err(system("register the task")(io::Error::other("no")));
        }
        *self.task.borrow_mut() = Some((program.to_path_buf(), delay_seconds));
        Ok(())
    }

    fn delete(&self) -> Result<(), PlatformError> {
        if self.stuck {
            return Err(broken());
        }
        *self.task.borrow_mut() = None;
        Ok(())
    }

    fn registered(&self) -> Result<Registered, PlatformError> {
        if self.mute {
            return Err(broken());
        }
        let task = self.task.borrow();
        Ok(match task.as_ref() {
            None => Registered::Nothing,
            Some(_) if self.garbled => Registered::Other,
            Some((program, _)) => Registered::Program(program.clone()),
        })
    }
}

#[test]
fn the_task_starts_the_path_the_check_gives() {
    let fake = Fake {
        resolved: Some("resolved.exe".into()),
        ..Fake::default()
    };
    enable(&fake, Path::new("link.exe"), 7).unwrap();
    assert_eq!(*fake.task.borrow(), Some(("resolved.exe".into(), 7)));
}

#[test]
fn a_refusal_removes_the_task_and_is_returned() {
    let fake = Fake::refusing();
    let refused = enable(&fake, Path::new("a.exe"), 0);
    assert!(
        matches!(refused, Err(PlatformError::OutsideProgramFiles(_))),
        "{refused:?}"
    );
    assert_eq!(*fake.task.borrow(), None);
}

#[test]
fn a_refusal_whose_task_stays_says_both() {
    let mut fake = Fake::refusing();
    fake.stuck = true;
    for refused in [
        enable(&fake, Path::new("a.exe"), 0),
        revoke(&fake, Path::new("a.exe")).map(drop),
    ] {
        let Err(error @ PlatformError::TaskNotRemoved { .. }) = refused else {
            panic!("{refused:?}");
        };
        let said = error.to_string();
        assert!(
            said.contains("a.exe") && said.contains("remove the task"),
            "{said}"
        );
    }
}

#[test]
fn a_start_removes_the_task_of_a_program_that_is_refused() {
    let fake = Fake::refusing();
    assert!(revoke(&fake, Path::new("a.exe")).unwrap());
    assert_eq!(*fake.task.borrow(), None);
    // With no task there is nothing to judge: the walk of the folder is not run.
    let checks = fake.checks.get();
    assert!(!revoke(&fake, Path::new("a.exe")).unwrap());
    assert_eq!(fake.checks.get(), checks);
}

/// A start by a program that passes, with `task` as the program of the task.
fn accepted(task: &str) -> Fake {
    let fake = Fake {
        resolved: Some(r"C:\Program Files\a\a.exe".into()),
        ..Fake::default()
    };
    *fake.task.borrow_mut() = Some((task.into(), 3));
    fake
}

#[test]
fn a_start_leaves_the_task_that_starts_the_checked_program() {
    // Windows compares names without case.
    for task in [r"C:\Program Files\a\a.exe", r"c:\program files\A\A.EXE"] {
        let fake = accepted(task);
        assert!(!revoke(&fake, Path::new("a.exe")).unwrap());
        assert_eq!(*fake.task.borrow(), Some((task.into(), 3)), "{task}");
    }
}

/// The program that runs passes, but the logon would start another one, which nothing has
/// judged. It is removed, with nothing to say about the program that runs.
#[test]
fn a_start_removes_the_task_of_another_program() {
    let mut garbled = accepted(r"C:\Program Files\a\a.exe");
    garbled.garbled = true;
    for fake in [accepted(r"C:\tools\a\a.exe"), garbled] {
        assert!(!revoke(&fake, Path::new("a.exe")).unwrap());
        assert_eq!(*fake.task.borrow(), None);
    }
}

#[test]
fn a_task_of_another_program_that_cannot_be_removed_is_an_error() {
    let mut fake = accepted(r"C:\tools\a\a.exe");
    fake.stuck = true;
    assert!(revoke(&fake, Path::new("a.exe")).is_err());
}

/// What cannot be read is not known to start the checked program.
#[test]
fn a_task_that_cannot_be_read_is_removed() {
    let mut fake = accepted(r"C:\Program Files\a\a.exe");
    fake.mute = true;
    assert!(revoke(&fake, Path::new("a.exe")).is_err());
    assert_eq!(*fake.task.borrow(), None);
}

#[test]
fn a_task_that_cannot_be_written_leaves_none_behind() {
    let mut fake = accepted(r"C:\tools\a\a.exe");
    fake.full = true;
    let failed = enable(&fake, Path::new("a.exe"), 0);
    assert!(
        matches!(
            failed,
            Err(PlatformError::System {
                action: "register the task",
                ..
            })
        ),
        "{failed:?}"
    );
    assert_eq!(*fake.task.borrow(), None);
}

/// Not knowing whether the task is there is not knowing that it is not.
#[test]
fn a_refused_program_loses_the_task_even_if_it_cannot_be_looked_for() {
    let mut fake = Fake::refusing();
    fake.mute = true;
    assert!(revoke(&fake, Path::new("a.exe")).is_err());
    assert_eq!(*fake.task.borrow(), None);
}
