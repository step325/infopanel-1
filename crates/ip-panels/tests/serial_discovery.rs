//! Search of the serial panels and choice of their port (`TuringPanelHelper.cs`,
//! whose WMI query and wake-up cannot run here: deduced). The port is looked for
//! again at every opening, as the Linux port does; Windows keeps the saved one.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::time::Duration;

use ip_panels::turing_serial::{TuringSerialDriver, TuringSerialModel, discover};
use ip_panels::{LifecyclePolicy, PanelDriver, PanelError, PanelSettings};
use ip_transport::{Clock, DeviceInfo, TransportKind, UsbId};
use serial_bench::{Bench, SAVED_ID, greeting, listed};

const C: TuringSerialModel = TuringSerialModel::Rev5Inch;

/// Opens a driver saved as `SAVED_ID` on COM3; returns the path it opened.
fn opened_path(devices: Vec<DeviceInfo>) -> Result<String, PanelError> {
    opened_path_as(SAVED_ID, devices)
}

fn opened_path_as(saved_id: &str, devices: Vec<DeviceInfo>) -> Result<String, PanelError> {
    let bench = Bench::new(C);
    for device in &devices {
        bench.opener.set_device(&device.path, bench.port.clone());
    }
    bench.enumerator.set_devices(devices);
    bench.greet(greeting(C));
    let mut driver = TuringSerialDriver::new(C, saved_id, "COM3", bench.links());
    driver.open(PanelSettings::default(), bench.context())?;
    Ok(bench.opener.openings()[0].path.clone())
}

#[test]
fn the_models_have_the_identifiers_of_the_database() {
    let ids: Vec<(&str, u16, u16)> = TuringSerialModel::ALL
        .into_iter()
        .map(|m| (m.enum_name(), m.usb_id().vendor, m.usb_id().product))
        .collect();
    let expected = [
        ("TURING_3_5", 0x1a86, 0x5722),
        ("REV_5INCH", 0x1d6b, 0x0106),
        ("REV_8INCH", 0x0525, 0xa4a7),
        ("REV_2INCH", 0x1d6b, 0x0121),
    ];
    assert_eq!(ids, expected);
    assert_eq!(TuringSerialModel::from_enum_name("XUANFANG_3_5"), None);
    assert_eq!(
        TuringSerialModel::from_usb_id(UsbId::new(0x1cbe, 0x0088)),
        None
    );
}

#[test]
fn the_port_with_the_saved_identifier_wins_whatever_its_name() {
    let devices = vec![
        listed("COM3", "other", C),
        listed("COM7", &SAVED_ID.to_lowercase(), C),
    ];
    assert_eq!(opened_path(devices).unwrap(), "COM7");
}

#[test]
fn then_the_saved_port_and_then_the_first_of_the_model() {
    let saved = vec![listed("COM9", "one", C), listed("COM3", "two", C)];
    assert_eq!(opened_path(saved).unwrap(), "COM3");
    let moved = vec![listed("COM9", "one", C), listed("COM8", "two", C)];
    assert_eq!(opened_path(moved).unwrap(), "COM9");
}

// Two twin panels, the saved one unplugged: the other one must be left alone, as
// by the C#, which opens the saved port or nothing
// (`TuringPanelSerialTask.cs:105`, deduced).
#[test]
fn the_port_of_another_panel_is_not_taken_for_the_saved_one() {
    // Even under the saved name: ports are renumbered (`ttyACM`).
    for path in ["COM4", "COM3"] {
        let twin = listed(path, r"USB\VID_1D6B&PID_0106\PANEL-B", C);
        assert_eq!(opened_path(vec![twin]), Err(PanelError::NotFound));
    }
}

// The identifiers of the Linux port name no panel: any port of the model will
// do, the saved one first.
#[test]
fn identifiers_that_name_no_panel_leave_the_choice_to_the_port() {
    const KIND: &str = r"USB\VID_1D6B&PID_0106";
    let moved = vec![listed("COM9", KIND, C), listed("COM8", KIND, C)];
    assert_eq!(opened_path_as(KIND, moved).unwrap(), "COM9");
    let saved = vec![listed("COM9", KIND, C), listed("COM3", KIND, C)];
    assert_eq!(opened_path_as(KIND, saved).unwrap(), "COM3");
}

// Observed: the database printed by `tools/oracle/turing-models`.
#[test]
fn the_names_and_sizes_are_those_of_the_database() {
    let table = include_str!("data/turing_serial/models.txt");
    for model in TuringSerialModel::ALL {
        let row = table.lines().find_map(|line| {
            let fields: Vec<&str> = line.splitn(6, ' ').collect();
            (fields[0] == model.enum_name()).then_some(fields)
        });
        let row = row.unwrap();
        let (width, height) = model.size();
        assert_eq!(row[1..3], [width.to_string(), height.to_string()]);
        assert_eq!(model.name(), row[5]);
    }
}

#[test]
fn a_port_of_another_model_is_not_opened() {
    let other = listed("COM3", SAVED_ID, TuringSerialModel::Rev8Inch);
    assert_eq!(opened_path(vec![other]), Err(PanelError::NotFound));
}

#[test]
fn only_serial_ports_of_the_model_are_recognized() {
    let bench = Bench::new(C);
    let driver: TuringSerialDriver = bench.driver();
    assert_eq!(driver.lifecycle_policy(), LifecyclePolicy::supervised());
    assert!(driver.recognizes(&listed("p", "id", C)));
    assert!(!driver.recognizes(&listed("p", "id", TuringSerialModel::Turing35)));
    let mut bulk = listed("p", "id", C);
    bulk.kind = TransportKind::Bulk;
    assert!(!driver.recognizes(&bulk));
}

#[test]
fn the_search_names_every_serial_panel() {
    let bench = Bench::new(C);
    let mut stranger = listed("COM1", "modem", C);
    stranger.usb_id = Some(UsbId::new(1, 2));
    let devices = vec![
        stranger,
        listed("COM4", "five", C),
        listed("COM5", "round", TuringSerialModel::Rev2Inch),
    ];
    bench.enumerator.set_devices(devices);
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    let found: Vec<(&str, &str)> = found
        .iter()
        .map(|(d, m)| (d.path.as_str(), m.enum_name()))
        .collect();
    assert_eq!(found, [("COM4", "REV_5INCH"), ("COM5", "REV_2INCH")]);
    assert_eq!(bench.clock.now(), Duration::ZERO, "nothing to wake");
}

// The count grows even while the port stays, so a connected 3.5" takes all the
// five passes, a second apart.
#[test]
fn a_sleeping_port_is_opened_and_closed_five_times_before_the_search() {
    let bench = Bench::new(TuringSerialModel::Turing35);
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(bench.opener.openings().len(), 5);
    assert_eq!(bench.clock.now(), Duration::from_secs(4));
}

#[test]
fn a_stop_ends_the_wake_up() {
    let bench = Bench::new(TuringSerialModel::Turing35);
    bench
        .clock
        .stop_at(Duration::from_millis(1500), &bench.stop);
    let stopped = discover(&mut bench.links(), bench.context()).err();
    assert_eq!(stopped, Some(PanelError::Stopped));
    assert_eq!(bench.opener.openings().len(), 2);
}
