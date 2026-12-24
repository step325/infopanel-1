//! A host process and its memory.

use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::process::Child;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows_sys::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2,
};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, WaitForSingleObject,
};

use super::HostProcess;
use super::job::Job;
use super::pipe::milliseconds;

/// Time a killed process is given to disappear (`PluginHostConnection.cs:589`).
const KILLING: Duration = Duration::from_secs(5);

pub(super) struct HostChild {
    child: Child,
    /// The host and what it starts, to end them together.
    tree: Job,
}

impl HostChild {
    /// Takes a child just started. It is put in the jobs right after being created, not at
    /// the same moment: a .NET host starts nothing that early.
    pub(super) fn new(mut child: Child, lifetime: &Job) -> io::Result<Self> {
        let held = Job::new().and_then(|tree| {
            lifetime.hold(&child)?;
            tree.hold(&child)?;
            Ok(tree)
        });
        match held {
            Ok(tree) => Ok(Self { child, tree }),
            Err(error) => {
                // A host outside the job could outlive the program: none at all is better.
                let _ = child.kill();
                let _ = child.wait();
                Err(error)
            }
        }
    }

    /// The handle, signalled when the process ends.
    pub(super) fn handle(&self) -> RawHandle {
        self.child.as_raw_handle()
    }
}

impl HostProcess for HostChild {
    fn id(&self) -> u32 {
        self.child.id()
    }

    fn wait(&mut self, limit: Duration) -> bool {
        // SAFETY: the handle of `self.child` is open for as long as `self`.
        let waited = unsafe { WaitForSingleObject(self.handle(), milliseconds(limit)) };
        waited == WAIT_OBJECT_0
    }

    fn kill(&mut self) {
        // What a host that left by itself has started stays, as in the original: it ends
        // with the program.
        if self.wait(Duration::ZERO) {
            return;
        }
        self.tree.terminate();
        // Fails only if the process has ended meanwhile.
        let _ = self.child.kill();
        self.wait(KILLING);
    }
}

impl Drop for HostChild {
    fn drop(&mut self) {
        self.kill();
    }
}

/// The private working set, which the original shows (`PluginProcessManager.cs:177`); on a
/// Windows too old to report it, the private bytes, and failing those the working set.
pub(super) fn memory_bytes(pid: u32) -> Option<u64> {
    // SAFETY: only a handle is returned, null when the process cannot be opened.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let mut counters = PROCESS_MEMORY_COUNTERS_EX2::default();
    let newer = u32::try_from(size_of_val(&counters)).ok()?;
    let older = u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS_EX>()).ok()?;
    let target = (&raw mut counters).cast();
    // SAFETY: `counters` is writable for `newer` bytes, and `older` is a shorter prefix of
    // the same layout; the function is told which of the two it may fill.
    let read = unsafe {
        K32GetProcessMemoryInfo(process, target, newer) != 0
            || K32GetProcessMemoryInfo(process, target, older) != 0
    };
    // SAFETY: the handle came from OpenProcess and is closed only here.
    unsafe { CloseHandle(process) };
    // Wine fills only the fields of the oldest structure, the last of which is the whole
    // working set.
    let bytes = [
        counters.PrivateWorkingSetSize,
        counters.PrivateUsage,
        counters.WorkingSetSize,
    ];
    let bytes = bytes.into_iter().find(|&bytes| bytes > 0)?;
    read.then(|| u64::try_from(bytes).ok()).flatten()
}
