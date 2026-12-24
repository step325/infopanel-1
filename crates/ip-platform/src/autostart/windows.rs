//! The Task Scheduler through COM, as the library the original uses does: the
//! definition goes as text, so no file that another program could change is written.

use std::io;
use std::path::Path;
use std::thread;

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::TaskScheduler::{
    ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_INTERACTIVE_TOKEN, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, HRESULT, Result};
use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameSamCompatible};

#[cfg(test)]
mod tests;

use super::command::command_of;
use super::refusal::{Registered, Scheduler};
use super::{Autostart, task_xml};
use crate::error::system;
use crate::{PlatformError, check_protected};

/// `ERROR_FILE_NOT_FOUND`: there is no task of that name.
const NOT_FOUND: HRESULT = HRESULT::from_components(1, 7, 2);

/// The root folder of the scheduler.
fn root() -> Result<ITaskFolder> {
    // SAFETY: COM is initialized on this thread; the arguments are empty variants, which
    // ask for this computer and this user.
    unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let empty = VARIANT::default();
        service.Connect(&empty, &empty, &empty, &empty)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

/// Runs `work` on the root folder, on a thread of its own, so that the way the thread of
/// the caller uses COM does not matter.
fn with_folder<T: Send>(
    action: &'static str,
    work: impl FnOnce(&ITaskFolder) -> Result<T> + Send,
) -> std::result::Result<T, PlatformError> {
    let done = thread::scope(|scope| {
        let worker = scope.spawn(|| {
            // SAFETY: initializes COM for this new thread.
            unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
            // The folder is released before COM is closed.
            let done = root().and_then(|folder| work(&folder));
            // SAFETY: matches the initialization above.
            unsafe { CoUninitialize() };
            done
        });
        worker.join()
    });
    match done {
        Ok(done) => done.map_err(|error| system(action)(io::Error::other(error))),
        Err(_) => Err(PlatformError::Thread("of the scheduler crashed")),
    }
}

/// `DOMAIN\user`, as `WindowsIdentity.GetCurrent().Name`.
fn user() -> std::result::Result<String, PlatformError> {
    let mut buffer = [0_u16; 512];
    let mut length = buffer.len() as u32;
    // SAFETY: `length` is the size of `buffer` and receives that of the name.
    let read = unsafe { GetUserNameExW(NameSamCompatible, buffer.as_mut_ptr(), &mut length) };
    if !read {
        return Err(system("read the name of the user")(
            io::Error::last_os_error(),
        ));
    }
    Ok(crate::from_wide(&buffer))
}

pub(super) fn register(
    name: &str,
    program: &Path,
    delay_seconds: i32,
) -> std::result::Result<(), PlatformError> {
    let path = program
        .to_str()
        .ok_or_else(|| PlatformError::NoProgramFolder(program.to_path_buf()))?;
    let xml = task_xml(path, delay_seconds, &user()?);
    with_folder("register the task", |folder| {
        let empty = VARIANT::default();
        // SAFETY: every argument outlives the call; empty variants mean the current user,
        // no password and the default access.
        unsafe {
            folder.RegisterTask(
                &BSTR::from(name),
                &BSTR::from(xml.as_str()),
                TASK_CREATE_OR_UPDATE.0,
                &empty,
                &empty,
                TASK_LOGON_INTERACTIVE_TOKEN,
                &empty,
            )
        }
        .map(drop)
    })
}

pub(super) fn delete(name: &str) -> std::result::Result<(), PlatformError> {
    with_folder("remove the task", |folder| {
        // SAFETY: the name outlives the call.
        match unsafe { folder.DeleteTask(&BSTR::from(name), 0) } {
            Err(error) if error.code() == NOT_FOUND => Ok(()),
            done => done,
        }
    })
}

pub(super) fn exists(name: &str) -> std::result::Result<bool, PlatformError> {
    with_folder("look for the task", |folder| {
        // SAFETY: the name outlives the call.
        match unsafe { folder.GetTask(&BSTR::from(name)) } {
            Ok(_) => Ok(true),
            Err(error) if error.code() == NOT_FOUND => Ok(false),
            Err(error) => Err(error),
        }
    })
}

/// What the task starts, from its definition as the scheduler keeps it.
pub(super) fn registered(name: &str) -> std::result::Result<Registered, PlatformError> {
    with_folder("read the task", |folder| {
        // SAFETY: the name outlives the call.
        match unsafe { folder.GetTask(&BSTR::from(name)) } {
            Ok(task) => {
                // SAFETY: a task just got, used on the thread that got it.
                let xml = unsafe { task.Xml() }?;
                let xml = String::from_utf16_lossy(&xml);
                let program = |command: String| Registered::Program(command.into());
                Ok(command_of(&xml).map_or(Registered::Other, program))
            }
            Err(error) if error.code() == NOT_FOUND => Ok(Registered::Nothing),
            Err(error) => Err(error),
        }
    })
}

impl Scheduler for Autostart {
    fn check(&self, program: &Path) -> std::result::Result<std::path::PathBuf, PlatformError> {
        check_protected(program)
    }

    fn register(
        &self,
        program: &Path,
        delay_seconds: i32,
    ) -> std::result::Result<(), PlatformError> {
        register(&self.name, program, delay_seconds)
    }

    fn delete(&self) -> std::result::Result<(), PlatformError> {
        delete(&self.name)
    }

    fn registered(&self) -> std::result::Result<Registered, PlatformError> {
        registered(&self.name)
    }
}
