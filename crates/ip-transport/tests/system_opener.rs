//! The real opener and list of this system, on everything that needs no
//! hardware: devices that are not there, a port another program holds, and a
//! list that does not fail. No packet is built here, so there is no oracle.

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, SerialSettings, SystemEnumerator, SystemOpener,
    Timeout, TransportError, TransportKind,
};

const WAIT: Timeout = Timeout::from_millis(5000);

#[cfg(windows)]
mod absent {
    pub const BULK: &str = r"USB\VID_0000&PID_0000\NOPE";
    pub const HID: &str = r"\\?\hid#vid_0000&pid_0000#nope";
    pub const SERIAL: &str = "COM199";
    pub const SCSI: &str = r"\\.\PhysicalDrive199";
}

#[cfg(not(windows))]
mod absent {
    pub const BULK: &str = "/sys/bus/usb/devices/99-99";
    pub const HID: &str = "/dev/hidraw199";
    pub const SERIAL: &str = "/dev/ttyNOPE";
    pub const SCSI: &str = "/dev/sg199";
}

fn info(kind: TransportKind, path: &str) -> DeviceInfo {
    DeviceInfo::new(kind, path, path)
}

fn serial(path: &str) -> Option<TransportError> {
    let device = info(TransportKind::Serial, path);
    let settings = SerialSettings::new(115_200);
    SystemOpener.open_serial(&device, &settings, WAIT).err()
}

// `DeviceOpener`: a device that is not there is `Disconnected`, whatever its kind.
#[test]
fn a_device_that_is_not_there_is_disconnected() {
    let gone = Some(TransportError::Disconnected);
    let bulk = info(TransportKind::Bulk, absent::BULK);
    assert_eq!(SystemOpener.open_bulk(&bulk, 0, WAIT).err(), gone);
    let hid = info(TransportKind::Hid, absent::HID);
    assert_eq!(SystemOpener.open_hid(&hid, WAIT).err(), gone);
    assert_eq!(serial(absent::SERIAL), gone);
    let disk = info(TransportKind::Scsi, absent::SCSI);
    assert_eq!(SystemOpener.open_scsi(&disk, WAIT).err(), gone);
}

const KINDS: [TransportKind; 4] = [
    TransportKind::Bulk,
    TransportKind::Hid,
    TransportKind::Serial,
    TransportKind::Scsi,
];

#[test]
fn the_list_of_every_kind_does_not_fail() {
    for kind in KINDS {
        let found = SystemEnumerator.devices(kind, WAIT);
        assert!(found.is_ok(), "{kind:?}: {found:?}");
    }
}

// A list read from the wrong place is empty and fails nothing: it has to be
// that of the `/sys` of this computer, with every path there. It says as much as
// the devices this computer has.
#[cfg(target_os = "linux")]
#[test]
fn the_list_is_that_of_the_sysfs_of_this_computer() {
    let sysfs = ip_transport::system::Sysfs::new("/sys");
    for kind in KINDS {
        let found = SystemEnumerator.devices(kind, WAIT).unwrap();
        assert_eq!(found, sysfs.devices(kind), "{kind:?}");
        for device in found {
            let there = std::path::Path::new(&device.path).exists();
            assert!(there, "{kind:?}: {}", device.path);
        }
    }
}

// A port another program holds is not a port that was unplugged. A pseudo
// terminal, because no real port is needed: `TIOCEXCL` makes it busy.
#[cfg(unix)]
#[test]
fn a_port_another_program_holds_is_access_denied() {
    use serialport::{SerialPort, TTYPort};
    let (_master, slave) = TTYPort::pair().unwrap();
    let path = slave.name().unwrap();
    drop(slave);
    let held = serialport::new(&path, 115_200).open().unwrap();
    assert_eq!(serial(&path), Some(TransportError::AccessDenied));
    drop(held);
}
