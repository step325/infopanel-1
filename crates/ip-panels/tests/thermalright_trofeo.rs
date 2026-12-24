//! Trofeo sessions, on HID and switched to bulk, replayed against those of the
//! original device task, observed by `tools/oracle/thermalright`. The pauses
//! between writes are read from the C#, not observed.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::time::Duration;

use ip_panels::thermalright::{Pixels, ThermalrightModel, trofeo_message};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{Operation, ReportId, TransportKind};
use tr::{Bench, Case, TROFEO, cases, fitting, journal, line, model, pattern};

fn case(name: &str) -> Case {
    cases(TROFEO).into_iter().find(|c| c.name == name).unwrap()
}

fn bench(case: &Case) -> Bench {
    let mut bench = Bench::trofeo(&case.saved);
    if !case.bulk.is_empty() {
        bench = bench.with_bulk(&case.bulk);
    }
    for reply in &case.replies {
        bench.panel.push_read(reply);
    }
    bench
}

/// The lines of a picture built by the message builder, as the original writes
/// them: the RGB565 pictures cannot be any bytes.
fn built(model: &ThermalrightModel, length: usize, bulk: bool) -> Vec<String> {
    let message = trofeo_message(model, &pattern(length));
    let reports = message.chunks(512);
    reports
        .map(|report| match bulk {
            true => format!("W 02 500 {}", line(report)),
            false => format!("H 5000 {}", line(&[&[0][..], report].concat())),
        })
        .collect()
}

fn replay(case: &Case) {
    let bench = bench(case);
    bench.encoder.sized(case.data.unwrap_or(10));
    let mut driver = bench.driver();
    let settings = PanelSettings::with_brightness(case.brightness);
    let mut session = driver.open(settings, bench.context()).ok().unwrap();
    let identity = driver.identity().get().unwrap();
    let model = identity.model;
    let mut ours = journal(&bench.panel);
    match case.data {
        Some(length) if model.pixels != Pixels::Jpeg => {
            ours.extend(built(model, length, !case.bulk.is_empty()));
        }
        _ => {
            let picture = fitting(session.as_ref(), [18, 52, 86]);
            session.send(&picture, bench.context()).unwrap();
            ours = journal(&bench.panel);
        }
    }
    assert_eq!(ours, case.journal, "{}", case.name);
    let serial = identity.serial_number.unwrap_or_default();
    assert_eq!(model.enum_name, case.result[0], "{}", case.name);
    assert_eq!(serial, case.result[2], "{}", case.name);
}

#[test]
fn sessions_match_the_original() {
    let all = cases(TROFEO);
    let mut replayed = 0;
    for case in all.iter().filter(|c| c.name != "silent") {
        replay(case);
        replayed += 1;
    }
    assert_eq!(replayed, 21);
}

#[test]
fn a_silent_panel_is_tried_three_times() {
    let case = case("silent");
    let bench = bench(&case);
    let error = bench.open().err().unwrap();
    assert!(matches!(error, PanelError::Handshake(_)), "{error:?}");
    assert_eq!(journal(&bench.panel), case.journal);
    let millis = |m| Duration::from_millis(m);
    let tries = [[50, 200].map(millis); 3];
    let mut waits = tries[0].to_vec();
    for next in &tries[1..] {
        waits.push(millis(500));
        waits.extend(next);
    }
    assert_eq!(bench.clock.sleeps(), waits);
}

#[test]
fn every_report_carries_the_number_zero_apart_from_its_512_bytes() {
    let bench = Bench::trofeo("TrofeoVision");
    bench.encoder.sized(1000);
    let mut session = bench.greeted();
    let picture = fitting(session.as_ref(), [0; 3]);
    session.send(&picture, bench.context()).unwrap();
    let operations = bench.panel.operations().into_iter();
    let reports: Vec<_> = operations
        .filter_map(|operation| match operation {
            Operation::HidWrite { id, data } => Some((id, data.len())),
            _ => None,
        })
        .collect();
    assert_eq!(reports, [(ReportId::Unnumbered, 512); 3]);
}

/// The pauses that follow the reports of one picture of this model.
fn pauses(saved: &str, bulk: bool) -> Vec<Duration> {
    let mut bench = Bench::trofeo(saved);
    if bulk {
        bench = bench.with_bulk(&[vec![0x02]]);
    }
    bench.encoder.sized(1000);
    let mut session = bench.greeted();
    let before = bench.clock.sleeps().len();
    let picture = fitting(session.as_ref(), [0; 3]);
    session.send(&picture, bench.context()).unwrap();
    bench.clock.sleeps().split_off(before)
}

#[test]
fn the_pauses_are_those_of_the_c_sharp() {
    let ms = Duration::from_millis;
    assert_eq!(pauses("TrofeoVision", false), [ms(1)]);
    assert_eq!(pauses("TrofeoVision", true), [ms(1)]);
    // 240x320 RGB565 is 301 reports: a pause every 32, then 20 ms.
    assert_eq!(model("FrozenWarframe").pixels, Pixels::Rgb565);
    assert_eq!(pauses("FrozenWarframe", false), {
        let mut waits = vec![ms(1); 9];
        waits.push(ms(20));
        waits
    });
    assert_eq!(pauses("FrozenWarframe", true), [ms(1)]);
}

#[test]
fn the_hid_interface_stays_open_beside_the_bulk_one_and_nothing_is_said_at_the_end() {
    let bench = Bench::trofeo("TrofeoVision").with_bulk(&[vec![0x02]]);
    let session = bench.greeted();
    let closed = |kind| Operation::Closed(kind);
    let operations = bench.panel.operations();
    assert!(!operations.contains(&closed(TransportKind::Hid)));
    let sent = bench.panel.sent().len();
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(bench.panel.sent().len(), sent);
    let operations = bench.panel.operations();
    assert!(operations.contains(&closed(TransportKind::Hid)));
    assert!(operations.contains(&closed(TransportKind::Bulk)));
    let openings = bench.opener.openings();
    assert_eq!(openings[1].interface, Some(0));
}

#[test]
fn a_bulk_interface_that_cannot_be_opened_leaves_the_pictures_on_hid() {
    let bench = Bench::trofeo("TrofeoVision").with_bulk(&[vec![0x02]]);
    let gone = ip_transport::FakeDevice::new();
    gone.disconnect();
    bench.opener.set_device("usb-2", gone);
    let mut session = bench.greeted();
    bench.encoder.sized(10);
    let picture = fitting(session.as_ref(), [0; 3]);
    session.send(&picture, bench.context()).unwrap();
    assert!(journal(&bench.panel).last().unwrap().starts_with("H 5000"));
}
