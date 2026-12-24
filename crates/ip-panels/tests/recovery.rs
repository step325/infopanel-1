//! Reconnection and restarts. The delays 1, 1, 1 then 5 s are those of the C#
//! device tasks (`JonsboPanelDeviceTask.cs`); the families of this crate are
//! started again by a supervisor, every second and 300 ms later for ever
//! (`BeadaPanelTask.cs`, `BeadaPanelDeviceTask.cs:89`). Deduced from reading.

mod fakes;

use std::collections::VecDeque;

use fakes::{Journal, Plan, Step, picture, run, unplugged};
use ip_panels::{LifecyclePolicy, PanelError};

fn show(value: u8) -> Step {
    Step::Show(picture(value))
}

fn times(lines: &[String], ending: &str) -> Vec<String> {
    let found = lines.iter().filter(|line| line.contains(ending));
    found
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect()
}

#[test]
fn failed_openings_are_retried_with_growing_waits() {
    let journal = Journal::default();
    let plan = Plan {
        openings: VecDeque::from(vec![Err(PanelError::NotFound); 5]),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![]);
    let expected = ["300", "1300", "2300", "3300", "8300", "13300"];
    assert_eq!(times(&lines, "open"), expected);
    assert_eq!(times(&lines, "failed panel not found").len(), 5);
}

#[test]
fn a_panel_restarted_by_a_supervisor_is_never_waited_for_longer() {
    let journal = Journal::default();
    let plan = Plan {
        openings: VecDeque::from(vec![Err(PanelError::NotFound); 5]),
        policy: LifecyclePolicy::supervised(),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![]);
    let expected = ["300", "1600", "2900", "4200", "5500", "6800"];
    assert_eq!(times(&lines, "open"), expected);
}

#[test]
fn a_frame_that_leaves_starts_the_waits_over() {
    let journal = Journal::default();
    let mut openings = VecDeque::from(vec![Err(PanelError::NotFound); 4]);
    openings.push_back(Ok(()));
    let plan = Plan {
        openings,
        sends: VecDeque::from([Ok(()), Err(unplugged())]),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![show(1), show(2)]);
    let opened = times(&lines, "open");
    // Fifth opening at 8300, two sends 66 ms apart, then 1000 ms again.
    assert_eq!(opened[4..], ["8300", "9366"]);
}

#[test]
fn a_send_that_fails_closes_the_panel_and_opens_it_again() {
    let journal = Journal::default();
    let plan = Plan {
        sends: VecDeque::from([Err(unplugged())]),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![show(1), show(2)]);
    let expected = [
        "300 open 100",
        "300 send 1",
        "300 close",
        "300 failed transport: device disconnected",
        "1300 open 100",
        "1300 send 2",
    ];
    assert_eq!(lines[..6], expected);
}

// The defect of `BeadaPanelDeviceTask.cs:243`: a render error leaves the C#
// panel frozen for ever.
#[test]
fn a_drawing_that_fails_restarts_the_panel() {
    let journal = Journal::default();
    let lines = run(&journal, Plan::default(), vec![Step::Fail, show(2)]);
    let expected = [
        "300 open 100",
        "300 close",
        "300 failed drawing failed: broken profile",
        "1300 open 100",
        "1300 send 2",
    ];
    assert_eq!(lines[..5], expected);
}

#[test]
fn a_drawing_that_panics_restarts_the_panel_too() {
    let journal = Journal::default();
    let lines = run(&journal, Plan::default(), vec![Step::Panic, show(2)]);
    assert_eq!(lines[1], "300 close");
    assert!(lines[2].contains("drawing failed"), "{}", lines[2]);
    assert_eq!(lines[4], "1300 send 2");
}

#[test]
fn a_stop_asked_while_opening_ends_without_a_retry() {
    let journal = Journal::default();
    let plan = Plan {
        openings: VecDeque::from([Err(PanelError::Stopped)]),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![show(1)]);
    assert_eq!(lines, ["300 open 100"]);
}

// A stop is no failure, but what the exit sequence then says is one to tell.
#[test]
fn a_failed_exit_sequence_after_a_stop_is_told() {
    let journal = Journal::default();
    let plan = Plan {
        sends: VecDeque::from([Err(PanelError::Stopped)]),
        closings: VecDeque::from([Err(PanelError::Unfinished(7))]),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![show(1)]);
    let failed = "300 failed message cut short, 7 bytes still expected by the panel";
    assert_eq!(lines[1..4], ["300 send 1", "300 close", failed]);
}
