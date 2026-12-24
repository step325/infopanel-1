//! A copy older than the list saved last. Nearest:
//! `an_unread_copy_stays_while_other_profiles_are_opened` (design_session.rs), which asks
//! over changes never saved; after a save there are none, and the file holds the newer
//! work. It also has no place left for the case of a program started again.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::path::Path;
use std::time::{Duration, SystemTime};

use common::*;

/// Makes the copy an hour old, older than the file beside it.
fn backdate(path: &Path) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    let earlier = SystemTime::now() - Duration::from_secs(3600);
    file.set_modified(earlier).unwrap();
}

#[test]
fn a_copy_older_than_the_saved_list_says_so() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("file", 0, 0)]);
    let copy = leave_a_copy(&state, "old");
    // A folder in its place: a failure of the disk.
    let aside = copy.with_extension("aside");
    std::fs::rename(&copy, &aside).unwrap();
    std::fs::create_dir(&copy).unwrap();
    let mut ui = design_on(state);
    std::fs::remove_dir(&copy).unwrap();
    std::fs::rename(&aside, &copy).unwrap();
    click(&mut ui, "+ Shape");
    // The clock of the file system is coarse: the save is told from the copy.
    std::thread::sleep(Duration::from_millis(100));
    click(&mut ui, "Save*");
    menu(&mut ui, "Home");
    menu(&mut ui, "Design");
    assert!(says(&ui, "older list"), "told before it is taken");
    assert!(!says(&ui, "never saved"));
}

#[test]
fn a_program_started_again_says_so_too() {
    let dir = TempDir::new();
    let state = design_state(&dir, vec![text_at("file", 0, 0)]);
    backdate(&leave_a_copy(&state, "old"));
    let mut ui = design_on(state);
    assert!(says(&ui, "older list"));
    click(&mut ui, "Discard");
    assert_eq!(tree(&ui), "file");
}
