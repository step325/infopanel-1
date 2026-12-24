//! ChiZhu sessions replayed against those of the original device task, observed
//! by `tools/oracle/thermalright`. Where the port corrects the C# the test says
//! what each of the two does.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::time::Duration;

use ip_panels::thermalright::{Pixels, ThermalrightModel, chizhu_packet};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::TransportError;
use tr::{Bench, CHIZHU, Case, cases, chizhu_reply, fitting, journal, line, model, pattern};

/// The sessions where the port does not do what the C# does.
const CORRECTED: [&str; 4] = [
    "wonder-v2-serial",
    "unknown",
    "unknown-saved-rgb",
    "boot-always",
];

fn case(name: &str) -> Case {
    cases(CHIZHU).into_iter().find(|c| c.name == name).unwrap()
}

fn bench(case: &Case) -> Bench {
    let bench = Bench::chizhu(ThermalrightModel::from_enum_name(&case.saved));
    for reply in &case.replies {
        bench.panel.push_read(reply);
    }
    bench
}

fn replay(case: &Case) {
    let bench = bench(case);
    bench.encoder.sized(case.data.unwrap_or(10));
    let mut driver = bench.driver();
    let settings = PanelSettings::with_brightness(case.brightness);
    let mut session = driver.open(settings, bench.context()).ok().unwrap();
    let identity = driver.identity().get().unwrap();
    let model = identity.model;

    // An RGB565 picture cannot be any bytes: those go to the message builder.
    let mut ours = match case.data {
        Some(length) if model.pixels != Pixels::Jpeg => {
            let packet = chizhu_packet(model, &pattern(length));
            let mut ours = journal(&bench.panel);
            ours.push(format!("W 01 500 {}", line(&packet)));
            ours
        }
        _ => Vec::new(),
    };
    if ours.is_empty() {
        let picture = fitting(session.as_ref(), [18, 52, 86]);
        session.send(&picture, bench.context()).unwrap();
        ours = journal(&bench.panel);
    }
    assert_eq!(ours, case.journal, "{}", case.name);

    let name = format!(
        "Thermalright {} ({}x{})",
        model.name, model.width, model.height
    );
    let serial = identity.serial_number.unwrap_or_default();
    let details = identity.details.unwrap_or_default();
    let seen = [model.enum_name, &name, &serial, &details];
    assert_eq!(seen[..], case.result[..4], "{}", case.name);
}

#[test]
fn sessions_match_the_original() {
    let all = cases(CHIZHU);
    let same = all.iter().filter(|c| !CORRECTED.contains(&c.name.as_str()));
    let mut replayed = 0;
    for case in same {
        replay(case);
        replayed += 1;
    }
    assert_eq!(replayed, 20);
}

#[test]
fn the_identifier_ends_at_its_first_nul_so_a_serial_number_does_not_spoil_it() {
    let case = case("wonder-v2-serial");
    // The C# keeps the zeros and the 0x10 and takes it for a Stream Vision.
    assert_eq!(case.result[0], "StreamVision");
    let bench = bench(&case);
    let mut driver = bench.driver();
    let settings = PanelSettings::default();
    let session = driver.open(settings, bench.context()).ok().unwrap();
    let identity = driver.identity().get().unwrap();
    assert_eq!(identity.model.enum_name, "WonderVision360V2");
    assert_eq!(identity.serial_number.as_ref(), Some(&case.result[2]));
    let description = session.description();
    assert_eq!((description.width, description.height), (1600, 720));
}

#[test]
fn an_unknown_panel_with_no_saved_model_is_reported_and_sent_nothing() {
    let case = case("unknown");
    // The C# sends it a 480x480 JPEG.
    assert_eq!(case.journal.len(), 3);
    let bench = bench(&case);
    let error = bench.open().err().unwrap();
    let PanelError::UnknownModel(seen) = error else {
        panic!("{error:?}");
    };
    assert_eq!(seen, "XYZ PM=0xC8 SUB=0x00 Flags=0x05 Disp=01/02/03");
    assert_eq!(journal(&bench.panel), case.journal[..2]);
    // Nor does a silent one, of which nothing is known.
    let silent = Bench::chizhu(None);
    let error = silent.open().err().unwrap();
    assert!(matches!(error, PanelError::UnknownModel(_)), "{error:?}");
}

#[test]
fn an_unrecognized_reply_keeps_the_saved_model_with_its_pixels() {
    let case = case("unknown-saved-rgb");
    // The C# keeps the size of the saved model but sends it a JPEG (command 2).
    assert!(case.journal[2].contains(" 1234567802000000"));
    let bench = bench(&case);
    let mut session = bench.open().ok().unwrap();
    let picture = fitting(session.as_ref(), [255, 0, 0]);
    session.send(&picture, bench.context()).unwrap();
    let packet = &bench.panel.sent()[1];
    assert_eq!(packet[4..8], [3, 0, 0, 0]);
    assert_eq!(packet[64..66], [0xf8, 0x00]);
}

#[test]
fn a_panel_still_booting_after_five_attempts_is_left_for_the_next_opening() {
    let case = case("boot-always");
    let bench = bench(&case);
    let error = bench.open().err().unwrap();
    assert!(matches!(error, PanelError::Handshake(_)), "{error:?}");
    // Five times init and reply, as the C#, which then sends pictures anyway.
    assert_eq!(journal(&bench.panel), case.journal[..10]);
    assert_eq!(bench.clock.sleeps(), [Duration::from_secs(3); 4]);
}

#[test]
fn a_frame_is_followed_by_the_fifteen_milliseconds_of_the_protocol() {
    let bench = Bench::chizhu(None);
    let mut session = bench.greeted();
    let before = bench.clock.sleeps().len();
    let picture = fitting(session.as_ref(), [0; 3]);
    session.send(&picture, bench.context()).unwrap();
    assert_eq!(bench.clock.sleeps()[before..], [Duration::from_millis(15)]);
}

#[test]
fn a_stop_during_the_wait_for_a_booting_panel_ends_the_opening() {
    let bench = Bench::chizhu(None);
    let mut booting = chizhu_reply("", 0, 0);
    booting[4..8].copy_from_slice(&[0xa1, 0xa2, 0xa3, 0xa4]);
    bench.panel.push_read(&booting);
    bench.clock.stop_at(Duration::from_millis(100), &bench.stop);
    assert_eq!(bench.open().err(), Some(PanelError::Stopped));
    assert_eq!(bench.panel.sent().len(), 1);
}

// Deduced from `TDT:743` and `:842-846`: any error of the read only logs a
// warning and keeps the saved model. An unplugged panel is an error here.
#[test]
fn an_answer_that_cannot_be_read_counts_as_no_answer() {
    let bench = Bench::chizhu(Some(model("PeerlessVision360")));
    bench.panel.push_read_error(TransportError::Stalled);
    let session = bench.open().ok().unwrap();
    assert_eq!(session.description().width, 480);

    let bench = Bench::chizhu(Some(model("PeerlessVision360")));
    bench.panel.push_read_error(TransportError::Disconnected);
    let gone = PanelError::Transport(TransportError::Disconnected);
    assert_eq!(bench.open().err(), Some(gone));
}
