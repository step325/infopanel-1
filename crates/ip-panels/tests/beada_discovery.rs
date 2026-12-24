//! Search, `GetPanelInfo` and the startup drain. The drain and the reply on
//! `0x81` are those of the Linux port (`BeadaPanelHelper.cs`), deduced from
//! reading; the Windows program has neither.
#![cfg(feature = "beada")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod panel;

use std::time::Duration;

use ip_panels::beada::discover;
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{FakeDevice, Operation, TransportError, TransportKind};
use panel::{Bench, SAVED_ID, listed, model_6, queue_query, reply, writes};

const SILENT: TransportError = TransportError::Timeout { transferred: 0 };

fn serials(bench: &Bench) -> Vec<String> {
    let mut links = bench.links();
    let found = discover(&mut links, bench.context()).unwrap();
    found
        .into_iter()
        .map(|(_, info)| info.serial_number)
        .collect()
}

/// The reads of the journal as `endpoint timeout`.
fn reads(panel: &FakeDevice) -> Vec<String> {
    let records = panel.records().into_iter();
    records
        .filter_map(|record| match record.operation {
            Operation::BulkRead { endpoint, .. } => Some(format!(
                "{:02x} {}",
                endpoint.address(),
                record.timeout?.as_millis()
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn what_is_queued_is_read_before_the_panel_is_asked() {
    let bench = Bench::new();
    queue_query(&bench.panel, &model_6());
    assert_eq!(serials(&bench), ["ABC123"]);
    assert_eq!(reads(&bench.panel), ["82 50", "81 50", "82 1000"]);
    let operations = bench.panel.operations();
    assert!(matches!(operations[1], Operation::BulkRead { .. }));
    assert!(matches!(operations[3], Operation::BulkWrite { .. }));
}

#[test]
fn a_queued_description_serves_when_the_question_cannot_be_asked() {
    let bench = Bench::new();
    bench.panel.push_read(&model_6());
    bench.panel.push_read_error(SILENT);
    bench.panel.fail_write(0, SILENT);
    assert_eq!(serials(&bench), ["ABC123"]);
    // `0x81` is not drained once `0x82` has given a description.
    assert_eq!(reads(&bench.panel), ["82 50", "82 50"]);
}

#[test]
fn an_answer_on_0x81_is_taken_when_0x82_stays_silent() {
    let bench = Bench::new();
    for _ in 0..3 {
        bench.panel.push_read_error(SILENT);
    }
    bench.panel.push_read(&model_6());
    assert_eq!(serials(&bench), ["ABC123"]);
    let expected = ["82 50", "81 50", "82 1000", "81 500"];
    assert_eq!(reads(&bench.panel), expected);
}

// `BeadaPanelHelper.cs:90-93`: the answer of a path is kept 2 s.
#[test]
fn a_description_is_kept_for_two_seconds() {
    let bench = Bench::new();
    queue_query(&bench.panel, &model_6());
    assert_eq!(serials(&bench), ["ABC123"]);
    bench.clock.advance(Duration::from_millis(1999));
    assert_eq!(serials(&bench), ["ABC123"]);
    assert_eq!(writes(&bench.panel).len(), 1);
    bench.clock.advance(Duration::from_millis(1));
    queue_query(&bench.panel, &model_6());
    assert_eq!(serials(&bench), ["ABC123"]);
    assert_eq!(writes(&bench.panel).len(), 2);
}

#[test]
fn the_saved_panel_is_picked_among_several_and_the_silent_ones_are_skipped() {
    let bench = Bench::new();
    let other = FakeDevice::with_clock(bench.clock.clone());
    bench.opener.set_device("usb-0", other.clone());
    bench.enumerator.set_devices(vec![
        listed("gone", "id-0"),
        listed("usb-0", "id-1"),
        listed("usb-1", SAVED_ID),
    ]);
    queue_query(&other, &reply(2, 1, 2, (0, 0), "OTHER"));
    queue_query(&bench.panel, &model_6());
    queue_query(&bench.panel, &model_6());
    let session = bench
        .driver()
        .open(PanelSettings::default(), bench.context());
    assert!(session.is_ok());
    assert_eq!(writes(&other).len(), 1, "asked, not chosen");
    let paths: Vec<_> = bench
        .opener
        .openings()
        .into_iter()
        .map(|o| o.path)
        .collect();
    assert_eq!(paths, ["gone", "usb-0", "usb-1", "usb-1"]);
    let interfaces = bench.opener.openings();
    assert!(interfaces.iter().all(|o| o.interface == Some(0)));
}

#[test]
fn no_matching_panel_is_reported_as_not_found() {
    let bench = Bench::new();
    bench.enumerator.set_devices(vec![]);
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(refused, Some(PanelError::NotFound));
    bench.enumerator.fail_next(TransportError::AccessDenied);
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    let denied = PanelError::Transport(TransportError::AccessDenied);
    assert_eq!(refused, Some(denied));
}

#[test]
fn a_stop_ends_the_search_before_any_device_is_opened() {
    let bench = Bench::new();
    bench.stop.stop();
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(refused, Some(PanelError::Stopped));
    assert!(bench.opener.openings().is_empty());
    assert!(bench.panel.operations().is_empty());
    assert_eq!(TransportKind::Bulk, listed("p", "i").kind);
}
