//! The helper process and the threads that read what it writes.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{self, Child, ChildStdin, ExitStatus, Stdio};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use super::Command;
use super::pipe::{MAX_LINE, for_each_line};
use super::status::Shared;

/// File the helper is published as on Windows.
pub const HELPER_FILE_NAME: &str = "InfoPanel.Sensors.Libre.exe";

/// The folder of the program that holds its .NET executables, each in a folder of its own:
/// self-contained, they bring different copies of a few libraries of the runtime.
pub const DOTNET_FOLDER: &str = "dotnet";

/// The folder of the helper inside [`DOTNET_FOLDER`].
const HELPER_FOLDER: &str = "sensors";

/// How often an ending helper is looked at.
const REAP_STEP: Duration = Duration::from_millis(10);

/// What to run as the helper.
#[derive(Debug, Clone)]
pub struct HelperCommand {
    program: PathBuf,
    args: Vec<OsString>,
}

impl HelperCommand {
    /// The helper shipped with the program installed in `app_folder`.
    pub fn beside(app_folder: &Path) -> Self {
        let folder = app_folder.join(DOTNET_FOLDER).join(HELPER_FOLDER);
        Self::new(folder.join(HELPER_FILE_NAME))
    }

    /// The executable.
    pub fn program(&self) -> &Path {
        &self.program
    }

    /// Runs `program`, such as [`HELPER_FILE_NAME`].
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
        }
    }

    /// Adds an argument.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }
}

/// What the supervisor waits for: the helper's output and the requests of the service.
#[derive(Debug)]
pub(super) enum Event {
    Line { run: u64, text: String },
    Closed { run: u64 },
    Stop,
    Storage(bool),
}

/// A running helper.
pub(super) struct Helper {
    child: Child,
    input: Option<ChildStdin>,
    /// Kills the helper if this program ends without stopping it.
    #[cfg(windows)]
    _job: Option<super::windows::Job>,
}

impl Helper {
    /// Starts the process; its lines arrive as [`Event`]s marked with `run`.
    pub(super) fn spawn(
        command: &HelperCommand,
        run: u64,
        events: &Sender<Event>,
        shared: &Shared,
    ) -> io::Result<Self> {
        let mut process = process::Command::new(&command.program);
        process
            .args(&command.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        super::windows::hide_window(&mut process);
        let mut child = process.spawn()?;
        #[cfg(windows)]
        let job = super::windows::Job::holding(&child)
            .map_err(|error| shared.add_log(&format!("no job object: {error}")))
            .ok();
        let mut helper = Self {
            input: child.stdin.take(),
            child,
            #[cfg(windows)]
            _job: job,
        };
        if let Err(error) = helper.listen(run, events.clone(), shared.clone()) {
            helper.finish(Duration::ZERO);
            return Err(error);
        }
        Ok(helper)
    }

    fn listen(&mut self, run: u64, events: Sender<Event>, shared: Shared) -> io::Result<()> {
        if let Some(output) = self.child.stdout.take() {
            thread::Builder::new()
                .name("libre-output".to_owned())
                .spawn(move || {
                    for_each_line(output, MAX_LINE, |line| {
                        let Ok(text) = String::from_utf8(line.to_vec()) else {
                            return true;
                        };
                        events.send(Event::Line { run, text }).is_ok()
                    });
                    let _ = events.send(Event::Closed { run });
                })?;
        }
        if let Some(errors) = self.child.stderr.take() {
            thread::Builder::new()
                .name("libre-log".to_owned())
                .spawn(move || {
                    for_each_line(errors, MAX_LINE, |line| {
                        shared.add_log(&String::from_utf8_lossy(line));
                        true
                    });
                })?;
        }
        Ok(())
    }

    /// Writes a command. A failure means the helper is gone, which its output tells.
    pub(super) fn send(&mut self, command: &Command) {
        if let Some(input) = &mut self.input {
            let line = command.to_line() + "\n";
            let _ = input
                .write_all(line.as_bytes())
                .and_then(|()| input.flush());
        }
    }

    /// Closes the helper's input, gives it `patience` to leave and then kills it.
    pub(super) fn finish(&mut self, patience: Duration) -> Option<ExitStatus> {
        self.input = None;
        let start = Instant::now();
        while start.elapsed() < patience {
            if let Ok(Some(status)) = self.child.try_wait() {
                return Some(status);
            }
            thread::sleep(REAP_STEP);
        }
        // Killing a process that has already ended does nothing.
        let _ = self.child.kill();
        self.child.wait().ok()
    }
}
