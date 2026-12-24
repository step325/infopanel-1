//! The report of an error nobody handles: a local file, with no telemetry. The original
//! sends these to the Sentry of its author (`App.xaml.cs:188-248`), which the fork must
//! not use.

use std::backtrace::Backtrace;
use std::cell::Cell;
use std::fs;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ip_dotnet::DateTimeValue;

use crate::logging::{Level, Log};

/// Reports kept, the newest.
const KEPT: usize = 10;

fn said(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let text = payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned());
    let text = text.or_else(|| payload.downcast_ref::<String>().cloned());
    let text = text.unwrap_or_else(|| "no message".to_owned());
    let place = info.location().map(ToString::to_string);
    format!("{text} at {}", place.unwrap_or_default())
}

fn stamp(time: DateTimeValue) -> String {
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        time.year, time.month, time.day, time.hour, time.minute, time.second
    )
}

/// Removes all but the newest reports of `folder`. Their names sort by the second they
/// were written in and, within one process, by the order they were written in.
fn forget_old(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut reports: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.starts_with("crash-"))
        })
        .collect();
    reports.sort();
    for old in &reports[..reports.len().saturating_sub(KEPT)] {
        drop(fs::remove_file(old));
    }
}

/// Writes the report of `message` and says where it is.
fn write_report(folder: &Path, message: &str) -> String {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    let text = format!(
        "infopanel-rs {}\nthread: {thread}\nerror: {message}\n\n{}\n",
        env!("CARGO_PKG_VERSION"),
        Backtrace::force_capture()
    );
    let name = format!(
        "crash-{}-{}-{:06}.log",
        stamp(crate::clock::local_now()),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    // Best effort: a failure here has nowhere to go but the log.
    let written = fs::create_dir_all(folder).and_then(|()| fs::write(folder.join(&name), text));
    forget_old(folder);
    match written {
        Ok(()) => format!("report in {name}"),
        Err(error) => format!("no report: {error}"),
    }
}

fn report(folder: &Path, log: &Log, message: &str) {
    let where_it_is = write_report(folder, message);
    log.write(Level::Fatal, "crash", &format!("{message}; {where_it_is}"));
}

/// What the hook does with a panic of this thread.
#[derive(Default)]
enum Watch {
    /// Nobody catches it: it is reported in full.
    #[default]
    Uncaught,
    /// Whoever catches it tells it, and asks for a report or not.
    Caught { report: bool },
    /// It was caught and its report is where this says.
    Reported(String),
}

thread_local! {
    static WATCH: Cell<Watch> = const { Cell::new(Watch::Uncaught) };
}

/// Runs `run` catching its panic, which the caller tells: the hook writes no line for it
/// and a report only if `report` asks for one, saying then where it is.
pub(crate) fn caught(
    report: bool,
    run: impl FnOnce(),
) -> (std::thread::Result<()>, Option<String>) {
    let before = WATCH.replace(Watch::Caught { report });
    let ran = panic::catch_unwind(AssertUnwindSafe(run));
    let written = match WATCH.replace(before) {
        Watch::Reported(where_it_is) => Some(where_it_is),
        _ => None,
    };
    (ran, written)
}

/// The work of the hook. `true` when the hook that was there before is to do its own.
pub(crate) fn on_panic(folder: &Path, log: &Log, message: &str) -> bool {
    match WATCH.take() {
        Watch::Uncaught => {
            report(folder, log, message);
            return true;
        }
        Watch::Caught { report: true } => {
            WATCH.set(Watch::Reported(write_report(folder, message)));
        }
        other => WATCH.set(other),
    }
    false
}

/// Reports in `folder` and in the log every panic of the process that nobody catches,
/// then lets the hook that was there do its own; see [`caught`] for the others.
pub fn install(folder: &Path, log: Log) {
    let folder = folder.to_path_buf();
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if on_panic(&folder, &log, &said(info)) {
            before(info);
        }
    }));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::fs;
    use std::path::PathBuf;

    use super::{KEPT, report};
    use crate::logging::Log;

    fn scratch(name: &str) -> PathBuf {
        let target = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/tmp");
        let folder = PathBuf::from(target).join(format!("{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&folder));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// Far more than are kept, most in the same second; one has a name of the form
    /// written before.
    #[test]
    fn the_newest_reports_are_those_kept_even_within_a_second() {
        let folder = scratch("crash-newest");
        fs::write(folder.join("crash-19990101-000000-1-9.log"), "old").unwrap();
        for number in 0..3 * KEPT {
            report(&folder, &Log::silent(), &format!("panic number {number}."));
        }
        let entries = fs::read_dir(&folder).unwrap();
        let texts: Vec<String> = entries
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect();
        assert_eq!(texts.len(), KEPT);
        for number in 2 * KEPT..3 * KEPT {
            let wanted = format!("panic number {number}.");
            assert!(texts.iter().any(|text| text.contains(&wanted)), "{wanted}");
        }
        drop(fs::remove_dir_all(&folder));
    }
}
