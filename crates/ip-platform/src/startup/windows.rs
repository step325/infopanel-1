//! The switches of the process.

use std::io;

use windows_sys::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows_sys::Win32::System::SystemServices::PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY;
use windows_sys::Win32::System::Threading::{
    ProcessRedirectionTrustPolicy, SetProcessMitigationPolicy,
};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};

/// `EnforceRedirectionTrust`, the first bit of the flags of the policy.
const ENFORCE: u32 = 1;

/// Has this process, and those started from it, refuse to follow the junctions that
/// were made without the rights of an administrator.
fn distrust_junctions() -> io::Result<()> {
    let mut policy = PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY::default();
    policy.Anonymous.Anonymous._bitfield = ENFORCE;
    // SAFETY: the structure this policy takes, alive for the call, and its size.
    let done = unsafe {
        SetProcessMitigationPolicy(
            ProcessRedirectionTrustPolicy,
            (&raw const policy).cast(),
            size_of_val(&policy),
        )
    };
    if done == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The error is that of the junctions alone: the rest cannot fail in a way that matters.
pub(super) fn prepare() -> io::Result<()> {
    // SAFETY: reads and sets flags of this process; no memory is touched.
    unsafe { SetErrorMode(GetErrorMode() | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    // It fails, harmlessly, when a manifest has declared the awareness already.
    // SAFETY: a constant of the system; no memory is touched.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    distrust_junctions()
}
