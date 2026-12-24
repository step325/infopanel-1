//! The mutex under Wine, which keeps no permissions: that a user without rights cannot
//! open it is still to be observed on Windows.

#![allow(clippy::unwrap_used)]

use std::thread;
use std::time::Duration;

use super::Locked;

#[test]
fn a_lock_keeps_another_thread_out_until_it_is_dropped() {
    let name = format!("Local\\ip-platform-lock-{}", std::process::id());
    let held = Locked::take(&name, Duration::ZERO).unwrap();
    let other = name.clone();
    let refused = thread::spawn(move || Locked::take(&other, Duration::from_millis(100)).is_err());
    assert!(refused.join().unwrap(), "taken while held");
    drop(held);
    let taken = thread::spawn(move || Locked::take(&name, Duration::from_secs(5)).is_ok());
    assert!(taken.join().unwrap(), "not given back");
}
