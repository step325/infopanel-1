//! The report of an error nobody handles: a local file, with no telemetry. The original
//! sends these to the Sentry of its author (`App.xaml.cs:188-248`), which the fork must
//! not use.

use std::backtrace::Backtrace;
use std::fs;
use std::panic::{self, PanicHookInfo};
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

/// Removes all but the newest reports of `folder`; their names sort by age.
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

fn report(folder: &Path, log: &Log, message: &str) {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let thread = std::thread::current();
    let thread = thread.name().unwrap_or("unnamed");
    let text = format!(
        "infopanel-rs {}\nthread: {thread}\nerror: {message}\n\n{}\n",
        env!("CARGO_PKG_VERSION"),
        Backtrace::force_capture()
    );
    let name = format!(
        "crash-{}-{}-{}.log",
        stamp(crate::clock::local_now()),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    // Best effort: a failure here has nowhere to go but the log.
    let written = fs::create_dir_all(folder).and_then(|()| fs::write(folder.join(&name), text));
    let where_it_is = match written {
        Ok(()) => format!("report in {name}"),
        Err(error) => format!("no report: {error}"),
    };
    log.write(Level::Fatal, "crash", &format!("{message}; {where_it_is}"));
    forget_old(folder);
}

/// Reports every panic of the process in `folder` and in the log, then lets the hook
/// that was there do its own.
pub fn install(folder: &Path, log: Log) {
    let folder = folder.to_path_buf();
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        report(&folder, &log, &said(info));
        before(info);
    }));
}
