//! The command line. The original has none besides `--plugin-host` (`Program.cs:18`),
//! which the Rust program does not need: its plugin host is a program of its own.

use std::ffi::OsString;
use std::path::PathBuf;

use thiserror::Error;

/// What `--help` writes.
pub const USAGE: &str = "\
infopanel-rs [command] [options]

Without a command the program runs and shows the active profiles.

Commands:
  --render-once <profile> <png>  draw a profile, by name or identifier, into a PNG
  --dump-sensors                 list the sensors and their values
  --list-devices                 list the USB, HID, serial and SCSI devices
  --version                      show the version
  --help                         show this text

Options:
  --data-dir <folder>            use this data folder
  --demo-sensors                 invented HWiNFO sensors, to try without HWiNFO
";

/// What the program is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Run and show the active profiles.
    Run,
    /// Draw a profile into a PNG and end.
    RenderOnce {
        /// Name or identifier.
        profile: String,
        /// The file to write.
        output: PathBuf,
    },
    /// List the sensors and end.
    DumpSensors,
    /// List the devices and end.
    ListDevices,
    /// Show the version.
    Version,
    /// Show the usage.
    Help,
}

/// The command line, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// What to do.
    pub command: Command,
    /// The data folder asked for, instead of the usual one.
    pub data_dir: Option<PathBuf>,
    /// Sensors of an invented PC instead of HWiNFO.
    pub demo_sensors: bool,
}

/// Why a command line is refused.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CliError {
    /// An argument nobody knows.
    #[error("unknown argument {0:?}")]
    Unknown(String),
    /// An argument without what has to follow it.
    #[error("{0} needs more after it")]
    MissingValue(&'static str),
    /// More than one command.
    #[error("only one command at a time")]
    TwoCommands,
}

type Arguments<'a> = dyn Iterator<Item = OsString> + 'a;

fn value(rest: &mut Arguments<'_>, of: &'static str) -> Result<OsString, CliError> {
    rest.next().ok_or(CliError::MissingValue(of))
}

fn command(name: &str, rest: &mut Arguments<'_>) -> Result<Command, CliError> {
    Ok(match name {
        "--render-once" => {
            let profile = value(rest, "--render-once")?;
            let output = value(rest, "--render-once")?;
            Command::RenderOnce {
                profile: profile.to_string_lossy().into_owned(),
                output: PathBuf::from(output),
            }
        }
        "--dump-sensors" => Command::DumpSensors,
        "--list-devices" => Command::ListDevices,
        "--version" => Command::Version,
        "--help" | "-h" | "/?" => Command::Help,
        other => return Err(CliError::Unknown(other.to_owned())),
    })
}

/// Reads the arguments that follow the name of the program.
pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Options, CliError> {
    let mut rest = arguments.into_iter();
    let mut asked = None;
    let mut data_dir = None;
    let mut demo_sensors = false;
    while let Some(argument) = rest.next() {
        match argument.to_string_lossy().as_ref() {
            "--data-dir" => data_dir = Some(PathBuf::from(value(&mut rest, "--data-dir")?)),
            "--demo-sensors" => demo_sensors = true,
            name => {
                let found = command(name, &mut rest)?;
                if asked.replace(found).is_some() {
                    return Err(CliError::TwoCommands);
                }
            }
        }
    }
    Ok(Options {
        command: asked.unwrap_or(Command::Run),
        data_dir,
        demo_sensors,
    })
}
