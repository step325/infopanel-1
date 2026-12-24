//! The command line.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use ip_app::cli::{CliError, Command, Options, parse};

fn read(line: &[&str]) -> Result<Options, CliError> {
    parse(line.iter().map(Into::into))
}

#[test]
fn without_arguments_the_program_runs() {
    let options = read(&[]).unwrap();
    assert_eq!(options.command, Command::Run);
    assert_eq!(options.data_dir, None);
    assert!(!options.demo_sensors);
}

#[test]
fn every_command_is_read() {
    let command = |line: &[&str]| read(line).unwrap().command;
    assert_eq!(command(&["--version"]), Command::Version);
    assert_eq!(command(&["--help"]), Command::Help);
    assert_eq!(command(&["--dump-sensors"]), Command::DumpSensors);
    assert_eq!(command(&["--list-devices"]), Command::ListDevices);
    let render = Command::RenderOnce {
        profile: "Profile 1".to_owned(),
        output: PathBuf::from("a.png"),
    };
    assert_eq!(command(&["--render-once", "Profile 1", "a.png"]), render);
}

#[test]
fn the_data_folder_and_the_demo_sensors_go_with_any_command() {
    let line = ["--data-dir", "d", "--dump-sensors", "--demo-sensors"];
    let options = read(&line).unwrap();
    assert_eq!(options.command, Command::DumpSensors);
    assert_eq!(options.data_dir, Some(PathBuf::from("d")));
    assert!(options.demo_sensors);
}

#[test]
fn a_wrong_line_is_refused() {
    let refused = |line: &[&str]| read(line).unwrap_err();
    assert_eq!(refused(&["--nope"]), CliError::Unknown("--nope".to_owned()));
    let value = CliError::MissingValue("--data-dir");
    assert_eq!(refused(&["--data-dir"]), value);
    let two = CliError::MissingValue("--render-once");
    assert_eq!(refused(&["--render-once", "a"]), two);
    assert_eq!(
        refused(&["--version", "--dump-sensors"]),
        CliError::TwoCommands
    );
}
