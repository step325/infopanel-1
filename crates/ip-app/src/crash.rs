//! The report of an error nobody handles: a local file, with no telemetry. The original
//! sends these to the Sentry of its author (`App.xaml.cs:188-248`), which the fork must
//! not use.
//!
//! In the data folder of the elevated program a report is written under its rule about
//! links, and is always a new file.

use std::backtrace::Backtrace;
use std::cell::Cell;
use std::fs::{self, File};
use std::io::{self, Write};
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ip_dotnet::DateTimeValue;
use ip_store::DataDir;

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
/// were written in and, within one process, by the order they were written in. The one
/// called `written` stays whatever its name says: the clock may have gone back.
fn forget_old(data: &DataDir, folder: &Path, written: &str) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut reports: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_some_and(|name| name.starts_with("crash-") && name != written)
        })
        .collect();
    reports.sort();
    // One place is that of the report just written.
    for old in &reports[..reports.len().saturating_sub(KEPT - 1)] {
        if data.check_no_link(old).is_ok() {
            drop(fs::remove_file(old));
        }
    }
}

/// Makes the report at `path`, which nothing is at.
fn make_report(data: &DataDir, path: &Path, text: &str) -> io::Result<()> {
    data.prepare_write(path).map_err(io::Error::other)?;
    File::create_new(path)?.write_all(text.as_bytes())
}

/// Writes the report of `message` and says where it is.
fn write_report(data: &DataDir, folder: &Path, message: &str) -> String {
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
    match make_report(data, &folder.join(&name), &text) {
        Ok(()) => {
            forget_old(data, folder, &name);
            format!("report in {name}")
        }
        Err(error) => format!("no report: {error}"),
    }
}

fn report(data: &DataDir, folder: &Path, log: &Log, message: &str) {
    let where_it_is = write_report(data, folder, message);
    log.write(Level::Fatal, "crash", &format!("{message}; {where_it_is}"));
}

/// What the hook does with a panic of this thread.
#[derive(Default)]
enum Watch {
    /// Nobody catches it: it is reported in full.
    #[default]
    Uncaught,
    /// Whoever catches it tells the first one, and asks for a report of it or not.
    Caught { report: bool },
    /// The one caught was seen, its report, if asked for, where this says. Any other
    /// before [`caught`] returns is one nobody catches: in a `Drop` it ends the process.
    Seen(Option<String>),
}

thread_local! {
    static WATCH: Cell<Watch> = const { Cell::new(Watch::Uncaught) };
}

/// Runs `run` catching its panic, which the caller tells: the hook writes no line for the
/// first one and a report only if `report` asks for one, saying then where it is.
pub(crate) fn caught(
    report: bool,
    run: impl FnOnce(),
) -> (std::thread::Result<()>, Option<String>) {
    let before = WATCH.replace(Watch::Caught { report });
    let ran = panic::catch_unwind(AssertUnwindSafe(run));
    // It came back: the thread is not stuck, whatever it is asked to draw again.
    repeat::forget();
    let written = match WATCH.replace(before) {
        Watch::Seen(where_it_is) => where_it_is,
        _ => None,
    };
    (ran, written)
}

/// The work of the hook. `true` when the hook that was there before is to do its own.
pub(crate) fn on_panic(data: &DataDir, folder: &Path, log: &Log, message: &str) -> bool {
    match repeat::seen(message) {
        Repeat::New => {}
        // The first reports are those worth keeping.
        Repeat::Again => return false,
        Repeat::Stuck => {
            let why = format!("the same panic {} times in a row", repeat::REPEATS);
            let said = format!("{why}: the process is ended; {message}");
            log.write(Level::Fatal, "crash", &said);
            log.settle(repeat::LAST_WORDS);
            std::process::abort();
        }
    }
    match WATCH.take() {
        Watch::Caught { report } => {
            let written = report.then(|| write_report(data, folder, message));
            WATCH.set(Watch::Seen(written));
            false
        }
        other => {
            WATCH.set(other);
            report(data, folder, log, message);
            true
        }
    }
}

/// Reports in `folder`, of the data folder `data`, and in the log every panic of the
/// process that nobody catches, then lets the hook that was there do its own; see
/// [`caught`] for the others.
pub fn install(data: DataDir, folder: &Path, log: Log) {
    let folder = folder.to_path_buf();
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if on_panic(&data, &folder, &log, &said(info)) {
            before(info);
        }
    }));
}

mod repeat;
#[cfg(test)]
mod tests;

use repeat::Repeat;
