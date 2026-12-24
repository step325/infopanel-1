#![allow(clippy::panic, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ip_store::DataDir;

use super::{KEPT, caught, install, make_report, report};
use crate::logging::{Limits, Log};

/// A folder of reports where nothing is judged.
fn plain(folder: &Path) -> DataDir {
    DataDir::new(folder)
}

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
        report(
            &plain(&folder),
            &folder,
            &Log::silent(),
            &format!("panic number {number}."),
        );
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

/// The files of `folder` whose name starts with `prefix`, in one text each.
fn texts(folder: &Path, prefix: &str) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap());
    let of_kind = entries.filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix));
    of_kind
        .map(|entry| fs::read_to_string(entry.path()).unwrap())
        .collect()
}

/// The clock went back: every report there is has a later name than the new one.
#[test]
fn the_report_just_written_is_kept_even_if_all_the_others_are_dated_after_it() {
    let folder = scratch("crash-clock");
    for number in 0..KEPT {
        let later = format!("crash-29990101-0000{number:02}-1-000000.log");
        fs::write(folder.join(later), "later").unwrap();
    }
    report(&plain(&folder), &folder, &Log::silent(), "the new one.");
    let found = texts(&folder, "crash-");
    assert_eq!(found.len(), KEPT);
    assert!(found.iter().any(|text| text.contains("the new one.")));
    drop(fs::remove_dir_all(&folder));
}

/// A file already at the name, which can be a hard link of a user, is not written into.
#[test]
fn a_report_is_always_a_new_file() {
    let folder = scratch("crash-new");
    let taken = folder.join("crash-taken.log");
    fs::write(&taken, "kept").unwrap();
    assert!(make_report(&plain(&folder), &taken, "new").is_err());
    assert_eq!(fs::read_to_string(&taken).unwrap(), "kept");
    drop(fs::remove_dir_all(&folder));
}

/// In the elevated program a report is written under the rule about links, and is
/// always a new file. Seen with symbolic links of Linux.
#[cfg(unix)]
#[test]
fn a_report_is_not_written_through_a_link() {
    use std::os::unix::fs::symlink;

    use super::{forget_old, write_report};

    let folder = scratch("crash-link");
    let outside = folder.join("outside");
    let data = DataDir::strict(folder.join("data"));
    fs::create_dir_all(&outside).unwrap();
    fs::create_dir_all(data.root()).unwrap();
    symlink(&outside, data.root().join("logs")).unwrap();
    let said = write_report(&data, &data.root().join("logs"), "through the link.");
    assert!(said.starts_with("no report:"), "{said}");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    // Nor are old reports removed from where it leads.
    for number in 0..=KEPT {
        let old = format!("crash-19990101-0000{number:02}-1-000000.log");
        fs::write(outside.join(old), "not ours").unwrap();
    }
    forget_old(&data, &data.root().join("logs"), "");
    assert_eq!(texts(&outside, "crash-").len(), KEPT + 1);
    // And a real folder takes it.
    fs::remove_file(data.root().join("logs")).unwrap();
    let said = write_report(&data, &data.root().join("logs"), "in its place.");
    assert!(said.starts_with("report in crash-"), "{said}");
    assert_eq!(texts(&data.root().join("logs"), "crash-").len(), 1);
    drop(fs::remove_dir_all(&folder));
}

const DIE_IN: &str = "IP_TEST_DIE_IN";
const DIE_WITH_REPORT: &str = "IP_TEST_DIE_WITH_REPORT";

/// A panic in a `Drop` while a caught one unwinds ends the process.
fn die(folder: &Path, report: bool) {
    struct Again;
    impl Drop for Again {
        fn drop(&mut self) {
            panic!("second panic");
        }
    }
    // The MSVC build under Wine does not abort there: it runs the `Drop` again and again
    // (to be observed on Windows). The hook that was there ends the process then.
    if cfg!(windows) {
        std::panic::set_hook(Box::new(|info| {
            if info.payload().downcast_ref::<&str>() == Some(&"second panic") {
                std::process::exit(3);
            }
        }));
    }
    let log = Log::to_folder(folder, Limits::default());
    install(plain(folder), folder, log);
    drop(caught(report, || {
        let _again = Again;
        panic!("first panic");
    }));
}

/// Runs itself again as the process that dies: the hook is that of the whole process.
#[test]
fn a_second_panic_while_a_caught_one_unwinds_is_reported_by_the_process_it_ends() {
    if let (Ok(folder), Ok(report)) = (std::env::var(DIE_IN), std::env::var(DIE_WITH_REPORT)) {
        die(Path::new(&folder), report == "true");
        return;
    }
    let this = "crash::tests::\
                a_second_panic_while_a_caught_one_unwinds_is_reported_by_the_process_it_ends";
    for report in ["true", "false"] {
        let folder = scratch(&format!("crash-twice-{report}"));
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", this, "--test-threads=1"])
            .env(DIE_IN, &folder)
            .env(DIE_WITH_REPORT, report)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!child.status.success(), "report {report}");
        let reports = texts(&folder, "crash-");
        let second = reports
            .iter()
            .any(|text| text.contains("error: second panic"));
        assert!(second, "report {report}: {reports:?}");
        let log = texts(&folder, "infopanel-").concat();
        let line = log
            .lines()
            .any(|line| line.contains("[FTL]") && line.contains("second panic"));
        assert!(line, "report {report}: {log}");
        drop(fs::remove_dir_all(&folder));
    }
}
