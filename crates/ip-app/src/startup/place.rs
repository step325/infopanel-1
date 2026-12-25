//! The current folder of the process, which the original makes that of the program
//! (`App.xaml.cs:314`): a shortcut may start it in a folder of the user, where an
//! elevated program would look for the libraries loaded by name.

use std::io;
use std::path::Path;

use super::SOURCE;
use crate::logging::Log;

/// Makes `program` the current folder, or says in the log why not: the program goes on.
/// Every path of the command line is to be absolute by now ([`super::folders`]).
pub(crate) fn work_beside(program: &Path, log: &Log) {
    if let Err(error) = work_in(program) {
        not_changed(&error, log);
    }
}

/// Says in the log why the current folder is not that of the program.
pub(crate) fn not_changed(error: &io::Error, log: &Log) {
    log.warning(SOURCE, &format!("current folder not changed: {error}"));
}

/// [`work_beside`] where there is no log yet: the error is for the caller to keep.
pub(crate) fn work_in(program: &Path) -> io::Result<()> {
    std::env::set_current_dir(program)
}

#[cfg(test)]
mod tests;
