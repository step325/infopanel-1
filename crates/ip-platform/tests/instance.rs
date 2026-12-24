//! One program per data folder. Runs on Linux (lock file) and, under Wine or on Windows,
//! against the named events.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::path::PathBuf;

#[cfg(unix)]
use claim::record;
use claim::{Data, QUIET, SOON, first, listen, second};
use ip_platform::{Answer, Claim, claim_within, instance_name, record_process};
use ip_store::DataDir;

#[test]
fn a_second_start_asks_the_first_to_show_itself_and_every_time() {
    let data = Data::new("ask");
    let mut running = first(&data);
    assert!(!running.listening());
    let shown = listen(&mut running);
    assert!(running.listening());
    assert!(shown.recv_timeout(QUIET).is_err(), "nobody asked yet");
    for _ in 0..2 {
        let answered = (Answer::Shown, Some(std::process::id()));
        assert_eq!(second(&data, SOON), answered);
        shown
            .try_recv()
            .expect("shown before the second is told so");
    }
    assert!(shown.recv_timeout(QUIET).is_err(), "one request, one call");
}

#[test]
fn a_request_made_while_the_first_is_still_starting_is_not_lost() {
    let data = Data::new("early");
    let mut running = first(&data);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    listen(&mut running).recv_timeout(SOON).unwrap();
}

#[test]
fn the_first_to_come_after_the_program_ended_is_the_first_again() {
    let data = Data::new("again");
    let mut running = first(&data);
    let shown = listen(&mut running);
    drop(running);
    assert!(shown.recv_timeout(SOON).is_err(), "the listener is gone");
    first(&data);
}

#[test]
fn a_request_nobody_answered_is_not_left_for_the_next_run() {
    let data = Data::new("stale");
    let running = first(&data);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    drop(running);
    let mut running = first(&data);
    assert!(
        listen(&mut running).recv_timeout(QUIET).is_err(),
        "a request of the run before"
    );
}

#[test]
fn the_data_folder_is_not_touched_so_the_first_run_can_still_copy_into_it() {
    let data = Data::new("untouched");
    let _running = first(&data);
    second(&data, QUIET);
    assert!(!data.folder().exists());
}

#[test]
fn the_name_depends_on_the_data_folder_alone() {
    let a = instance_name(&PathBuf::from("/x/infopanel-rs"));
    assert_eq!(a, instance_name(&PathBuf::from("/x/infopanel-rs/")));
    assert_ne!(a, instance_name(&PathBuf::from("/y/infopanel-rs")));
    assert!(a.starts_with("infopanel-rs-"), "{a}");
    assert!(!a.contains(['/', '\\']), "{a}");
}

/// The number of the process is written beside the claim by an elevated program, in a
/// folder anyone of the user can write: an older file goes, and the new one is made anew.
#[test]
fn the_number_of_an_older_run_gives_way_to_that_of_this_one() {
    let data = Data::new("number");
    std::fs::write(data.number(), "1").unwrap();
    let _running = first(&data);
    let written = std::fs::read_to_string(data.number()).unwrap();
    assert_eq!(written, std::process::id().to_string());
}

/// A link that cannot be removed must not be written through. Here the folder is read
/// only; on Windows the link is held open (below).
#[cfg(unix)]
#[test]
fn nothing_is_written_through_a_link_that_cannot_be_removed() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    for hard in [true, false] {
        let data = Data::new(if hard { "held-hard" } else { "held-symbolic" });
        let outside = data.0.join("outside");
        std::fs::write(&outside, "kept").unwrap();
        if hard {
            std::fs::hard_link(&outside, data.number()).unwrap();
        } else {
            symlink(&outside, data.number()).unwrap();
        }
        // The lock is there already: nothing else has to be made in the folder.
        std::fs::write(data.0.join("data.lock"), "").unwrap();
        let mode = |mode| std::fs::set_permissions(&data.0, PermissionsExt::from_mode(mode));
        mode(0o555).unwrap();
        let claimed = claim_within(&data.folder(), QUIET);
        // Not written: whether that is told as an error depends on what is at the name.
        drop(record_process(&DataDir::strict(data.folder())));
        mode(0o755).unwrap();
        assert!(matches!(claimed, Ok(Claim::First(_))), "{claimed:?}");
        let found = std::fs::read_to_string(&outside).unwrap();
        assert_eq!(found, "kept", "hard link: {hard}");
    }
}

/// The same on Windows, where a link held open without the right to delete it cannot be
/// removed. Seen under Wine; a symbolic link needs a right real Windows may not give.
#[cfg(windows)]
#[test]
fn nothing_is_written_through_a_link_that_is_held_open() {
    use std::os::windows::fs::{OpenOptionsExt, symlink_file};

    /// `FILE_SHARE_READ | FILE_SHARE_WRITE`, without `FILE_SHARE_DELETE`.
    const NO_DELETE: u32 = 3;
    /// `FILE_FLAG_OPEN_REPARSE_POINT`: the link itself, not what it names.
    const THE_LINK: u32 = 0x0020_0000;

    for hard in [true, false] {
        let data = Data::new(if hard { "held-hard" } else { "held-symbolic" });
        let outside = data.0.join("outside");
        std::fs::write(&outside, "kept").unwrap();
        if hard {
            std::fs::hard_link(&outside, data.number()).unwrap();
        } else if symlink_file(&outside, data.number()).is_err() {
            continue;
        }
        let held = std::fs::File::options()
            .read(true)
            .share_mode(NO_DELETE)
            .custom_flags(THE_LINK)
            .open(data.number())
            .unwrap();
        assert!(std::fs::remove_file(data.number()).is_err(), "it is held");
        let claimed = claim_within(&data.folder(), QUIET);
        drop(record_process(&DataDir::strict(data.folder())));
        drop(held);
        assert!(matches!(claimed, Ok(Claim::First(_))), "{claimed:?}");
        let found = std::fs::read_to_string(&outside).unwrap();
        assert_eq!(found, "kept", "hard link: {hard}");
    }
}

/// Nearest: the test above of the older file. Here the claim alone makes none, and a link
/// at the name is left where it is.
#[cfg(unix)]
#[test]
fn the_claim_writes_no_number_and_a_link_at_its_name_is_left_alone() {
    let data = Data::new("claim-only");
    let _running = claim_within(&data.folder(), QUIET).unwrap();
    assert!(!data.number().exists(), "written by the claim");
    let outside = data.0.join("outside");
    std::fs::write(&outside, "kept").unwrap();
    std::os::unix::fs::symlink(&outside, data.number()).unwrap();
    record(&data);
    assert!(data.number().is_symlink());
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "kept");
}
