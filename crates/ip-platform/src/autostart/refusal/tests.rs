//! What a refusal does to the task, with a made up check and scheduler. The real ones
//! are tried in `autostart/windows/tests.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::io;
use std::path::{Path, PathBuf};

use super::{Scheduler, enable, revoke};
use crate::PlatformError;
use crate::error::system;

/// A scheduler with at most one task, and a check that accepts what `resolved` says.
#[derive(Default)]
struct Fake {
    resolved: Option<PathBuf>,
    task: RefCell<Option<(PathBuf, i32)>>,
    stuck: bool,
    mute: bool,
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

    fn exists(&self) -> Result<bool, PlatformError> {
        if self.mute {
            return Err(broken());
        }
        Ok(self.task.borrow().is_some())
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

#[test]
fn a_start_leaves_the_task_of_a_program_that_is_accepted() {
    let mut fake = Fake::refusing();
    fake.resolved = Some("a.exe".into());
    assert!(!revoke(&fake, Path::new("a.exe")).unwrap());
    assert_eq!(*fake.task.borrow(), Some(("old.exe".into(), 0)));
}

/// Not knowing whether the task is there is not knowing that it is not.
#[test]
fn a_refused_program_loses_the_task_even_if_it_cannot_be_looked_for() {
    let mut fake = Fake::refusing();
    fake.mute = true;
    assert!(revoke(&fake, Path::new("a.exe")).is_err());
    assert_eq!(*fake.task.borrow(), None);
}
