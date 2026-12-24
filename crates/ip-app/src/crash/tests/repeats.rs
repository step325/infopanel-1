//! The same panic over and over on one thread: nothing is left to do but to end. The
//! nearest test, that of a second panic in a `Drop`, sees it end by itself on Linux.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::{Command, Stdio};

use super::{plain, scratch, texts};
use crate::crash::{caught, install};
use crate::logging::{Limits, Log};

const CASE: &str = "IP_TEST_REPEAT_CASE";
const FOLDER: &str = "IP_TEST_REPEAT_FOLDER";
/// More than the 20 that end the process.
const TIMES: u32 = 30;

/// The process under test: it says whether it got to the end.
fn repeat(case: &str, folder: &Path) {
    let log = Log::to_folder(folder, Limits::default());
    install(plain(folder), folder, log);
    for round in 0..TIMES {
        match case {
            // Whoever caught it: the panic comes back at once, as from a `Drop` that
            // is run again.
            "stuck" => drop(catch_unwind(AssertUnwindSafe(|| panic!("over and over")))),
            "different" => drop(catch_unwind(AssertUnwindSafe(|| panic!("panic {round}")))),
            // As the drawing does: each one is caught and the program goes on.
            _ => drop(caught(false, || panic!("over and over"))),
        }
    }
}

#[test]
fn the_same_panic_twenty_times_in_a_row_ends_the_process() {
    if let (Ok(case), Ok(folder)) = (std::env::var(CASE), std::env::var(FOLDER)) {
        repeat(&case, Path::new(&folder));
        return;
    }
    let this = "crash::tests::repeats::the_same_panic_twenty_times_in_a_row_ends_the_process";
    for (case, survives) in [("stuck", false), ("different", true), ("caught", true)] {
        let folder = scratch(&format!("crash-repeats-{case}"));
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", this, "--test-threads=1"])
            .env(CASE, case)
            .env(FOLDER, &folder)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(child.status.success(), survives, "{case}");
        let log = texts(&folder, "infopanel-").concat();
        let ending = log
            .lines()
            .any(|line| line.contains("[FTL]") && line.contains("20 times in a row"));
        assert_eq!(ending, !survives, "{case}: {log}");
        if !survives {
            // The first one is reported, the rest would push it out.
            assert_eq!(texts(&folder, "crash-").len(), 1, "{case}");
        }
        drop(std::fs::remove_dir_all(&folder));
    }
}
