//! Whole sessions against those of `TuringPanelUsbDeviceTask.cs` (with
//! `LcdDriver.TuringSmartScreen.dll`) and `LianLiPanelDeviceTask.cs`, run
//! unchanged by `tools/oracle/turing` on a recording USB: endpoints, deadlines,
//! order, arguments and picture lengths are observed. The time and date fields
//! are zeroed on both sides; `des_time.rs` checks them.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;
mod fakes;

use std::time::Duration;

use des::{Bench, answer, journal, level, observed, red, saved};
use fakes::{Journal, ScriptFeed, Step};
use ip_panels::{LifecyclePolicy, PanelDriver, PanelJob, RunContext, run_panel};

/// Queues one answer for every read of the scenario, chosen by the command
/// before it and by whether a brightness has been sent.
fn script(bench: &Bench, lines: &[String], mut rule: impl FnMut(&str, bool) -> Option<Vec<u8>>) {
    let (mut last, mut lit) = ("", false);
    for line in lines {
        if let Some((_, command)) = line.split_once(" cmd ") {
            last = &command[..2];
            lit |= last == "0e";
        }
        if line.starts_with('R') {
            answer(&bench.panel, rule(last, lit).as_deref());
        }
    }
}

/// Two frames around a change of brightness, through the lifecycle.
fn run_two_frames(lian_li: bool, scenario: &str, rule: fn(&str, bool) -> Option<Vec<u8>>) {
    let bench = Bench::new(lian_li);
    let expected = observed(lian_li, scenario);
    script(&bench, &expected, rule);
    let frame = red(480, 1920);
    let steps = vec![
        Step::Show(frame.clone()),
        Step::Brightness(80),
        Step::Show(frame),
    ];
    let events = Journal::on(bench.clock.clone());
    let mut driver = bench.driver();
    let mut feed = ScriptFeed::new(events.clone(), bench.stop.clone(), steps).saved(saved(50));
    let mut observer = events;
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut observer,
    };
    run_panel(job, &LifecyclePolicy::default(), bench.context());
    assert!(expected.len() > 30, "{scenario}");
    assert_eq!(journal(&bench.panel), expected, "{scenario}");
}

#[test]
fn a_session_is_that_of_the_csharp() {
    for lian_li in [false, true] {
        run_two_frames(lian_li, "normal", |_, _| Some(level(0)));
    }
}

#[test]
fn a_lian_li_that_does_not_acknowledge_its_pictures_goes_on() {
    run_two_frames(true, "silent-image", |last, _| {
        (!matches!(last, "65" | "66")).then(|| level(0))
    });
}

fn opening_fails(scenario: &str, rule: fn(&str, bool) -> Option<Vec<u8>>) {
    for lian_li in [false, true] {
        let bench = Bench::new(lian_li);
        let expected = observed(lian_li, scenario);
        script(&bench, &expected, rule);
        // The C# gives each command of its exit sequence a full deadline; the
        // budget of 3 s shared here would shorten the last one (`des_exit.rs`).
        let context = RunContext {
            exit_budget: Duration::from_secs(10),
            ..bench.context()
        };
        assert!(bench.driver().open(saved(50), context).is_err());
        assert!(!expected.is_empty(), "{scenario}");
        assert_eq!(journal(&bench.panel), expected, "{lian_li} {scenario}");
    }
}

#[test]
fn a_screen_that_does_not_answer_gets_the_exit_sequence() {
    opening_fails("sync-fails", |_, _| None);
}

#[test]
fn an_answer_of_511_bytes_is_no_answer() {
    opening_fails("short-reply", |_, _| Some(vec![0; 511]));
}

#[test]
fn a_screen_deaf_after_the_brightness_gets_the_exit_sequence() {
    opening_fails("no-sync-after-light", |last, lit| {
        (!(last == "0a" && lit)).then(|| level(0))
    });
}

#[test]
fn a_turing_picture_without_an_answer_is_a_failure() {
    let bench = Bench::new(false);
    let expected = observed(false, "silent-image");
    script(&bench, &expected, |last, _| {
        (last != "65").then(|| level(0))
    });
    let mut session = bench
        .driver()
        .open(saved(50), bench.context())
        .ok()
        .unwrap();
    assert!(session.send(&red(480, 1920), bench.context()).is_err());
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(journal(&bench.panel), expected);
}

fn one_frame(scenario: &str, rule: impl FnMut(&str, bool) -> Option<Vec<u8>>) {
    let bench = Bench::new(true);
    let expected = observed(true, scenario);
    script(&bench, &expected, rule);
    let mut session = bench
        .driver()
        .open(saved(50), bench.context())
        .ok()
        .unwrap();
    session.send(&red(480, 1920), bench.context()).unwrap();
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(journal(&bench.panel), expected, "{scenario}");
}

// Above 3 the level is asked until it is 2 or less, or until there is no answer.
#[test]
fn a_full_buffer_is_waited_for_as_in_the_csharp() {
    let mut levels = [5, 5, 2].into_iter();
    one_frame("busy", move |last, _| match last {
        "65" => Some(level(5)),
        "7a" => Some(level(levels.next().unwrap_or(0))),
        _ => Some(level(0)),
    });
    one_frame("busy-silent-query", |last, _| match last {
        "65" => Some(level(5)),
        "7a" => None,
        _ => Some(level(0)),
    });
    one_frame("level-three", |last, _| {
        Some(level(if last == "65" { 3 } else { 0 }))
    });
}
