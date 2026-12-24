//! The log viewer (`LogsViewModel.cs`). Nearest: `the_data_folder_is_opened`
//! (`settings_system.rs`), which opens a folder and reads nothing.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::fs;
use std::path::PathBuf;

use common::*;
use eframe::egui::OutputCommand;
use egui_kittest::kittest::Queryable;
use ip_ui::Page;

fn logs_page(dir: &TempDir, files: &[(&str, &str)]) -> (Ui, PathBuf) {
    let state = state(dir, &["One"]);
    let folder = state.store.dir().root().join("logs");
    fs::create_dir_all(&folder).unwrap();
    for (name, text) in files {
        fs::write(folder.join(name), text).unwrap();
    }
    (on_page(state, Page::Logs, Fake::default()), folder)
}

fn text(ui: &Ui) -> String {
    let role = eframe::egui::accesskit::Role::MultilineTextInput;
    ui.get_by_role_and_label(role, "Log")
        .value()
        .unwrap_or_default()
}

#[test]
fn the_log_is_shown_copied_and_read_again() {
    let dir = TempDir::new();
    let lines = "2024-12-24 10:00:00.000 +01:00 [INF] started\n";
    let other = ("other.log", "not a log of the program");
    let (mut ui, folder) = logs_page(&dir, &[("infopanel-20241224.log", lines), other]);
    assert_eq!(text(&ui), lines);
    assert!(!says(&ui, "Only the end of this log is shown"));
    ui.get_by_label("Copy to Clipboard").click();
    ui.step();
    let commands = &ui.output().platform_output.commands;
    assert!(commands.contains(&OutputCommand::CopyText(lines.to_owned())));
    fs::write(folder.join("infopanel-20241224.log"), "more\n").unwrap();
    click(&mut ui, "Refresh");
    assert_eq!(text(&ui), "more\n");
    click(&mut ui, "Open Folder");
    assert_eq!(
        ui.state().backend().opened_folders,
        std::slice::from_ref(&folder)
    );
    // A long log is shown from its end only, which is said, and is copied whole.
    let long = format!("FIRST LINE\n{}", "a line of the run\n".repeat(40_000));
    fs::write(folder.join("infopanel-20241224.log"), &long).unwrap();
    click(&mut ui, "Refresh");
    assert!(!text(&ui).contains("FIRST LINE"));
    assert!(says(&ui, "Only the end of this log is shown"));
    ui.get_by_label("Copy to Clipboard").click();
    ui.step();
    let commands = &ui.output().platform_output.commands;
    assert!(commands.contains(&OutputCommand::CopyText(long)));
}

#[test]
fn no_log_is_said() {
    let dir = TempDir::new();
    let (ui, _) = logs_page(&dir, &[]);
    assert_eq!(text(&ui), "No log file found.");
}

#[test]
fn the_page_reads_again_when_it_is_entered() {
    let dir = TempDir::new();
    let (mut ui, folder) = logs_page(&dir, &[("infopanel-1.log", "first\n")]);
    menu(&mut ui, "Home");
    fs::write(folder.join("infopanel-1.log"), "second\n").unwrap();
    menu(&mut ui, "Logs");
    assert_eq!(text(&ui), "second\n");
}
