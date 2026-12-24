//! Whether a process number still names a run of this program.

use std::time::SystemTime;

#[cfg(not(windows))]
mod proc_fs;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

#[cfg(not(windows))]
use proc_fs as system;
#[cfg(windows)]
use windows as system;

#[cfg(windows)]
pub(crate) use windows::{image, opened};

/// Whether two program files are the same program: the same file name, in any case. The
/// original compares the process names (`App.xaml.cs:270-306`).
pub fn same_program(one: &str, other: &str) -> bool {
    let name = |path: &str| {
        let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
        name.to_lowercase()
    };
    !name(one).is_empty() && name(one) == name(other)
}

/// Whether the process `number` is a run of this program that had started by `written`.
/// A number read from a file can be that of a run that has ended, taken since by any
/// other process.
pub(crate) fn of_this_program_since(number: u32, written: SystemTime) -> bool {
    let Ok(own) = std::env::current_exe() else {
        return false;
    };
    let own = own.to_string_lossy();
    system::facts(number)
        .is_some_and(|(image, started)| same_program(&image, &own) && started <= written)
}
