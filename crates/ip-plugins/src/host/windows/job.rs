//! Job objects: one for the life of the program, and one nested in it per host, to end the
//! whole tree of a host that has to be killed (`JobObject.cs` and
//! `PluginHostConnection.cs:584`).

use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::Child;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};

pub(super) struct Job(HANDLE);

// SAFETY: a job handle is valid in every thread of the process, and the calls made with it
// are safe to make at the same time.
unsafe impl Send for Job {}
// SAFETY: as above.
unsafe impl Sync for Job {}

impl Job {
    /// A job without limits: closing its handle leaves its processes running.
    pub(super) fn new() -> io::Result<Self> {
        // SAFETY: no security attributes and no name; only a handle is returned.
        let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(handle))
    }

    /// A job whose processes end when its last handle closes.
    pub(super) fn killing_on_close() -> io::Result<Self> {
        let job = Self::new()?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = u32::try_from(size_of_val(&limits)).map_err(io::Error::other)?;
        // SAFETY: `job.0` is the handle just created; `limits` is the structure this
        // information class takes and `size` is its size.
        let set = unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )
        };
        if set == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(job)
    }

    /// Puts `child`, and what it will start, in this job.
    pub(super) fn hold(&self, child: &Child) -> io::Result<()> {
        // SAFETY: both handles are open: `child` is borrowed for the whole call.
        let assigned = unsafe { AssignProcessToJobObject(self.0, child.as_raw_handle()) };
        if assigned == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Ends every process of the job.
    pub(super) fn terminate(&self) {
        // SAFETY: the handle is open for as long as `self`. A failure leaves nothing to do:
        // the caller also kills the host itself.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateJobObjectW and is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}
