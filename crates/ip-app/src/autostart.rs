//! The task of the start with Windows, behind a trait so that the tests never reach the
//! scheduler of the computer.

use std::fmt;
use std::sync::Arc;

/// The task of the start with Windows, as the program uses it. Every failure comes with
/// the text the user is to read.
pub trait StartupTask: fmt::Debug + Send + Sync {
    /// Creates or updates it, to start this program `delay_seconds` after the logon.
    fn enable(&self, delay_seconds: i32) -> Result<(), String>;

    /// Removes it, if there is one.
    fn disable(&self) -> Result<(), String>;

    /// Removes it if this program may not be started unasked with the rights of an
    /// administrator; why, when there was one to remove.
    fn revoke_unless_protected(&self) -> Result<Option<String>, String>;
}

/// That of this computer: the scheduled task of Windows ([`ip_platform::Autostart`]).
#[cfg(windows)]
#[derive(Debug, Clone, Copy)]
struct Scheduled;

#[cfg(windows)]
impl Scheduled {
    fn program() -> Result<std::path::PathBuf, String> {
        std::env::current_exe().map_err(|error| error.to_string())
    }
}

#[cfg(windows)]
impl StartupTask for Scheduled {
    fn enable(&self, delay_seconds: i32) -> Result<(), String> {
        let task = ip_platform::Autostart::new();
        let done = task.enable(&Self::program()?, delay_seconds);
        done.map_err(|error| error.to_string())
    }

    fn disable(&self) -> Result<(), String> {
        let done = ip_platform::Autostart::new().disable();
        done.map_err(|error| error.to_string())
    }

    fn revoke_unless_protected(&self) -> Result<Option<String>, String> {
        let program = Self::program()?;
        let task = ip_platform::Autostart::new();
        let revoked = task.revoke_unless_protected(&program);
        if !revoked.map_err(|error| error.to_string())? {
            return Ok(None);
        }
        // What did not pass, asked again for its words.
        let why = ip_platform::check_protected(&program).err();
        let gone = || "Its task was removed.".to_owned();
        Ok(Some(why.map_or_else(gone, |error| error.to_string())))
    }
}

/// The task of this computer; `None` where there is none to handle.
pub(crate) fn system_task() -> Option<Arc<dyn StartupTask>> {
    #[cfg(windows)]
    {
        Some(Arc::new(Scheduled))
    }
    #[cfg(not(windows))]
    {
        None
    }
}
