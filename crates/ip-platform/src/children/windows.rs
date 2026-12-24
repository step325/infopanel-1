//! The job of the process itself.

use std::io;
use std::ptr;
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::PlatformError;
use crate::error::system;

/// The handle of the job, as a number, kept open until the process ends: closing it
/// would end the process itself.
static HELD: OnceLock<usize> = OnceLock::new();

fn end_on_close(job: HANDLE) -> io::Result<()> {
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    let size = u32::try_from(size_of_val(&limits)).map_err(io::Error::other)?;
    // SAFETY: an open job; `limits` is the structure this information class takes and
    // `size` is its size.
    let set = unsafe {
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size,
        )
    };
    if set == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn job_of_this_process() -> io::Result<HANDLE> {
    // SAFETY: no security attributes, so the handle is not inherited, and no name.
    let job = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if job.is_null() {
        return Err(io::Error::last_os_error());
    }
    let held = end_on_close(job).and_then(|()| {
        // SAFETY: an open job and the handle that stands for this process.
        let done = unsafe { AssignProcessToJobObject(job, GetCurrentProcess()) };
        if done == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    });
    if let Err(error) = held {
        // SAFETY: created above; the process is not in it, so nothing ends.
        unsafe { CloseHandle(job) };
        return Err(error);
    }
    Ok(job)
}

pub(super) fn hold_own_process() -> Result<(), PlatformError> {
    if HELD.get().is_some() {
        return Ok(());
    }
    let job = job_of_this_process().map_err(system("end the child processes with this one"))?;
    // A second call from another thread at once would leave a second job, as harmless.
    let _ = HELD.set(job as usize);
    Ok(())
}
