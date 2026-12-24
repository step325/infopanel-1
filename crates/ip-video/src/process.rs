//! Running the programs.

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
mod windows;

/// Most of a program's output that is kept.
const KEPT: u64 = 64 * 1024;

/// A program with its arguments, its input closed and its two outputs on pipes.
pub(crate) fn command(program: &Path, args: &[OsString]) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    windows::hide_console(&mut command);
    command
}

/// What a program that has ended said.
#[derive(Debug)]
pub(crate) struct Output {
    pub(crate) success: bool,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

fn read_apart(pipe: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            // A failed read leaves what arrived before it, which is all there is.
            let _ = (&mut pipe).take(KEPT).read_to_end(&mut bytes);
            let _ = io::copy(&mut pipe, &mut io::sink());
        }
        let _ = send.send(String::from_utf8_lossy(&bytes).into_owned());
    });
    receive
}

/// Whether the process left with success; kills it at `deadline`.
pub(crate) fn wait_until(child: &mut Child, deadline: Instant) -> io::Result<bool> {
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success());
        }
        thread::sleep(Duration::from_millis(5));
    }
    child.kill()?;
    child.wait()?;
    Err(io::Error::new(io::ErrorKind::TimedOut, "no answer in time"))
}

/// Runs a program to its end, and kills it if it takes longer than `limit`.
pub(crate) fn run(program: &Path, args: &[OsString], limit: Duration) -> io::Result<Output> {
    let mut child = command(program, args).spawn()?;
    let stdout = read_apart(child.stdout.take());
    let stderr = read_apart(child.stderr.take());
    let success = wait_until(&mut child, Instant::now() + limit)?;
    let text = |pipe: Receiver<String>| pipe.recv_timeout(limit).unwrap_or_default();
    Ok(Output {
        success,
        stdout: text(stdout),
        stderr: text(stderr),
    })
}
