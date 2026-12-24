//! Start with Windows (`ConfigModel.cs:370-409`): a scheduled task at logon with the
//! highest rights, since a program that needs them cannot start from the `Run` value of
//! the registry without asking. The task is our own, `infopanel-rs`: that of the C#
//! program, `InfoPanel`, is never touched, nor is its old `Run` value.

use std::path::Path;

use crate::PlatformError;

#[cfg(any(windows, test))]
mod command;
#[cfg(any(windows, test))]
mod refusal;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// The name of the task.
pub const TASK_NAME: &str = "infopanel-rs";

/// The scheduled task of this program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Autostart {
    name: String,
}

impl Default for Autostart {
    fn default() -> Self {
        Self::new()
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The definition of the task: what the original sets, for the user `user`, who is also
/// the only one whose logon starts it.
pub fn task_xml(program: &str, delay_seconds: i32, user: &str) -> String {
    let (program, user) = (escaped(program), escaped(user));
    let delay = match delay_seconds {
        1.. => format!("<Delay>PT{delay_seconds}S</Delay>"),
        _ => String::new(),
    };
    format!(
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>Runs infopanel-rs on startup.</Description></RegistrationInfo>
<Triggers><LogonTrigger><Enabled>true</Enabled><UserId>{user}</UserId>{delay}</LogonTrigger></Triggers>
<Principals><Principal id="Author"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType>
<RunLevel>HighestAvailable</RunLevel></Principal></Principals>
<Settings>
<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
<AllowHardTerminate>true</AllowHardTerminate>
<AllowStartOnDemand>true</AllowStartOnDemand>
<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
</Settings>
<Actions Context="Author"><Exec><Command>{program}</Command></Exec></Actions>
</Task>"#
    )
}

impl Autostart {
    /// The task of the program, [`TASK_NAME`].
    pub fn new() -> Self {
        Self {
            name: TASK_NAME.to_owned(),
        }
    }

    /// A task of another name, for the tests: it must begin with [`TASK_NAME`] and name
    /// no folder, so that the task of another program cannot be named.
    pub fn named(name: &str) -> Result<Self, PlatformError> {
        if !name.starts_with(TASK_NAME) || name.contains(['\\', '/']) {
            return Err(PlatformError::ForeignTask(name.to_owned()));
        }
        Ok(Self {
            name: name.to_owned(),
        })
    }

    /// The name of the task.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Creates or updates the task, which starts `program` at the logon of this user,
    /// `delay_seconds` after it. Needs the rights of an administrator. To be called, as
    /// the original does, when the settings are loaded and when `AutoStart` or
    /// `AutoStartDelay` change.
    ///
    /// The task is written only if [`crate::check_protected`] accepts `program`, and
    /// with the path it gives: the task runs it with the rights of an administrator
    /// unasked. When it refuses, or the task cannot be written, the task written before
    /// is removed too and the error is returned; [`PlatformError::TaskNotRemoved`] says
    /// that the task is still there.
    pub fn enable(&self, program: &Path, delay_seconds: i32) -> Result<(), PlatformError> {
        #[cfg(windows)]
        {
            refusal::enable(self, program, delay_seconds)
        }
        #[cfg(not(windows))]
        {
            let _ = (program, delay_seconds);
            Err(PlatformError::Unsupported("starting at logon"))
        }
    }

    /// Removes the task if [`crate::check_protected`] refuses `program`, the executable
    /// that is running, and tells whether it did. `ip-app` calls it at every start,
    /// whatever the settings say, and after `true` shows the user why: what
    /// [`crate::check_protected`] says of `program`. With no task nothing is judged.
    ///
    /// When `program` passes, a task that starts another program, or whose program
    /// cannot be read, is removed as well, with `false`: there is nothing to say about
    /// `program`, and [`Self::enable`] writes the task again if `AutoStart` is on. So
    /// the call of this function at a start comes before that of [`Self::enable`].
    pub fn revoke_unless_protected(&self, program: &Path) -> Result<bool, PlatformError> {
        #[cfg(windows)]
        {
            refusal::revoke(self, program)
        }
        #[cfg(not(windows))]
        {
            let _ = program;
            Err(PlatformError::Unsupported("starting at logon"))
        }
    }

    /// Removes the task; nothing to do if there is none.
    pub fn disable(&self) -> Result<(), PlatformError> {
        #[cfg(windows)]
        {
            windows::delete(&self.name)
        }
        #[cfg(not(windows))]
        {
            Err(PlatformError::Unsupported("starting at logon"))
        }
    }

    /// Whether the task is there.
    pub fn is_enabled(&self) -> Result<bool, PlatformError> {
        #[cfg(windows)]
        {
            windows::exists(&self.name)
        }
        #[cfg(not(windows))]
        {
            Err(PlatformError::Unsupported("starting at logon"))
        }
    }
}
