//! Cadence, skipping, brightness, stop. The waits and their lengths are deduced
//! from `BeadaPanelDeviceTask.cs:202-281`, run here on the fake clock.

mod fakes;

use std::time::Duration;

use fakes::{Journal, Plan, Step, picture, run};
use ip_frame::{JpegError, Rotation};
use ip_panels::{PanelError, RepeatPolicy};
use ip_transport::StopSignal;

fn show(value: u8) -> Step {
    Step::Show(picture(value))
}

#[test]
fn frames_leave_at_the_target_rate_after_the_start_delay() {
    let journal = Journal::default();
    let lines = run(&journal, Plan::default(), vec![show(1), show(2), show(3)]);
    // One more tick finds the script over, raises the stop and ends the wait.
    let expected = [
        "300 open 100",
        "300 send 1",
        "366 send 2",
        "432 send 3",
        "498 close",
    ];
    assert_eq!(lines, expected);
}

// 100 ms of send time gives a period of 90 ms, already spent: no wait at all.
#[test]
fn a_slow_panel_sets_the_pace() {
    let journal = Journal::default();
    let plan = Plan {
        send_takes: Duration::from_millis(100),
        ..Plan::default()
    };
    let lines = run(&journal, plan, vec![show(1), show(2)]);
    assert_eq!(lines[1..3], ["300 send 1", "400 send 2"]);
}

#[test]
fn a_panel_that_takes_repeats_gets_the_same_picture_again() {
    let journal = Journal::default();
    let frame = picture(1);
    let steps = vec![Step::Show(frame.clone()), Step::Show(frame), Step::Nothing];
    let lines = run(&journal, Plan::default(), steps);
    assert_eq!(lines[1..3], ["300 send 1", "366 send 1"]);
    assert_eq!(lines.len(), 4, "nothing is sent when there is no picture");
}

#[test]
fn a_panel_that_allows_it_is_spared_an_unchanged_picture() {
    let journal = Journal::default();
    let plan = Plan {
        repeat: RepeatPolicy::Skip,
        ..Plan::default()
    };
    let (first, second) = (picture(1), picture(2));
    let steps = vec![
        Step::Show(first.clone()),
        Step::Show(first),
        Step::Show(second.clone()),
        Step::Brightness(40),
        Step::Show(second.clone()),
        Step::Rotate(Rotation::Deg90),
        Step::Show(second.clone()),
        Step::Show(second),
    ];
    let lines = run(&journal, plan, steps);
    let sends: Vec<_> = lines
        .iter()
        .filter(|line| !line.ends_with("close"))
        .collect();
    // A change of brightness or rotation makes the picture due again.
    let expected = [
        "300 open 100",
        "300 send 1",
        "432 send 2",
        "564 brightness 40",
        "564 send 2",
        "696 plan Deg90",
        "696 send 2",
    ];
    assert_eq!(sends, expected);
}

#[test]
fn a_brightness_above_100_is_limited_before_it_reaches_the_driver() {
    let journal = Journal::default();
    let steps = vec![Step::Brightness(40), Step::Brightness(250), Step::Nothing];
    let lines = run(&journal, Plan::default(), steps);
    assert_eq!(lines[1..3], ["366 brightness 40", "432 brightness 100"]);
}

#[test]
fn a_stop_during_the_start_delay_opens_nothing() {
    let journal = Journal::default();
    let stop = StopSignal::new();
    journal.clock.stop_at(Duration::from_millis(100), &stop);
    let mut driver = fakes::FakeDriver::new(journal.clone(), Plan::default());
    let mut feed = fakes::ScriptFeed::new(journal.clone(), stop.clone(), vec![show(1)]);
    let mut observer = journal.clone();
    let job = ip_panels::PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut observer,
    };
    let context = ip_panels::RunContext::new(&journal.clock, &stop);
    ip_panels::run_panel(job, &ip_panels::LifecyclePolicy::default(), context);
    assert!(journal.lines().is_empty());
}

#[test]
fn a_new_quality_reaches_the_driver_and_makes_the_picture_due() {
    let journal = Journal::default();
    let plan = Plan {
        repeat: RepeatPolicy::Skip,
        ..Plan::default()
    };
    let frame = picture(1);
    let steps = vec![
        Step::Show(frame.clone()),
        Step::Quality(70),
        Step::Show(frame),
    ];
    let lines = run(&journal, plan, steps);
    assert_eq!(lines[2..4], ["432 quality 70", "432 send 1"]);
}

// A panel whose tile failed wants the whole picture again, changed or not.
#[test]
fn a_session_that_asks_again_gets_the_unchanged_picture() {
    let journal = Journal::default();
    let plan = Plan {
        repeat: RepeatPolicy::Skip,
        unsettled: 1,
        ..Plan::default()
    };
    let frame = picture(1);
    let steps = vec![
        Step::Show(frame.clone()),
        Step::Show(frame.clone()),
        Step::Show(frame),
    ];
    let lines = run(&journal, plan, steps);
    let expected = ["300 open 100", "300 send 1", "366 send 1", "498 close"];
    assert_eq!(lines, expected);
}

// The C# drops the picture and ends the panel, which is then opened again for
// ever. Here the panel stays open and the next picture is tried.
#[test]
fn a_picture_too_large_is_dropped_without_a_restart() {
    let journal = Journal::default();
    let too_large = PanelError::Jpeg(JpegError::TooLarge {
        max_bytes: 4,
        size: 5,
        quality: 10,
    });
    let plan = Plan {
        repeat: RepeatPolicy::Skip,
        sends: [Err(too_large)].into(),
        ..Plan::default()
    };
    let first = picture(1);
    let steps = vec![
        Step::Show(first.clone()),
        Step::Show(first),
        Step::Show(picture(2)),
    ];
    let lines = run(&journal, plan, steps);
    let dropped = "300 dropped JPEG: JPEG of 5 bytes at quality 10 exceeds the limit of 4";
    let expected = [
        "300 open 100",
        "300 send 1",
        dropped,
        "432 send 2",
        "498 close",
    ];
    assert_eq!(lines, expected);
}
