//! The profiles bound to a program: which are shown for a foreground program, the name
//! of a process and the list to pick from. The table is observed with
//! tools/oracle/hotkeys, which runs `ForegroundAppMonitor.cs`.

#![allow(clippy::unwrap_used, clippy::panic)]

use ip_model::{Guid, Profile};
use ip_platform::{POLL_INTERVAL, picker_names, process_name, shown_profiles};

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

fn profiles() -> Vec<(String, Profile)> {
    let made = |(at, row): (usize, Vec<String>)| {
        let guid = format!("00000000-0000-0000-0000-{at:012}");
        let profile = Profile {
            guid: guid.parse().unwrap(),
            active: row[1] == "1",
            trigger_process_names: Some(row[2].clone()).filter(|text| text != "\\N"),
            ..Profile::default()
        };
        (row[0].clone(), profile)
    };
    rows("profile").into_iter().enumerate().map(made).collect()
}

fn names(all: &[(String, Profile)], shown: &[Guid]) -> String {
    let name = |guid: &Guid| &all.iter().find(|(_, p)| p.guid == *guid).unwrap().0;
    shown
        .iter()
        .map(name)
        .cloned()
        .collect::<Vec<_>>()
        .join(",")
}

#[test]
fn the_profiles_shown_are_those_of_the_original() {
    let all = profiles();
    let only: Vec<Profile> = all.iter().map(|(_, p)| p.clone()).collect();
    let cases = rows("shown");
    assert!(cases.len() > 40);
    for row in cases {
        let foreground = Some(row[0].as_str()).filter(|name| *name != "\\N");
        let shown = shown_profiles(&only, true, row[1] == "1", foreground);
        assert_eq!(names(&all, &shown), row[2], "{row:?}");
    }
}

/// Deduced: switched off, every active profile is shown
/// (`ForegroundAppMonitor.cs:152-178`); the loop of the original, still running for a
/// moment, would close those bound to a program (`:34-39`).
#[test]
fn switched_off_every_active_profile_is_shown() {
    let only: Vec<Profile> = profiles().into_iter().map(|(_, p)| p).collect();
    let active: Vec<Guid> = only.iter().filter(|p| p.active).map(|p| p.guid).collect();
    assert_eq!(shown_profiles(&only, false, true, Some("chrome")), active);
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
