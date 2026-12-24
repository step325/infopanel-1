//! A refusal leaves no task behind: the one written before would still start, unasked
//! and elevated, what has just been refused. Nor does a task stay that starts another
//! program than the one that was checked.

use std::path::{Path, PathBuf};

use crate::PlatformError;

#[cfg(test)]
mod tests;

/// What the registered task starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Registered {
    /// There is no task.
    Nothing,
    /// One program, with nothing else.
    Program(PathBuf),
    /// Something that is not that.
    Other,
}

impl Registered {
    /// Whether the task starts `program`, whatever the case of the ASCII letters.
    fn starts(&self, program: &Path) -> bool {
        let wanted = program.as_os_str();
        matches!(self, Self::Program(found) if found.as_os_str().eq_ignore_ascii_case(wanted))
    }
}

/// The check of a program and the task that would start it.
pub(super) trait Scheduler {
    /// The path to start `program` with, if it may be started unasked.
    fn check(&self, program: &Path) -> Result<PathBuf, PlatformError>;
    /// Creates or updates the task.
    fn register(&self, program: &Path, delay_seconds: i32) -> Result<(), PlatformError>;
    /// Removes the task, if there is one.
    fn delete(&self) -> Result<(), PlatformError>;
    /// What the task starts.
    fn registered(&self) -> Result<Registered, PlatformError>;
}

fn remove(task: &impl Scheduler, refusal: PlatformError) -> Result<PlatformError, PlatformError> {
    match task.delete() {
        Ok(()) => Ok(refusal),
        Err(source) => Err(PlatformError::TaskNotRemoved {
            refusal: Box::new(refusal),
            source: Box::new(source),
        }),
    }
}

/// Writes the task for the checked path of `program`, or removes it: also when it cannot
/// be written, as the one written before may start something else.
pub(super) fn enable(
    task: &impl Scheduler,
    program: &Path,
    delay_seconds: i32,
) -> Result<(), PlatformError> {
    let checked = task.check(program);
    match checked.and_then(|resolved| task.register(&resolved, delay_seconds)) {
        Ok(()) => Ok(()),
        Err(failure) => Err(remove(task, failure)?),
    }
}

/// Removes the task when `program` is refused, and tells whether there was one. When it
/// passes, a task that is not known to start it is removed too, with `false`.
pub(super) fn revoke(task: &impl Scheduler, program: &Path) -> Result<bool, PlatformError> {
    let found = task.registered();
    if matches!(found, Ok(Registered::Nothing)) {
        return Ok(false);
    }
    match task.check(program) {
        Err(refusal) => {
            remove(task, refusal)?;
            found.map(|_| true)
        }
        Ok(resolved) => {
            if !found.as_ref().is_ok_and(|task| task.starts(&resolved)) {
                task.delete()?;
            }
            found.map(|_| false)
        }
    }
}
