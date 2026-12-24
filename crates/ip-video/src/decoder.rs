//! One `ffmpeg` process: its frames arrive on a channel that holds one, so the process
//! waits on its pipe for as long as nobody takes them.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;
use std::process::Child;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::frame::Pool;
use crate::process;

/// Last lines of the error output that are kept.
const LINES: usize = 5;

/// Longest a process that has closed its output may take to leave.
const LEAVING: Duration = Duration::from_secs(2);
/// Pause between two looks at whether it has left.
const LOOK: Duration = Duration::from_millis(5);

/// How a process that closed its output ended.
pub(crate) struct Ending {
    /// It reported success.
    pub(crate) success: bool,
    /// The last lines of its error output.
    pub(crate) said: String,
}

/// What a decoder had to give.
pub(crate) enum Next {
    /// The pixels of one frame.
    Frame(Vec<u8>),
    /// Nothing within the time waited.
    Nothing,
    /// The process has closed its output.
    Ended,
}

/// A running process. Dropping it kills it.
pub(crate) struct Decoder {
    child: Child,
    frames: Receiver<Vec<u8>>,
    errors: Option<JoinHandle<String>>,
}

/// Reads whole frames until the pipe closes or nobody wants them.
fn read_frames(mut pipe: impl Read, length: usize, pool: &Pool, send: &SyncSender<Vec<u8>>) {
    loop {
        let mut pixels = pool.take(length);
        if pipe.read_exact(&mut pixels).is_err() {
            return;
        }
        // A video with transparency gives its own alpha: the frames are opaque.
        pixels.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
        if send.send(pixels).is_err() {
            return;
        }
    }
}

/// Empties the error output, which would otherwise fill and stop the process.
fn last_lines(pipe: impl Read) -> String {
    let mut lines = VecDeque::with_capacity(LINES);
    for line in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
        if lines.len() == LINES {
            lines.pop_front();
        }
        lines.push_back(String::from_utf8_lossy(&line).trim().to_owned());
    }
    Vec::from(lines).join("\n")
}

impl Decoder {
    /// Starts the program; its frames are `length` bytes each.
    pub(crate) fn start(
        program: &Path,
        args: &[OsString],
        length: usize,
        pool: Arc<Pool>,
    ) -> io::Result<Self> {
        let mut child = process::command(program, args).spawn()?;
        let (send, frames) = mpsc::sync_channel(1);
        let pipe = child.stdout.take();
        let errors = child.stderr.take();
        // From here on a failure drops the decoder, which kills the process.
        let mut decoder = Self {
            child,
            frames,
            errors: None,
        };
        let thread = || thread::Builder::new().name("video-pipe".into());
        if let Some(pipe) = pipe {
            thread().spawn(move || read_frames(pipe, length, &pool, &send))?;
        }
        if let Some(errors) = errors {
            decoder.errors = Some(thread().spawn(move || last_lines(errors))?);
        }
        Ok(decoder)
    }

    /// The next frame, waiting at most `wait` for it.
    pub(crate) fn next(&self, wait: Duration) -> Next {
        match self.frames.recv_timeout(wait) {
            Ok(pixels) => Next::Frame(pixels),
            Err(RecvTimeoutError::Timeout) => Next::Nothing,
            Err(RecvTimeoutError::Disconnected) => Next::Ended,
        }
    }

    fn end(&mut self) {
        // Both fail only for a process that is gone already.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// Waits for a process that has closed its output, killing it if it stays, and tells
    /// how it ended. `pause` sleeps for the time given and says whether the process is
    /// still wanted: if it is not, it is killed at once and there is nothing to tell.
    pub(crate) fn finish(mut self, pause: impl Fn(Duration) -> bool) -> Option<Ending> {
        let deadline = Instant::now() + LEAVING;
        let success = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) if Instant::now() < deadline => {
                    if !pause(LOOK) {
                        return None;
                    }
                }
                _ => break false,
            }
        };
        // For the process that stays or could not be waited for.
        self.end();
        let errors = self.errors.take();
        let said = errors.and_then(|t| t.join().ok()).unwrap_or_default();
        Some(Ending { success, said })
    }
}

impl Drop for Decoder {
    fn drop(&mut self) {
        self.end();
    }
}
