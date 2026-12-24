//! The data folder of the elevated program, and links a user makes to lead its writes
//! elsewhere: the start is refused and nothing is written outside it. The folders are
//! those of Windows, made up, with symbolic links; junctions are to be observed on it.
//! The nearest tests are those of `startup.rs`, on folders where nothing is judged.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;
mod elevated_machine;
mod windows_fake;

use std::fs;
use std::os::unix::fs::symlink;

use common::files;
use elevated_machine::{PROFILE, machine};
use ip_app::AppError;
use ip_model::Guid;
use ip_store::StoreError;

fn refused_at(result: Result<(), AppError>, at: &std::path::Path) {
    match result {
        Err(AppError::Store(StoreError::LinkInTheWay(found))) => assert_eq!(found, at),
        other => panic!("{other:?}"),
    }
}

/// The three ways of the review, then the data folder itself: each level is judged.
#[test]
fn a_link_on_the_way_of_the_upgrade_stops_the_start_and_nothing_goes_outside() {
    let profile = format!("assets/{}", Guid::from_bytes(PROFILE));
    let plugin = format!("all/infopanel-rs/plugins/{}", Guid::from_bytes(PROFILE));
    for (path, to) in [
        (profile.as_str(), "program"),
        (profile.as_str(), plugin.as_str()),
        ("assets", "all/infopanel-rs/plugins"),
    ] {
        let machine = machine();
        let link = machine.lead(path, to);
        let before = machine.outside();
        refused_at(machine.start(), &link);
        assert_eq!(machine.outside(), before, "{path} to {to}");
        let settings = fs::read_to_string(machine.data("settings.xml")).unwrap();
        assert!(settings.contains("<Version>114</Version>"), "{settings}");
    }
    let machine = machine();
    let elsewhere = machine.scratch.path().join("moved");
    fs::rename(&machine.folders.data, &elsewhere).unwrap();
    symlink(&elsewhere, &machine.folders.data).unwrap();
    let before = files(&elsewhere);
    refused_at(machine.start(), &machine.folders.data);
    assert_eq!(files(&elsewhere), before);
}

/// The tidying of the start refuses too, and stops the program as the upgrade does.
#[test]
fn a_link_met_while_tidying_stops_the_program() {
    for path in ["trash", "profiles"] {
        let machine = machine();
        if path == "profiles" {
            fs::remove_dir_all(machine.data(path)).unwrap();
        }
        let link = machine.lead(path, "program");
        let before = machine.outside();
        refused_at(machine.run(), &link);
        assert_eq!(machine.outside(), before, "{path}");
    }
}

/// Without a log file the program goes on; the log is not written through the link.
#[test]
fn the_program_runs_without_a_log_where_the_log_folder_is_a_link() {
    let machine = machine();
    machine.lead("logs", "program");
    machine.run().unwrap();
    assert!(files(&machine.scratch.path().join("program")).is_empty());
}

/// The commands write the log of the data folder under the same rule.
#[test]
fn a_command_writes_no_log_through_a_link() {
    let machine = machine();
    machine.lead("logs", "program");
    let png = machine.scratch.path().join("out.png");
    let done = ip_app::tools::render_once(&machine.wiring(), "Nope", &png, &mut Vec::new());
    assert!(done.is_err());
    assert!(files(&machine.scratch.path().join("program")).is_empty());
    // The same line, where the folder is a real one, is written.
    fs::remove_file(machine.data("logs")).unwrap();
    let done = ip_app::tools::render_once(&machine.wiring(), "Nope", &png, &mut Vec::new());
    assert!(done.is_err());
    assert!(common::logged(&machine.folders.logs).contains("Nope"));
}
