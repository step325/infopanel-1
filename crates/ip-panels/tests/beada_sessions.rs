//! Whole sessions against those of `BeadaPanelDeviceTask.cs`, run unchanged by
//! `tools/oracle/beada` on a recording USB: endpoints, deadlines and bytes are
//! observed.
#![cfg(feature = "beada")]

mod fakes;
mod panel;

use std::time::Duration;

use fakes::{Journal, ScriptFeed, Step};
use ip_panels::{LifecyclePolicy, PanelDriver, PanelJob, run_panel};
use ip_transport::Operation;
use panel::{Bench, model_6, queue_query, solid, writes};

const RED: [u8; 2] = [0x00, 0xf8];

fn observed(scenario: &str) -> Vec<String> {
    let lines = include_str!("data/sessions.txt").lines();
    lines
        .filter_map(|line| line.strip_prefix(scenario)?.strip_prefix(' '))
        .filter(|line| line.starts_with('W'))
        .map(str::to_owned)
        .collect()
}

/// Runs the lifecycle on the bench with a saved brightness of 50.
fn run(bench: &Bench, steps: Vec<Step>) {
    let journal = Journal::on(bench.clock.clone());
    let mut driver = bench.driver();
    let mut feed = ScriptFeed::new(journal.clone(), bench.stop.clone(), steps).saved_brightness(50);
    let mut observer = journal;
    let job = PanelJob {
        driver: &mut driver as &mut dyn PanelDriver,
        feed: &mut feed,
        observer: &mut observer,
    };
    run_panel(job, &LifecyclePolicy::default(), bench.context());
}

fn two_frames(width: u32, height: u32) -> Vec<Step> {
    let frame = solid(width, height, RED);
    vec![
        Step::Show(frame.clone()),
        Step::Brightness(80),
        Step::Show(frame),
    ]
}

fn session_matches(scenario: &str, reply: &[u8], size: (u32, u32)) {
    let bench = Bench::new();
    queue_query(&bench.panel, reply);
    queue_query(&bench.panel, reply);
    run(&bench, two_frames(size.0, size.1));
    let expected = observed(scenario);
    assert_eq!(expected.len(), 11, "{scenario}");
    assert_eq!(writes(&bench.panel), expected, "{scenario}");
}

#[test]
fn a_write_through_session_is_that_of_the_csharp() {
    session_matches("write-through", &model_6(), (480, 1280));
}

// Version 1: the old tags and the mapped brightness; the size is the reported one.
#[test]
fn a_version_1_session_is_that_of_the_csharp() {
    session_matches("legacy", &panel::legacy(), (64, 32));
}

// The C# cancels its 1000 ms wait and sends nothing more, leaving the backlight
// as it was (observed). The exit sequence is sent here: the light goes off. No
// picture was announced, so none is sent.
#[test]
fn a_stop_during_the_wait_after_the_reset_still_turns_the_light_off() {
    let bench = Bench::new();
    queue_query(&bench.panel, &model_6());
    queue_query(&bench.panel, &model_6());
    bench.clock.stop_at(Duration::from_millis(800), &bench.stop);
    run(&bench, vec![]);
    let mut expected = observed("stopped-in-wait");
    assert_eq!(expected.len(), 3);
    let off = observed("write-through");
    expected.push(off[8].clone());
    assert!(off[8].ends_with("003c6800"));
    assert_eq!(writes(&bench.panel), expected);
}

// Deduced from `BeadaPanelDeviceTask.cs:174-182`.
#[test]
fn a_second_passes_between_the_reset_and_the_backlight() {
    let bench = Bench::new();
    let session = bench.open(&model_6()).ok().unwrap();
    drop(session);
    let records = bench.panel.records();
    let written: Vec<_> = records
        .iter()
        .filter(|record| matches!(record.operation, Operation::BulkWrite { .. }))
        .map(|record| record.at.as_millis())
        .collect();
    // Two drains of 50 ms before each query, then reset, wait, light, start tag.
    assert_eq!(written, [100, 200, 200, 1200, 1200]);
}
