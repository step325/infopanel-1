//! Whole sessions against the journal of the original C# tasks.

#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod js;

use std::time::Duration;

use ip_panels::jpeg_serial::JpegSerialModel;
use ip_panels::{ExitBudget, PanelError, PanelSession, RepeatPolicy};
use ip_transport::SerialSettings;
use js::{Bench, case, fitting, good_reply, journal};

fn show(bench: &Bench, session: &mut Box<dyn PanelSession>, grey: u8) {
    let frame = fitting(session.as_ref(), grey);
    session.send(&frame, bench.context()).unwrap();
}

fn close(bench: &Bench, session: Box<dyn PanelSession>) {
    let context = bench.context();
    let budget = ExitBudget::new(context.clock, context.exit_budget);
    session.close(&budget).unwrap();
}

#[test]
fn a_ds916_session_is_that_of_the_c_sharp() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    let mut session = bench.open();
    show(&bench, &mut session, 1);
    show(&bench, &mut session, 2);
    close(&bench, session);
    assert_eq!(journal(&bench.port), case("ds916"));
    let settings = bench.opener.openings()[0].settings;
    let wanted = SerialSettings::new(9600).with_dtr_rts();
    assert_eq!(settings, Some(wanted));
}

#[test]
fn a_ds916_that_stays_silent_is_asked_again_after_a_second() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench.port.push_read(&[]);
    bench.port.push_read(b"VMAXB160480*1920S9");
    let mut session = bench.open_at(100).ok().unwrap();
    assert_eq!(session.description().width, 480);
    show(&bench, &mut session, 1);
    close(&bench, session);
    assert_eq!(journal(&bench.port), case("ds916-again"));
    assert!(bench.clock.sleeps().contains(&Duration::from_millis(1000)));
}

#[test]
fn a_ds916_silent_twice_ends_the_opening() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    let failed = bench.open_at(100).err();
    assert_eq!(failed, Some(PanelError::Handshake("no identity reply")));
    assert_eq!(js::writes(&bench.port).len(), 2);
}

#[test]
fn a_jl_session_is_that_of_the_c_sharp() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.port.push_read(&good_reply());
    let mut session = bench.open_at(80).ok().unwrap();
    show(&bench, &mut session, 1);
    show(&bench, &mut session, 2);
    session.set_brightness(50, bench.context()).unwrap();
    show(&bench, &mut session, 3);
    close(&bench, session);
    assert_eq!(journal(&bench.port), case("jl"));
    let settings = bench.opener.openings()[0].settings;
    let wanted = SerialSettings::new(2_000_000).with_dtr_rts();
    assert_eq!(settings, Some(wanted));
    // 200 ms before and after the reset of the pipe (`JLD:81-84`, read).
    let pauses = [Duration::from_millis(200); 2];
    assert_eq!(bench.clock.sleeps()[..2], pauses);
}

#[test]
fn a_jl_that_refuses_is_told_to_close() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.port.push_read(&js::reply(br#"{"status":500}"#));
    let failed = bench.open_at(80).err();
    assert_eq!(failed, Some(PanelError::Handshake("getDeviceInfo refused")));
    assert_eq!(journal(&bench.port), case("jl-refused"));
}

#[test]
fn a_single_byte_of_error_is_named() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.port.push_read(&js::reply(&[2]));
    let failed = bench.open_at(100).err();
    let named = "getDeviceInfo: the panel is out of memory";
    assert_eq!(failed, Some(PanelError::Handshake(named)));
}

#[test]
fn a_silent_or_garbled_jl_ends_the_opening() {
    for garbled in [vec![], vec![0x55, 0x55, 0xaa], vec![0x55, 0xaa, 6, 0, 6, 0]] {
        let bench = Bench::new(JpegSerialModel::ChillArc360);
        bench.port.push_read(&garbled);
        let failed = bench.open_at(100).err();
        assert_eq!(failed, Some(PanelError::Handshake("getDeviceInfo failed")));
    }
}

#[test]
fn the_size_the_panel_says_wins_over_that_of_the_model() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let strip = br#"{"status":200,"width":1920,"height":462}"#;
    bench.port.push_read(&js::reply(strip));
    let session = bench.open_at(100).ok().unwrap();
    let description = session.description();
    assert_eq!((description.width, description.height), (1920, 462));
    assert_eq!(description.model, "JL Chill Arc 360");
    assert_eq!(description.repeat, RepeatPolicy::Resend);
    assert_eq!(description.max_frame_bytes, Some(81_920));
}

#[test]
fn a_size_no_panel_has_is_not_believed() {
    // Our limit: the C# would allocate whatever the port says.
    for reply in [
        &br#"{"status":200,"width":100000,"height":100000}"#[..],
        br#"{"status":200,"width":-5,"height":960}"#,
        br#"{"status":200,"width":480}"#,
    ] {
        let bench = Bench::new(JpegSerialModel::ChillArc360);
        bench.port.push_read(&js::reply(reply));
        let session = bench.open_at(100).ok().unwrap();
        let description = session.description();
        assert_eq!((description.width, description.height), (480, 960));
    }
}

#[test]
fn the_panel_says_who_it_is() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench.greet();
    let mut driver = bench.driver();
    let slot = driver.identity();
    let settings = Default::default();
    let _session = ip_panels::PanelDriver::open(&mut driver, settings, bench.context());
    let identity = slot.get().unwrap();
    assert_eq!(identity.model.as_deref(), Some("VMAXB16"));
    assert_eq!(identity.serial.as_deref(), Some("S261301227"));
    assert_eq!((identity.width, identity.height), (462, 1920));
}

#[test]
fn bytes_before_the_magic_are_passed_over() {
    // The `noise` reply of the oracle, which the C# reads.
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let noisy = [vec![0x00, 0x12], good_reply()].concat();
    bench.port.push_read(&noisy);
    assert!(bench.open_at(100).is_ok());
}
