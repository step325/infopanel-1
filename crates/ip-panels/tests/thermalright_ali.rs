//! ALi sessions replayed against those of the original device task, which its
//! search never starts (`ThermalrightPanelHelper.cs:36-42`). The nearest,
//! `thermalright_ly.rs`, has JPEG and counted acknowledgements.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use ip_panels::thermalright::{Pixels, ali_init, ali_message, discover};
use ip_panels::{PanelError, PanelSession};
use ip_transport::{TransportError, UsbId};
use tr::{Bench, Case, bulk_info, cases, journal, pattern, raw_frame, scsi_disk};

const ALI: &str = include_str!("data/thermalright/ali_sessions.txt");

fn send(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let description = session.description();
    let picture = raw_frame(description.width, description.height, Pixels::Rgb565);
    session.send(&picture, bench.context())
}

fn case(name: &str) -> Case {
    cases(ALI).into_iter().find(|c| c.name == name).unwrap()
}

fn replay(case: &Case) {
    let bench = Bench::bulk(&case.saved);
    for reply in &case.replies {
        bench.panel.push_read(reply);
    }
    let mut session = bench.open().ok().unwrap();
    // The answer to the init, then the acknowledgement.
    let answered = case.replies.len() == 2;
    let sent = send(&bench, session.as_mut());
    assert_eq!(sent.is_ok(), answered, "{}", case.name);
    assert_eq!(journal(&bench.panel), case.journal, "{}", case.name);
    let description = session.description();
    let name = format!(
        "Thermalright {} ({}x{})",
        description.model, description.width, description.height
    );
    assert_eq!(name, case.result[1], "{}", case.name);
}

#[test]
fn sessions_match_the_original() {
    let all = cases(ALI);
    let same = all.iter().filter(|c| c.name != "silent-240");
    let mut replayed = 0;
    for case in same {
        replay(case);
        replayed += 1;
    }
    assert_eq!(replayed, 9);
}

#[test]
fn a_silent_panel_of_240_rows_is_declared_its_own_length() {
    // The original declares 204800 bytes there and sends 51200 of old memory.
    let case = case("silent-240");
    assert!(
        case.journal
            .iter()
            .any(|l| l.starts_with("W 02 100 204816"))
    );
    let bench = Bench::bulk("AliVision320x240");
    let mut session = bench.open().ok().unwrap();
    // Silent: the picture leaves, and the missing acknowledgement ends it.
    let error = send(&bench, session.as_mut()).err().unwrap();
    assert!(matches!(error, PanelError::Transport(_)), "{error:?}");
    let message = ali_message(&pattern(153_600));
    assert_eq!(bench.panel.sent()[1], message);
    assert_eq!(message[12..16], 153_600_u32.to_le_bytes());
    assert_eq!(bench.panel.sent()[0], ali_init());
}

#[test]
fn the_serial_number_needs_fourteen_bytes() {
    for (name, serial) in [("short13", None), ("short14", Some("DEADBEEF"))] {
        let bench = Bench::bulk("AliVision320x240");
        bench.panel.push_read(&case(name).replies[0]);
        let mut driver = bench.driver();
        let settings = ip_panels::PanelSettings::default();
        ip_panels::PanelDriver::open(&mut driver, settings, bench.context())
            .ok()
            .unwrap();
        let identity = driver.identity().get().unwrap();
        assert_eq!(identity.serial_number.as_deref(), serial, "{name}");
    }
}

#[test]
fn one_missed_acknowledgement_or_a_cut_picture_ends_the_writing() {
    for failure in [None, Some(TransportError::Timeout { transferred: 512 })] {
        let bench = Bench::bulk("AliVision320x320");
        bench.panel.push_read(&[101]);
        let mut session = bench.open().ok().unwrap();
        if let Some(failure) = failure.clone() {
            bench.panel.fail_write(0, failure);
        }
        let error = send(&bench, session.as_mut()).err().unwrap();
        let unfinished = matches!(error, PanelError::Unfinished(204_304));
        assert_eq!(unfinished, failure.is_some(), "{error:?}");
        let sent = bench.panel.sent().len();
        assert_eq!(send(&bench, session.as_mut()), Err(error));
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bench.panel.sent().len(), sent);
    }
}

#[test]
fn the_search_finds_ali_on_bulk_and_usblcd_on_scsi() {
    let bench = Bench::bulk("AliVision320x320");
    let ids = |product| UsbId::new(0x0416, product);
    let mut ali = bulk_info("ali", "usb-1", ids(0x5406));
    ali.driver = Some("WinUSB".to_owned());
    // The same identifiers with a storage driver are the SCSI panel.
    let mut storage = bulk_info("storage", "usb-2", ids(0x5406));
    storage.driver = Some("USBSTOR".to_owned());
    bench.enumerator.set_devices(vec![
        scsi_disk("disk-0", "WDC", "WD10"),
        scsi_disk("disk-1", "usblcd", "USB PRC System"),
        storage,
        ali,
        bulk_info("ly", "usb-3", ids(0x5408)),
        bulk_info("ly1", "usb-4", ids(0x5409)),
    ]);
    let found = discover(&mut bench.links()).unwrap();
    let found: Vec<(&str, &str)> = found
        .iter()
        .map(|(device, model)| (device.path.as_str(), model.unwrap().enum_name))
        .collect();
    assert_eq!(
        found,
        [
            ("usb-3", "TrofeoVision916"),
            ("usb-4", "TrofeoVision916LY1"),
            ("usb-1", "AliVision320x320"),
            ("disk-1", "EliteVisionScsi"),
        ]
    );
}
