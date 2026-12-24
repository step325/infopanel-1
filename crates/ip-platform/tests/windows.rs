//! The real calls. Run with `cargo xwin test`: under Wine they prove that the calls are
//! well formed, not what real Windows, with its monitors and error windows, does.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

use std::process::Command;

use ip_platform::{monitors, prepare_process};
use windows_sys::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX,
};

const WANTED: u32 = SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX;
const CHILD: &str = "IP_PLATFORM_CHILD";

fn error_mode() -> u32 {
    // SAFETY: reads a flag of this process.
    unsafe { GetErrorMode() }
}

#[test]
fn no_error_windows_in_this_process() {
    prepare_process();
    assert_eq!(error_mode() & WANTED, WANTED);
}

/// Windows documents that a child inherits the mode (`SetErrorMode`, Remarks); Wine
/// 11.23 gives the child 0, so this has to be run on Windows:
/// `cargo test -p ip-platform --test windows -- --ignored`. The second half runs in a
/// child of the test.
#[test]
#[ignore = "Wine does not pass the error mode to a child: run on Windows"]
fn the_processes_started_from_here_inherit_it() {
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(error_mode() & WANTED, WANTED, "not inherited");
        return;
    }
    prepare_process();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "the_processes_started_from_here_inherit_it",
            "--ignored",
        ])
        .env(CHILD, "1")
        .status()
        .unwrap();
    assert!(status.success());
}

/// How many monitors there are depends on the machine: none under Wine without a screen.
#[test]
fn the_monitors_listed_have_a_name_a_size_and_a_dpi() {
    prepare_process();
    for found in monitors().unwrap() {
        assert!(!found.device_name.is_empty(), "{found:?}");
        assert!(
            found.bounds.width > 0 && found.bounds.height > 0,
            "{found:?}"
        );
        assert!(found.work_area.width <= found.bounds.width, "{found:?}");
        assert!(found.dpi >= 96, "{found:?}");
    }
}
