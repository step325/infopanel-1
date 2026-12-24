//! Whether a process number still names a run of this program.

use std::time::{Duration, SystemTime};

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

/// How far the time of a file may lag behind that of the start of a process made just
/// before it was written: the two are not read from the clock in the same way, and the
/// time of a file moves in steps of some milliseconds (seen under Wine).
const CLOCKS_APART: Duration = Duration::from_secs(1);

/// Whether a process that `started` then was there when a file was `written`.
fn was_there(started: SystemTime, written: SystemTime) -> bool {
    written
        .checked_add(CLOCKS_APART)
        .is_some_and(|latest| started <= latest)
}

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
        .is_some_and(|(image, started)| same_program(&image, &own) && was_there(started, written))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::was_there;

    #[test]
    fn a_process_was_there_if_it_started_before_the_file_give_or_take_a_step_of_the_clock() {
        let written = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        for (early, there) in [(true, true), (false, false)] {
            let apart = Duration::from_secs(60);
            let started = if early {
                written - apart
            } else {
                written + apart
            };
            assert_eq!(was_there(started, written), there, "{early}");
        }
        assert!(was_there(written + Duration::from_millis(20), written));
        assert!(!was_there(written + Duration::from_secs(2), written));
    }
}
