//! One program per data folder. A second start does not close the first, as the C#
//! asks to (`App.xaml.cs:263-306`): it asks it to show its window, waits for the answer
//! and ends. Without an answer the program that runs is hung or cannot be asked, and the
//! second start learns it, with the process number, to tell the user as the C# does.
//!
//! Nothing is written in the data folder, only beside it, and no name of the computer or
//! of the user is read: on Windows the name is that of session local objects made from
//! the folder.

use std::ffi::OsString;
use std::fs;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::PlatformError;

#[cfg(not(windows))]
mod lock_file;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

#[cfg(not(windows))]
use lock_file as system;
#[cfg(windows)]
use windows as system;

/// How long [`claim`] waits for the program that runs to answer: the time the C# gives a
/// process it ends (`App.xaml.cs:295`).
pub const ANSWER_WAIT: Duration = Duration::from_secs(5);

/// How often a start that waits looks for the answer.
const STEP: Duration = Duration::from_millis(50);

/// How long a dropped claim waits for a `show` that is running.
const STOP_WAIT: Duration = Duration::from_secs(2);

/// What [`claim`] found.
#[derive(Debug)]
pub enum Claim {
    /// This is the only one: keep the [`Instance`] for as long as the program runs.
    First(Instance),
    /// Another one runs.
    Running {
        /// What came of asking it to show its window.
        answer: Answer,
        /// Its process number, when it could be read. Before ending that process, check
        /// that it is this program.
        process: Option<u32>,
    },
}

/// What came of asking the program that runs to show its window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// It did: end now.
    Shown,
    /// Nothing came back in time: it is hung, or still starting. The request stays, so
    /// one that is only slow shows its window later.
    Silent,
    /// It could not be asked: on Windows it runs with more rights than this start.
    Unreachable,
}

/// The claim on a data folder, given up when dropped.
#[derive(Debug)]
pub struct Instance {
    // Declared first, so dropped first: the listener stops before the claim is given up.
    listener: Option<system::Listener>,
    held: system::Held,
}

impl Instance {
    /// Calls `show`, from a thread of its own, each time another start asks for the
    /// window, also for a request made before this call. It replaces the previous one.
    /// To be called as early as possible: a start waits [`ANSWER_WAIT`] for it.
    ///
    /// The other start is told [`Answer::Shown`] when `show` returns `true`, not when it
    /// returns `false` or panics: that start then goes on waiting, and takes the place
    /// of this one if it ends meanwhile. For a hung window to be noticed, `show` may
    /// wait for the thread of the window, with a time limit of its own below
    /// [`ANSWER_WAIT`]. It must never wait without one: that thread may be
    /// the one dropping the [`Instance`], which then waits two seconds for `show` and
    /// leaves it running.
    pub fn on_show(
        &mut self,
        show: impl FnMut() -> bool + Send + 'static,
    ) -> Result<(), PlatformError> {
        self.listener = None;
        self.listener = Some(self.held.listen(Box::new(show))?);
        Ok(())
    }

    /// Whether other starts are being listened for. False before [`Instance::on_show`],
    /// and after it only if the listener ended on a failure of the system.
    pub fn listening(&self) -> bool {
        self.listener
            .as_ref()
            .is_some_and(system::Listener::is_alive)
    }
}

/// Claims `data`, or asks the program that holds it to show its window and waits for
/// the answer. To be called before anything is written, the first run included.
pub fn claim(data: &Path) -> Result<Claim, PlatformError> {
    claim_within(data, ANSWER_WAIT)
}

/// [`claim`] with another wait for the answer. If the program that runs ends during the
/// wait, this start takes its place.
pub fn claim_within(data: &Path, wait: Duration) -> Result<Claim, PlatformError> {
    Ok(match system::claim(data, wait)? {
        system::Found::Free(held) => {
            record_process(data);
            Claim::First(Instance {
                listener: None,
                held,
            })
        }
        system::Found::Taken(answer) => Claim::Running {
            answer,
            process: recorded_process(data),
        },
    })
}

/// The name under which `data` is claimed: the same for every spelling of the path with
/// trailing separators and, on Windows, any case.
pub fn instance_name(data: &Path) -> String {
    let plain: PathBuf = data.components().collect();
    let mut text = plain.to_string_lossy().into_owned();
    if cfg!(windows) {
        text = text.to_lowercase();
    }
    // FNV-1a, 64 bits: stable between versions, unlike the hasher of the library.
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("infopanel-rs-{hash:016x}")
}

/// `data` with `suffix` added to its name.
fn beside(data: &Path, suffix: &str) -> PathBuf {
    // Without the trailing separator that would put the files inside.
    let mut name: OsString = data.components().collect::<PathBuf>().into_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

/// Writes the number of this process beside the claim, for a later start to read. Best
/// effort: without it a program that does not answer is reported with no number.
fn record_process(data: &Path) {
    let file = beside(data, ".pid");
    if let Some(parent) = file.parent() {
        drop(fs::create_dir_all(parent));
    }
    // Removed first, so that a failed write does not leave the number of an older run.
    drop(fs::remove_file(&file));
    drop(fs::write(file, std::process::id().to_string()));
}

fn recorded_process(data: &Path) -> Option<u32> {
    let text = fs::read_to_string(beside(data, ".pid")).ok()?;
    text.trim().parse().ok()
}

/// Calls `show` for a request and says whether to answer it: not when it said it could
/// not, nor when it panicked, which must not end the listener, nor when the claim is
/// being dropped meanwhile.
fn serve(show: &mut dyn FnMut() -> bool, ending: &AtomicBool) -> bool {
    let done = panic::catch_unwind(AssertUnwindSafe(show)).unwrap_or(false);
    done && !ending.load(Ordering::SeqCst)
}

/// Waits a while for a listener to end, unless it is the listener itself that drops the
/// claim. One still in `show` after that is left to end by itself.
fn wait_for(thread: Option<JoinHandle<()>>) {
    let Some(thread) = thread.filter(|t| t.thread().id() != thread::current().id()) else {
        return;
    };
    let until = Instant::now() + STOP_WAIT;
    while !thread.is_finished() {
        if Instant::now() >= until {
            return;
        }
        thread::sleep(Duration::from_millis(10));
    }
    // A listener that panicked has nothing left to give back.
    drop(thread.join());
}
