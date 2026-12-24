//! The environment of the process, rebuilt from the system. What an elevated program
//! inherits was chosen by the user without rights, and can make a helper it starts load
//! anything: `DOTNET_STARTUP_HOOKS`, a profiler of .NET, a `PATH` with a folder of the
//! user.

use crate::PlatformError;

#[cfg(any(windows, test))]
mod entries;
#[cfg(any(windows, test))]
mod rebuild;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// On Windows, **replaces** the environment of this process: every inherited variable
/// goes, and only those rebuilt from the system are set (the folders of Windows and of
/// the user, asked to the system, `PATH` with the folders of Windows alone, the names
/// of the user and of the computer, the facts of the processor). The processes started
/// afterwards inherit that.
///
/// To be called as the very first thing of the program, **before any thread**: the copy
/// of the C runtime is changed too, which a thread could be reading, and whatever ran
/// before it has seen what the user chose.
///
/// An error means that the environment is not as wanted: the program must end without
/// starting anything.
///
/// Elsewhere it does nothing: there the program is not elevated.
pub fn harden_environment() -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        windows::harden()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}
