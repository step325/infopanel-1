//! The real calls. Run with `cargo xwin test`: under Wine they prove that the calls are
//! well formed, not what real Windows, with its monitors and error windows, does.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

use std::process::Command;

use ip_platform::{junctions_followed, monitors, prepare_process};
use windows_sys::Win32::System::Diagnostics::Debug::{
    GetErrorMode, SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX,
};
use windows_sys::Win32::System::SystemServices::PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY;
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetProcessMitigationPolicy, ProcessRedirectionTrustPolicy,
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

/// The policy on junctions does not bring the program down, whatever the system answers.
/// Wine 11 takes the call and keeps nothing (observed), so no effect is seen there.
#[test]
fn asking_to_refuse_junctions_does_not_stop_the_program() {
    prepare_process();
    prepare_process();
    if let Some(why) = junctions_followed() {
        assert!(why.contains("junctions"), "{why}");
    }
}

/// That Windows took the policy. Run on Windows 10 22H2 or newer:
/// `cargo test -p ip-platform --test windows -- --ignored`.
#[test]
#[ignore = "Wine takes the policy and keeps nothing: run on Windows"]
fn windows_refuses_the_junctions_of_others_after_the_preparation() {
    prepare_process();
    assert_eq!(junctions_followed(), None);
    let mut policy = PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY::default();
    // SAFETY: this process, and the structure of this policy with its size.
    let told = unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessRedirectionTrustPolicy,
            (&raw mut policy).cast(),
            size_of_val(&policy),
        )
    };
    assert_ne!(told, 0);
    // SAFETY: the flags were filled by the call above.
    assert_eq!(unsafe { policy.Anonymous.Anonymous._bitfield } & 1, 1);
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
