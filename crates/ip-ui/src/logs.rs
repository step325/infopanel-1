//! The log of the run (`LogsViewModel.cs`): the newest `infopanel-*.log` of the log
//! folder, from the start of the process on.

use std::fs::{self, File};
use std::io::{self, ErrorKind, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ip_store::DataDir;

use crate::text::logs as text;

/// Only the end of a long log is shown: the text box lays all of it out.
const SHOWN_BYTES: u64 = 512 * 1024;

/// What the data folder refuses, as an error of reading.
fn allowed(dir: &DataDir, path: &Path) -> io::Result<()> {
    dir.check_no_link(path).map_err(io::Error::other)
}

/// The newest log of the program in `folder`, of the data folder `dir`.
fn latest(dir: &DataDir, folder: &Path) -> io::Result<Option<PathBuf>> {
    allowed(dir, folder)?;
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let ours = |name: &str| name.starts_with("infopanel-") && name.ends_with(".log");
    let logs = entries.flatten().filter(|entry| {
        let name = entry.file_name();
        name.to_str().is_some_and(ours)
    });
    let dated = logs.filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry)));
    Ok(dated
        .max_by_key(|(at, _)| *at)
        .map(|(_, entry)| entry.path()))
}

/// The last `limit` bytes of a file, from the start of a line.
fn read(path: &Path, limit: u64) -> io::Result<String> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    // One byte more, to know whether the cut is between two lines.
    let skipped = length.saturating_sub(limit.saturating_add(1));
    file.seek(SeekFrom::Start(skipped))?;
    let mut bytes = Vec::new();
    file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
    let from = if skipped > 0 {
        let end = bytes.iter().position(|&byte| byte == b'\n');
        end.map_or(0, |end| end + 1)
    } else {
        0
    };
    Ok(String::from_utf8_lossy(&bytes[from..]).into_owned())
}

/// Days from 1970 to a date of the Gregorian calendar.
fn days(year: i64, month: i64, day: i64) -> i64 {
    // Years from March, so that the leap day is the last one.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let of_era_days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + of_era_days - 719_468
}

/// The unix time in milliseconds of a line that starts with `yyyy-MM-dd HH:mm:ss.fff
/// zzz`, the form of the log.
fn stamp(line: &str) -> Option<i64> {
    let head = line.get(..30)?.as_bytes();
    let form = b"0000-00-00 00:00:00.000 +00:00";
    let fits = head.iter().zip(form).all(|(&byte, &wanted)| match wanted {
        b'0' => byte.is_ascii_digit(),
        b'+' => byte == b'+' || byte == b'-',
        mark => byte == mark,
    });
    if !fits {
        return None;
    }
    let number = |from: usize, to: usize| {
        let digits = head[from..to].iter();
        digits.fold(0, |all, digit| all * 10 + i64::from(digit - b'0'))
    };
    let (month, day) = (number(5, 7), number(8, 10));
    let (hour, minute, second) = (number(11, 13), number(14, 16), number(17, 19));
    let real = (1..=12).contains(&month) && (1..=31).contains(&day);
    if !real || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let sign = if head[24] == b'-' { -1 } else { 1 };
    let offset = sign * (number(25, 27) * 60 + number(28, 30));
    let minutes = days(number(0, 4), month, day) * 1440 + hour * 60 + minute - offset;
    Some((minutes * 60 + second) * 1000 + number(20, 23))
}

/// The lines from the first one dated `since` or later; a line without a date goes with
/// the one before it.
fn session(log: &str, since: Option<SystemTime>) -> String {
    let since = since.and_then(|since| since.duration_since(UNIX_EPOCH).ok());
    let since = since.map(|since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX));
    let mut inside = since.is_none();
    let mut kept = String::new();
    for line in log.lines() {
        if let (Some(since), Some(at)) = (since, stamp(line)) {
            inside = at >= since;
        }
        if inside {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// The log as the page shows it.
pub(crate) struct Log {
    pub text: String,
    /// The run started before what is shown.
    pub cut: bool,
}

/// Whether `log` holds a line written before the run started.
fn reaches_back(log: &str, since: Option<SystemTime>) -> bool {
    let since = since.and_then(|since| since.duration_since(UNIX_EPOCH).ok());
    since.is_some_and(|since| {
        let mut dates = log.lines().filter_map(stamp);
        dates.any(|at| u128::try_from(at).is_ok_and(|at| at < since.as_millis()))
    })
}

fn within(dir: &DataDir, started: Option<SystemTime>, limit: u64) -> io::Result<Option<Log>> {
    let Some(path) = latest(dir, &dir.root().join("logs"))? else {
        return Ok(None);
    };
    // Nothing is read through a link: what is read is shown and can be copied.
    allowed(dir, &path)?;
    let long = fs::metadata(&path)?.len() > limit;
    let end = read(&path, limit)?;
    Ok(Some(Log {
        cut: long && !reaches_back(&end, started),
        text: session(&end, started),
    }))
}

fn shown(dir: &DataDir, started: Option<SystemTime>, limit: u64) -> Log {
    let said = |text| Log { text, cut: false };
    match within(dir, started, limit) {
        Ok(Some(log)) => log,
        Ok(None) => said(text::NO_LOG.to_owned()),
        Err(error) => said(text::failed(&error.to_string())),
    }
}

/// The text of the page: the end of a long log.
pub(crate) fn load(dir: &DataDir, started: Option<SystemTime>) -> Log {
    shown(dir, started, SHOWN_BYTES)
}

/// The whole run, read again for the clipboard.
pub(crate) fn whole(dir: &DataDir, started: Option<SystemTime>) -> String {
    shown(dir, started, u64::MAX).text
}

#[cfg(test)]
mod tests;
