//! A refusal leaves no task behind: the one written before would still start, unasked
//! and elevated, what has just been refused.

use std::path::{Path, PathBuf};

use crate::PlatformError;

#[cfg(test)]
mod tests;

/// The check of a program and the task that would start it.
pub(super) trait Scheduler {
    /// The path to start `program` with, if it may be started unasked.
    fn check(&self, program: &Path) -> Result<PathBuf, PlatformError>;
    /// Creates or updates the task.
    fn register(&self, program: &Path, delay_seconds: i32) -> Result<(), PlatformError>;
    /// Removes the task, if there is one.
    fn delete(&self) -> Result<(), PlatformError>;
    /// Whether the task is there.
    fn exists(&self) -> Result<bool, PlatformError>;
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

/// Writes the task for the checked path of `program`, or removes it.
pub(super) fn enable(
    task: &impl Scheduler,
    program: &Path,
    delay_seconds: i32,
) -> Result<(), PlatformError> {
    match task.check(program) {
        Ok(resolved) => task.register(&resolved, delay_seconds),
        Err(refusal) => Err(remove(task, refusal)?),
    }
}

/// Removes the task when `program` is refused, and tells whether there was one.
pub(super) fn revoke(task: &impl Scheduler, program: &Path) -> Result<bool, PlatformError> {
    let there = task.exists();
    if matches!(there, Ok(false)) {
        return Ok(false);
    }
    let Err(refusal) = task.check(program) else {
        return Ok(false);
    };
    remove(task, refusal)?;
    there
}
