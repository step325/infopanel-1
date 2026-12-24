//! The file and the start of a process, from `/proc`.

use std::fs;
use std::time::{Duration, SystemTime};

/// Ticks in a second of the times of `/proc`: `USER_HZ`, 100 on the machines Linux runs
/// on here whatever the rate of the kernel.
const TICKS: u64 = 100;
/// What Linux adds to the path of a program whose file was taken away, as by an update.
const DELETED: &str = " (deleted)";

/// The 22nd field of `/proc/<pid>/stat`, counted after the name, which may hold spaces
/// and parentheses.
fn start_ticks(stat: &str) -> Option<u64> {
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(19)?.parse().ok()
}

/// The moment the system started, in whole seconds, from `/proc/stat`.
fn boot_seconds(stat: &str) -> Option<u64> {
    let line = stat.lines().find_map(|line| line.strip_prefix("btime "))?;
    line.trim().parse().ok()
}

/// The file of the program the process runs and when it started, at most a second early.
pub(super) fn facts(number: u32) -> Option<(String, SystemTime)> {
    let image = fs::read_link(format!("/proc/{number}/exe")).ok()?;
    let image = image.to_string_lossy();
    let image = image.strip_suffix(DELETED).unwrap_or(&image).to_owned();
    let ticks = start_ticks(&fs::read_to_string(format!("/proc/{number}/stat")).ok()?)?;
    let boot = boot_seconds(&fs::read_to_string("/proc/stat").ok()?)?;
    let since = Duration::from_secs(boot) + Duration::from_millis(ticks * (1000 / TICKS));
    Some((image, SystemTime::UNIX_EPOCH + since))
}

#[cfg(test)]
mod tests {
    use super::{boot_seconds, start_ticks};

    #[test]
    fn the_start_is_read_past_a_name_with_spaces_and_parentheses() {
        let fields: Vec<String> = (3..=24).map(|field| field.to_string()).collect();
        let stat = format!("77 (a) b (c) {}", fields.join(" "));
        assert_eq!(start_ticks(&stat), Some(22));
        assert_eq!(start_ticks("77 (short) S 1 2"), None);
        assert_eq!(
            boot_seconds("cpu 1 2\nbtime 1700000000\n"),
            Some(1_700_000_000)
        );
        assert_eq!(boot_seconds("cpu 1 2\n"), None);
    }
}
