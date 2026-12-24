//! Without Windows: a locked file beside the data folder, and a file whose appearance
//! asks for the window, as the Linux port does inside its folder.

use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::wait_for;
use crate::PlatformError;
use crate::error::system;

/// How often a request is looked for.
const POLL: Duration = Duration::from_millis(250);

pub(super) enum Found {
    Free(Held),
    Taken { asked: bool },
}

#[derive(Debug)]
pub(super) struct Held {
    _lock: File,
    request: PathBuf,
}

#[derive(Debug)]
pub(super) struct Listener {
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

/// `data` with `suffix` added to its name.
fn beside(data: &Path, suffix: &str) -> PathBuf {
    let mut name = data.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

pub(super) fn claim(data: &Path) -> Result<Found, PlatformError> {
    // Without the trailing separator that would put the files inside.
    let data: PathBuf = data.components().collect();
    if let Some(parent) = data.parent() {
        fs::create_dir_all(parent).map_err(system("create the folder of the lock"))?;
    }
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(beside(&data, ".lock"))
        .map_err(system("open the lock"))?;
    let request = beside(&data, ".show");
    match lock.try_lock() {
        Ok(()) => {
            // A request left by a run that ended before answering; most often absent.
            drop(fs::remove_file(&request));
            Ok(Found::Free(Held {
                _lock: lock,
                request,
            }))
        }
        Err(TryLockError::WouldBlock) => Ok(Found::Taken {
            asked: fs::write(&request, b"").is_ok(),
        }),
        Err(TryLockError::Error(error)) => Err(system("lock the data folder")(error)),
    }
}

impl Held {
    pub(super) fn listen(
        &self,
        mut show: Box<dyn FnMut() + Send>,
    ) -> Result<Listener, PlatformError> {
        let (stop, stopped) = channel::<()>();
        let request = self.request.clone();
        let thread = thread::Builder::new()
            .spawn(move || {
                while stopped.recv_timeout(POLL) == Err(RecvTimeoutError::Timeout) {
                    if fs::remove_file(&request).is_ok() {
                        show();
                    }
                }
            })
            .map_err(system("listen for other starts"))?;
        Ok(Listener {
            stop: Some(stop),
            thread: Some(thread),
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop = None;
        wait_for(self.thread.take());
    }
}
