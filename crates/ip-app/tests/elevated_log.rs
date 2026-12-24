//! The log of the elevated program: not written through a link or into a file that has
//! another name, told once, and never a reason to stop. The nearest tests are those of
//! `logging.rs`, on folders where nothing is judged. Symbolic and hard links of Linux;
//! those of Windows are to be observed on it.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Scratch, files};
use ip_app::logging::{Level, Limits, Log};
use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_store::DataDir;

const TODAY: &str = "logs/infopanel-20261224.log";

#[derive(Clone, Default)]
struct Console(Arc<Mutex<Vec<u8>>>);

impl Write for Console {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Writes three lines into the log of `data` and gives what the console was told, which
/// is nothing of the lines themselves.
fn written(data: &Path) -> String {
    let console = Console::default();
    let today = || DateTimeValue {
        year: 2026,
        month: 12,
        day: 24,
        hour: 9,
        minute: 0,
        second: 0,
        ticks: 0,
        day_of_week: DayOfWeek::Thursday,
        offset_minutes: 0,
    };
    let limits = Limits {
        max_bytes: 10_000,
        files: 2,
    };
    let log = Log::in_data(DataDir::strict(data), &data.join("logs"), limits)
        .with_clock(today)
        .echoing_into(Level::Fatal, console.clone());
    for line in ["one", "two", "three"] {
        log.info("test", line);
    }
    log.settle(Duration::from_secs(5));
    String::from_utf8(console.0.lock().unwrap().clone()).unwrap()
}

fn told_once(said: &str) {
    assert_eq!(said.matches("no log file").count(), 1, "{said:?}");
}

#[test]
fn a_folder_that_is_real_is_written_and_the_old_files_go() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    fs::create_dir_all(data.join("logs")).unwrap();
    for day in ["20260101", "20260102"] {
        fs::write(data.join(format!("logs/infopanel-{day}.log")), "old").unwrap();
    }
    assert_eq!(written(&data), "");
    let text = fs::read_to_string(data.join(TODAY)).unwrap();
    assert!(text.contains("one") && text.contains("three"), "{text}");
    assert_eq!(files(&data).len(), 2);
    // A second run goes on in the same file.
    assert_eq!(written(&data), "");
    let text = fs::read_to_string(data.join(TODAY)).unwrap();
    assert_eq!(text.matches("one").count(), 2);
}

#[test]
fn a_link_at_any_level_leaves_the_program_without_a_log_file() {
    for at in ["data", "data/logs", "data/logs/infopanel-20261224.log"] {
        let scratch = Scratch::new();
        let outside = scratch.path().join("outside");
        let file = outside.join("kept");
        fs::create_dir_all(&outside).unwrap();
        fs::write(&file, "kept").unwrap();
        let link = scratch.path().join(at);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let to = if at.ends_with(".log") {
            &file
        } else {
            &outside
        };
        symlink(to, &link).unwrap();
        let before = files(&outside);
        told_once(&written(&scratch.path().join("data")));
        assert_eq!(files(&outside), before, "{at}");
    }
}

/// A hard link is not seen as a link, and what is appended to it lands in the file of
/// its other name.
#[test]
fn a_log_file_that_has_another_name_is_not_written_into() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    fs::create_dir_all(data.join("logs")).unwrap();
    let outside = scratch.path().join("outside");
    fs::write(&outside, "kept").unwrap();
    fs::hard_link(&outside, data.join(TODAY)).unwrap();
    told_once(&written(&data));
    assert_eq!(fs::read_to_string(&outside).unwrap(), "kept");
}
