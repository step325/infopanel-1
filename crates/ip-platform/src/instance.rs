//! One program per data folder. A second start does not close the first, as the C#
//! asks to (`App.xaml.cs:263-306`): it asks it to show its window and ends.
//!
//! Nothing is written in the data folder, and no name of the computer or of the user is
//! read: on Windows the name is that of a session local object made from the folder.

use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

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

/// What [`claim`] found.
#[derive(Debug)]
pub enum Claim {
    /// This is the only one: keep the [`Instance`] for as long as the program runs.
    First(Instance),
    /// Another one runs: end now.
    Running {
        /// It was asked to show its window.
        asked: bool,
    },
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
    pub fn on_show(&mut self, show: impl FnMut() + Send + 'static) -> Result<(), PlatformError> {
        self.listener = None;
        self.listener = Some(self.held.listen(Box::new(show))?);
        Ok(())
    }
}

/// Claims `data`, or asks the program that holds it to show its window. To be called
/// before anything is written, the first run included.
pub fn claim(data: &Path) -> Result<Claim, PlatformError> {
    Ok(match system::claim(data)? {
        system::Found::Free(held) => Claim::First(Instance {
            listener: None,
            held,
        }),
        system::Found::Taken { asked } => Claim::Running { asked },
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

/// Waits for a listener to end, unless it is the listener itself that drops the claim.
fn wait_for(thread: Option<JoinHandle<()>>) {
    if let Some(thread) = thread.filter(|t| t.thread().id() != thread::current().id()) {
        // A listener that panicked has nothing left to give back.
        drop(thread.join());
    }
}
