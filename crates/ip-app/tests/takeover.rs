//! A second start that finds the program not answering. The nearest tests are those of
//! `second_start.rs`, where nobody can be asked.

#![allow(clippy::unwrap_used)]

mod common;

use std::cell::RefCell;
use std::path::PathBuf;
use std::time::Duration;

use common::Scratch;
use ip_app::takeover::{OtherProgram, claim_or_end_other, same_program};
use ip_platform::{Answer, Claim, Instance, claim_within, record_process};
use ip_store::DataDir;

/// How long a start waits here for a first that will not answer.
const WAIT: Duration = Duration::from_millis(600);

/// A program that holds the data folder and never answers, with a user who says
/// `agrees`. Ending it gives its claim up.
struct Hung {
    held: RefCell<Option<Instance>>,
    ours: bool,
    agrees: bool,
    asked: RefCell<Vec<u32>>,
}

impl OtherProgram for Hung {
    type Process = ();

    fn find(&self, _number: u32) -> Option<()> {
        self.ours.then_some(())
    }

    fn ask(&self, number: u32) -> bool {
        self.asked.borrow_mut().push(number);
        self.agrees
    }

    fn end(&self, (): ()) -> bool {
        self.held.borrow_mut().take().is_some()
    }
}

/// What a second start gets, and the processes the user was asked about.
fn second(ours: bool, agrees: bool) -> (Option<Claim>, Vec<u32>) {
    let scratch = Scratch::new();
    let data: PathBuf = scratch.path().join("data");
    let Claim::First(first) = claim_within(&data, WAIT).unwrap() else {
        unreachable!("a folder of this test alone");
    };
    record_process(&DataDir::new(&data)).unwrap();
    let hung = Hung {
        held: RefCell::new(Some(first)),
        ours,
        agrees,
        asked: RefCell::default(),
    };
    let found = claim_or_end_other(&hung, || claim_within(&data, WAIT)).unwrap();
    (found, hung.asked.into_inner())
}

#[test]
fn a_hung_program_is_ended_when_the_user_agrees_and_its_place_is_taken() {
    let (found, asked) = second(true, true);
    assert!(matches!(found, Some(Claim::First(_))), "{found:?}");
    assert_eq!(asked, [std::process::id()]);
}

#[test]
fn a_hung_program_is_left_when_the_user_says_no() {
    let (found, asked) = second(true, false);
    assert!(found.is_none(), "{found:?}");
    assert_eq!(asked.len(), 1);
}

#[test]
fn a_process_that_is_not_this_program_is_never_offered() {
    let (found, asked) = second(false, true);
    let silent = matches!(
        found,
        Some(Claim::Running {
            answer: Answer::Silent,
            ..
        })
    );
    assert!(silent, "{found:?}");
    assert!(asked.is_empty());
}

#[test]
fn a_program_is_known_by_the_name_of_its_file() {
    let here = r"C:\Tools\infopanel-rs.exe";
    assert!(same_program(here, r"D:\Old\InfoPanel-RS.EXE"));
    assert!(same_program("/usr/bin/infopanel-rs", "/opt/infopanel-rs"));
    assert!(!same_program(here, r"C:\Tools\InfoPanel.exe"));
    assert!(!same_program("", ""));
}
