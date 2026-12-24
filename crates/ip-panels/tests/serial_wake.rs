//! The 5" panel asleep as 1a86:ca21, woken as by the Linux port
//! (`TuringPanelHelper.cs`, `GetPortsToWake` and `ResolveSerialPort`; the cases
//! of `TuringSerialPortTests.cs`). The Windows program does not know it. The
//! nearest, `serial_discovery.rs`, holds the wake-up of the 3.5".
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::collections::VecDeque;
use std::time::Duration;

use ip_panels::turing_serial::{SerialLinks, TuringSerialDriver, TuringSerialModel, discover};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{
    Clock, DeviceEnumerator, DeviceInfo, SerialSettings, Timeout, TransportError, TransportKind,
    UsbId,
};
use serial_bench::{Bench, SAVED_ID, greeting, listed};

const C: TuringSerialModel = TuringSerialModel::Rev5Inch;

fn asleep(path: &str) -> DeviceInfo {
    let mut info = DeviceInfo::new(TransportKind::Serial, "ct21", path);
    info.usb_id = Some(UsbId::new(0x1a86, 0xca21));
    info
}

/// Lists one set of ports after the other, then the last for ever.
struct Appearing(VecDeque<Vec<DeviceInfo>>);

impl DeviceEnumerator for Appearing {
    fn devices(&mut self, _: TransportKind, _: Timeout) -> Result<Vec<DeviceInfo>, TransportError> {
        let next = match self.0.len() {
            1 => self.0.front().cloned(),
            _ => self.0.pop_front(),
        };
        Ok(next.unwrap_or_default())
    }
}

#[test]
fn a_sleeping_5_inch_panel_is_woken_with_flow_control() {
    let bench = Bench::new(C);
    bench.enumerator.set_devices(vec![asleep("COM5")]);
    bench.opener.set_device("COM5", bench.port.clone());
    let found = discover(&mut bench.links(), bench.context()).unwrap();
    assert!(found.is_empty());
    let openings = bench.opener.openings();
    assert_eq!(openings.len(), 5);
    let wanted = SerialSettings::new(115_200).with_rts_cts();
    assert_eq!(openings[0].settings, Some(wanted));
}

#[test]
fn the_port_beside_an_awake_panel_is_left_alone() {
    for awake in [C, TuringSerialModel::Rev2Inch] {
        let bench = Bench::new(awake);
        let ports = vec![listed("COM3", SAVED_ID, awake), asleep("COM5")];
        bench.enumerator.set_devices(ports);
        discover(&mut bench.links(), bench.context()).unwrap();
        assert!(bench.opener.openings().is_empty());
    }
}

// The 2.1" too, as `GetPortsToWake` does for any model. The 1a86:5722 port is
// left alone: it is also a 3.5", which may be in use.
#[test]
fn an_opening_that_finds_no_port_wakes_the_sleeping_ones_first() {
    for model in [C, TuringSerialModel::Rev2Inch] {
        let bench = Bench::new(model);
        bench.opener.set_device("COM5", bench.port.clone());
        bench.greet(greeting(model));
        let small = listed("COM1", "other", TuringSerialModel::Turing35);
        let sleeping = vec![asleep("COM5"), small];
        let awake = vec![listed("COM3", SAVED_ID, model)];
        let mut links: SerialLinks = bench.links();
        links.enumerator = Box::new(Appearing([sleeping.clone(), sleeping, awake].into()));
        let mut driver = TuringSerialDriver::new(model, SAVED_ID, "COM3", links);
        driver
            .open(PanelSettings::default(), bench.context())
            .unwrap();
        let openings = bench.opener.openings();
        let paths: Vec<&str> = openings.iter().map(|o| o.path.as_str()).collect();
        assert_eq!(paths, ["COM5", "COM3"], "{model:?}");
        assert_eq!(bench.clock.now(), Duration::from_secs(1));
    }
}

#[test]
fn a_port_that_never_wakes_is_given_up() {
    let bench = Bench::new(C);
    bench.enumerator.set_devices(vec![asleep("COM5")]);
    bench.opener.set_device("COM5", bench.port.clone());
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(refused, Some(PanelError::NotFound));
    assert_eq!(bench.opener.openings().len(), 5);
}

#[test]
fn a_stop_ends_the_wake_up_of_an_opening() {
    let bench = Bench::new(C);
    bench.enumerator.set_devices(vec![asleep("COM5")]);
    bench.opener.set_device("COM5", bench.port.clone());
    bench
        .clock
        .stop_at(Duration::from_millis(1500), &bench.stop);
    let refused = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(refused, Some(PanelError::Stopped));
}
