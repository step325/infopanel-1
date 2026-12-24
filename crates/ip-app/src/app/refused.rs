//! The program whose environment could not be rebuilt: it ends without doing anything,
//! as what it would start could be chosen by others.

use std::ffi::OsString;
use std::io::Write;

use ip_platform::PlatformError;

use super::run_cli;
use crate::cli::{Command, parse};

/// Does what the command line asks, as [`run_cli`], if the environment was rebuilt;
/// otherwise says why and gives 1. `hardened` is what
/// [`ip_platform::harden_environment`] answered, at the very start.
pub fn run_hardened(
    hardened: Result<(), PlatformError>,
    arguments: impl IntoIterator<Item = OsString>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    match hardened {
        Ok(()) => run_cli(arguments, out, err),
        Err(error) => refused(&error, arguments, err, crate::system::notify),
    }
}

fn refused(
    error: &PlatformError,
    arguments: impl IntoIterator<Item = OsString>,
    err: &mut dyn Write,
    notify: impl FnOnce(&str),
) -> u8 {
    let message = format!("infopanel-rs cannot start safely, nothing was started: {error}");
    // Nothing to do if the console is gone.
    let _ = writeln!(err, "{message}");
    // Started at logon or with a double click, there is no console to read it in.
    if parse(arguments).is_ok_and(|options| options.command == Command::Run) {
        notify(&message);
    }
    1
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use ip_platform::PlatformError;

    use super::refused;

    #[test]
    fn a_box_says_why_only_when_the_program_itself_was_started() {
        for (line, boxes) in [(vec![], 1), (vec!["--version"], 0), (vec!["--bad"], 0)] {
            let mut shown = Vec::new();
            let mut err = Vec::new();
            let line = line.into_iter().map(OsString::from);
            let error = PlatformError::NoProgramData;
            let code = refused(&error, line, &mut err, |text| shown.push(text.to_owned()));
            assert_eq!((code, shown.len()), (1, boxes));
            let said = String::from_utf8_lossy(&err);
            assert!(said.contains("ProgramData"), "{said}");
            assert!(shown.iter().all(|text| said.contains(text.as_str())));
        }
    }
}
