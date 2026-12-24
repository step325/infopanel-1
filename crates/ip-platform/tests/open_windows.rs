//! Opening through the shell, under Wine: once with its Explorer, once with Explorer kept
//! from starting. Both are run by `tests/run_all_tests.sh`, apart, and ignored otherwise:
//! on real Windows the first would open a window and the second needs no Explorer. That
//! Explorer of real Windows opens what it is asked, with the rights of the user, is still
//! to be observed.

#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::fs;
use std::thread;
use std::time::Duration;

use claim::Data;
use ip_platform::{ADDRESSES, PlatformError, open_in_system, running_processes};

/// What Wine would start for a text file, a folder and an address, without `.exe`.
const OPENERS: [&str; 4] = ["notepad", "winefile", "winebrowser", "start"];

fn openers() -> Vec<String> {
    let running = running_processes().into_iter();
    let mut found: Vec<String> = running
        .map(|name| name.to_lowercase())
        .filter(|name| OPENERS.contains(&name.as_str()))
        .collect();
    found.sort();
    found
}

/// Says that the calls to the shell are well formed, not that anything gets opened.
#[test]
#[ignore = "run by tests/run_all_tests.sh under Wine"]
fn wine_explorer_takes_the_request_and_starts_nothing() {
    let data = Data::new("shell");
    let before = openers();
    open_in_system(data.0.to_str().unwrap()).unwrap();
    thread::sleep(Duration::from_secs(2));
    assert_eq!(openers(), before);
}

#[test]
#[ignore = "run by tests/run_all_tests.sh under Wine, with explorer.exe disabled"]
fn without_the_shell_of_the_user_nothing_is_opened() {
    let data = Data::new("noshell");
    let file = data.0.join("a.txt");
    fs::write(&file, "x").unwrap();
    let before = openers();
    let folder = data.0.to_str().unwrap();
    for target in [file.to_str().unwrap(), folder, ADDRESSES[0]] {
        let refused = open_in_system(target);
        assert!(
            matches!(&refused, Err(PlatformError::NotOpened(what)) if what.starts_with(target)),
            "{target}: {refused:?}"
        );
    }
    thread::sleep(Duration::from_secs(2));
    assert_eq!(openers(), before);
}
