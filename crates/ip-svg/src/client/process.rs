//! Running the helper once, within a time and a length of answer.

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use super::answer::{self, Answer};
use crate::helper::{FAMILY, OUT_OF_TIME};
use crate::protocol::{Picture, Request};

const TIMED_OUT: &str = "the SVG reader timed out";
const INVALID: &str = "the SVG reader gave an invalid answer";

/// How one helper is run.
pub(super) struct Run<'a> {
    pub(super) program: &'a Path,
    pub(super) family: Option<&'a str>,
    pub(super) limit: Duration,
}

impl Run<'_> {
    fn start(&self) -> Result<Child, String> {
        let mut command = Command::new(self.program);
        match self.family {
            Some(family) => command.env(FAMILY, family),
            None => command.env_remove(FAMILY),
        };
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // No console window flashes up for each picture.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        command.spawn().map_err(|error| match error.kind() {
            ErrorKind::NotFound => {
                format!("the SVG reader was not found: {}", self.program.display())
            }
            _ => format!("the SVG reader cannot be started: {error}"),
        })
    }

    /// What the helper answers to `bytes`.
    pub(super) fn draw(&self, bytes: &[u8], request: Request) -> Result<Picture, String> {
        let mut child = self.start()?;
        let drawn = self.collect(&mut child, bytes, request);
        // Neither a helper still running nor a zombie is left behind. Both calls only
        // fail for a process already collected.
        let _ = child.kill();
        let _ = child.wait();
        drawn
    }

    fn collect(
        &self,
        child: &mut Child,
        bytes: &[u8],
        request: Request,
    ) -> Result<Picture, String> {
        let deadline = Instant::now() + self.limit;
        let answer = talk(child, bytes, request)?;
        let answer = answer.recv_timeout(self.limit).map_err(|_| TIMED_OUT)?;
        if matches!(answer, Answer::Wrong) {
            return Err(INVALID.to_owned());
        }
        let status = ended(child, deadline)?;
        match (status.code(), answer) {
            (Some(0), Answer::Drawn(picture)) => Ok(picture),
            (Some(0), Answer::Refused(reason)) => Err(format!("the SVG reader: {reason}")),
            (Some(0), _) => Err(INVALID.to_owned()),
            (Some(OUT_OF_TIME), _) => Err(TIMED_OUT.to_owned()),
            _ => Err(format!("the SVG reader crashed ({status})")),
        }
    }
}

/// Feeds the helper and reads what it says, each on a thread of its own: a helper that
/// does not read, or never ends, must not block the caller.
fn talk(child: &mut Child, bytes: &[u8], request: Request) -> Result<Receiver<Answer>, String> {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("the SVG reader has no pipes".to_owned());
    };
    let failed = |error: std::io::Error| format!("the SVG reader cannot be fed: {error}");
    let mut said = request.line().into_bytes();
    said.extend_from_slice(bytes);
    thread::Builder::new()
        // A helper that has stopped reading shows it by how it ends.
        .spawn(move || input.write_all(&said))
        .map_err(failed)?;
    let (sender, receiver) = channel();
    thread::Builder::new()
        .spawn(move || {
            // The caller may have given up.
            let _ = sender.send(answer::read(output, request));
        })
        .map_err(failed)?;
    Ok(receiver)
}

/// Waits for the helper to end by itself until `deadline`.
fn ended(child: &mut Child, deadline: Instant) -> Result<ExitStatus, String> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(2)),
            Ok(None) => return Err(TIMED_OUT.to_owned()),
            Err(error) => return Err(format!("the SVG reader is lost: {error}")),
        }
    }
}
