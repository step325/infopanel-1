//! Running the hosts on Windows: a pipe only this user can open, and job objects.
//!
//! The pipe is opened for overlapped I/O on purpose. On a synchronous handle Windows runs
//! one operation at a time, so a request could not be written while the reading thread waits
//! for the host, and `InitializeAsync` would never leave.

mod job;
mod pipe;
mod process;
mod security;

use std::io;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use self::job::Job;
use self::pipe::Server;
use self::process::HostChild;
use self::security::Security;
use super::{HostLauncher, HostProcess, HostProgram, Launched, pipe_name};

/// Runs `InfoPanel.Plugins.Host.exe`, or what [`HostProgram`] says.
pub struct WindowsLauncher {
    program: HostProgram,
    /// Holds every host and what they start. Windows closes its handle when this program
    /// ends, however it ends, and with it kills them all. The program itself is not in it.
    lifetime: Job,
}

impl WindowsLauncher {
    /// A launcher of `program`.
    pub fn new(program: HostProgram) -> io::Result<Self> {
        Ok(Self {
            program,
            lifetime: Job::killing_on_close()?,
        })
    }

    fn start(&self, pipe: &str, dll: &Path) -> io::Result<HostChild> {
        let mut command = Command::new(self.program.program());
        if let Some(folder) = self.program.working_folder() {
            command.current_dir(folder);
        }
        let child = command
            .args(self.program.arguments(pipe, dll))
            .envs(self.program.environment())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;
        HostChild::new(child, &self.lifetime)
    }
}

impl HostLauncher for WindowsLauncher {
    fn launch(&self, dll: &Path, limit: Duration) -> io::Result<Launched> {
        let name = pipe_name();
        // The pipe exists before the host that will look for it.
        let server = Server::create(&name, &Security::current_user()?)?;
        let process = self.start(&name, dll)?;
        server.accept(process.handle(), limit)?;
        if server.client_id()? != process.id() {
            return Err(io::Error::other("another process connected to the pipe"));
        }
        let (reader, writer) = server.split()?;
        Ok(Launched {
            reader: Box::new(reader),
            writer: Box::new(writer),
            process: Box::new(process),
        })
    }

    fn memory_bytes(&self, pid: u32) -> Option<u64> {
        process::memory_bytes(pid)
    }
}
