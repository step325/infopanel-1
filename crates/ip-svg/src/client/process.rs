//! Running the helper once, within a time and a length of answer.

use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use super::answer::{INVALID, LONGEST};
use crate::helper::{FAMILY, OUT_OF_TIME};

const TIMED_OUT: &str = "the SVG reader timed out";

fn start(program: &Path, family: Option<&str>) -> Result<Child, String> {
    let mut command = Command::new(program);
    match family {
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
        ErrorKind::NotFound => format!("the SVG reader was not found: {}", program.display()),
        _ => format!("the SVG reader cannot be started: {error}"),
    })
}

/// Feeds the helper and collects what it says, each on a thread of its own: a helper
/// that does not read, or never ends, must not block the caller.
fn talk(child: &mut Child, bytes: &[u8]) -> Result<Receiver<Vec<u8>>, String> {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("the SVG reader has no pipes".to_owned());
    };
    let failed = |error: std::io::Error| format!("the SVG reader cannot be fed: {error}");
    let bytes = bytes.to_vec();
    thread::Builder::new()
        // A helper that has stopped reading shows it by how it ends.
        .spawn(move || input.write_all(&bytes))
        .map_err(failed)?;
    let (sender, receiver) = channel();
    thread::Builder::new()
        .spawn(move || {
            let mut said = Vec::new();
            // One byte more than allowed tells that there is too much.
            if output
                .take(LONGEST as u64 + 1)
                .read_to_end(&mut said)
                .is_ok()
            {
                let _ = sender.send(said);
            }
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

fn collect(child: &mut Child, bytes: &[u8], limit: Duration) -> Result<Vec<u8>, String> {
    let deadline = Instant::now() + limit;
    let said = talk(child, bytes)?;
    let said = said.recv_timeout(limit).map_err(|_| TIMED_OUT)?;
    if said.len() > LONGEST {
        return Err(INVALID.to_owned());
    }
    let status = ended(child, deadline)?;
    match status.code() {
        Some(0) => Ok(said),
        Some(OUT_OF_TIME) => Err(TIMED_OUT.to_owned()),
        _ => Err(format!("the SVG reader crashed ({status})")),
    }
}

/// What the helper at `program` answers to `bytes`.
pub(super) fn run(
    program: &Path,
    family: Option<&str>,
    bytes: &[u8],
    limit: Duration,
) -> Result<Vec<u8>, String> {
    let mut child = start(program, family)?;
    let said = collect(&mut child, bytes, limit);
    // Neither a helper still running nor a zombie is left behind. Both calls only fail
    // for a process already collected.
    let _ = child.kill();
    let _ = child.wait();
    said
}
