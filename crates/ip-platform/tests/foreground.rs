//! What the profiles bound to a program need from the system: the name of a process and
//! the list to pick from. The table is observed with tools/oracle/hotkeys, which runs
//! `ForegroundAppMonitor.cs`; which profiles are shown is tried against it by
//! `ip-editor/tests/oracle_programs.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use ip_platform::{POLL_INTERVAL, picker_names, process_name};

const TABLE: &str = include_str!("data/foreground.tsv");

fn rows(kind: &str) -> Vec<Vec<String>> {
    let plain = |cell: &&str| cell.replace("\\t", "\t").replace("\\a", "\u{a0}");
    TABLE
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[0] == kind)
        .map(|cells| cells[1..].iter().map(plain).collect())
        .collect()
}

/// Observed for the paths with `/`; with `\` as Windows writes them it is deduced.
#[test]
fn the_name_of_a_process_is_the_file_name_without_extension() {
    for row in rows("process") {
        assert_eq!(process_name(&row[0]), row[1], "{row:?}");
        assert_eq!(process_name(&row[0].replace('/', "\\")), row[1], "{row:?}");
    }
    assert_eq!(process_name("C:tool.exe"), "tool");
}

/// Observed: unique without case, the first spelling kept, ordered without case.
#[test]
fn the_list_of_processes_is_that_of_the_picker() {
    let running: Vec<String> = rows("running").iter().map(|r| r[0].clone()).collect();
    let expected: Vec<String> = rows("picker").iter().map(|r| r[0].clone()).collect();
    assert_eq!(picker_names(running), expected);
    assert_eq!(POLL_INTERVAL.as_millis(), 800);
}
