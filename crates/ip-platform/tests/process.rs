//! What is asked of the system about this process.

#![allow(clippy::unwrap_used)]

use ip_platform::{is_elevated, prepare_process};

#[test]
fn preparing_twice_is_harmless_and_the_privileges_can_be_asked() {
    prepare_process();
    prepare_process();
    is_elevated().unwrap();
}

#[cfg(not(windows))]
#[test]
fn listing_the_monitors_is_not_written_yet_outside_windows() {
    let listed = ip_platform::monitors();
    assert!(matches!(
        listed,
        Err(ip_platform::PlatformError::Unsupported(_))
    ));
}
