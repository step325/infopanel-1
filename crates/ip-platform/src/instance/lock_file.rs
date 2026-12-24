//! Without Windows: a locked file beside the data folder, a file whose appearance asks
//! for the window, as the Linux port does inside its folder, and one that answers.

use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::{Answer, Ask, Asking, STEP, beside, recorded_process, serve, wait_for};
use crate::PlatformError;
use crate::error::system;

/// How often a request is looked for.
const POLL: Duration = Duration::from_millis(250);

pub(super) enum Found {
    Free(Held),
    Taken(Answer),
}

#[derive(Debug)]
pub(super) struct Held {
    _lock: File,
    request: PathBuf,
    answer: PathBuf,
}

#[derive(Debug)]
pub(super) struct Listener {
    ending: Arc<AtomicBool>,
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

fn open_lock(data: &Path) -> Result<File, PlatformError> {
    let path = beside(data, ".lock");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(system("create the folder of the lock"))?;
    }
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(system("open the lock"))
}

/// Takes the lock, or asks its holder for the window and waits up to `wait` for the
/// answer, trying the lock again all along. Another holder, which removes the request
/// of this start, is asked again.
pub(super) fn claim(data: &Path, wait: Duration) -> Result<Found, PlatformError> {
    let lock = open_lock(data)?;
    let request = beside(data, ".show");
    let answer = beside(data, ".shown");
    let until = Instant::now() + wait;
    let mut asking = Asking::default();
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => {
                return Err(system("lock the data folder")(error));
            }
        }
        let next = asking.of(recorded_process(data));
        if next == Ask::First {
            // The answer to an earlier start is not one to this.
            drop(fs::remove_file(&answer));
        } else if answer.exists() {
            return Ok(Found::Taken(Answer::Shown));
        }
        if next != Ask::Wait && fs::write(&request, b"").is_err() {
            return Ok(Found::Taken(Answer::Unreachable));
        }
        if Instant::now() >= until {
            return Ok(Found::Taken(Answer::Silent));
        }
        thread::sleep(STEP);
    }
    // A request left by a run that ended before answering; most often absent.
    drop(fs::remove_file(&request));
    Ok(Found::Free(Held {
        _lock: lock,
        request,
        answer,
    }))
}

impl Held {
    pub(super) fn listen(
        &self,
        mut show: Box<dyn FnMut() -> bool + Send>,
    ) -> Result<Listener, PlatformError> {
        let (stop, stopped) = channel::<()>();
        let ending = Arc::new(AtomicBool::new(false));
        let over = Arc::clone(&ending);
        let (request, answer) = (self.request.clone(), self.answer.clone());
        let thread = thread::Builder::new()
            .spawn(move || {
                while stopped.recv_timeout(POLL) == Err(RecvTimeoutError::Timeout) {
                    if fs::remove_file(&request).is_ok() && serve(&mut *show, &over) {
                        // Not written: the other start reports no answer.
                        drop(fs::write(&answer, b""));
                    }
                }
            })
            .map_err(system("listen for other starts"))?;
        Ok(Listener {
            ending,
            stop: Some(stop),
            thread: Some(thread),
        })
    }
}

impl Listener {
    pub(super) fn is_alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.ending.store(true, Ordering::SeqCst);
        self.stop = None;
        wait_for(self.thread.take());
    }
}
