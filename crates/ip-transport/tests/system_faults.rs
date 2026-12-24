//! What the errors of the system become. The numbers are those of `errno.h` and
//! `winerror.h`; which one a real unplugging gives was not observed.

use std::io::{Error, ErrorKind};

use ip_transport::TransportError;
#[cfg(unix)]
use ip_transport::fault::hid_io;
use ip_transport::fault::{hid_message, port_description};

#[test]
fn the_errors_every_system_shares() {
    let of = |kind| TransportError::from_io(&Error::from(kind));
    assert_eq!(
        of(ErrorKind::PermissionDenied),
        TransportError::AccessDenied
    );
    assert_eq!(
        of(ErrorKind::TimedOut),
        TransportError::Timeout { transferred: 0 }
    );
    assert_eq!(of(ErrorKind::BrokenPipe), TransportError::Disconnected);
    assert_eq!(of(ErrorKind::NotFound), TransportError::Disconnected);
    assert!(matches!(
        of(ErrorKind::InvalidData),
        TransportError::System(_)
    ));
}

#[cfg(unix)]
#[test]
fn an_unplugged_device_of_linux() {
    // EIO, ENXIO, ENODEV, ESHUTDOWN.
    for number in [5, 6, 19, 108] {
        let error = Error::from_raw_os_error(number);
        assert_eq!(
            TransportError::from_io(&error),
            TransportError::Disconnected
        );
    }
}

// `hidapi` reports a failed feature report of Linux only as text: the texts are
// those of its source and of `nix`, not observed on a device.
#[test]
fn an_error_hidapi_gives_as_text() {
    let feature = |errno: &str| hid_message(&format!("hidapi error: ioctl (GFEATURE): {errno}"));
    let gone = Some(TransportError::Disconnected);
    assert_eq!(feature("ENODEV: No such device"), gone);
    assert_eq!(feature("ENXIO: No such device or address"), gone);
    assert_eq!(feature("ESHUTDOWN: Cannot send after shutdown"), gone);
    assert_eq!(feature("EPIPE: Broken pipe"), Some(TransportError::Stalled));
    let late = Some(TransportError::Timeout { transferred: 0 });
    assert_eq!(feature("ETIMEDOUT: Connection timed out"), late);
    assert_eq!(feature("EINVAL: Invalid argument"), None);
    let poll = "hidapi error: unexpected poll error (device disconnected)";
    assert_eq!(hid_message(poll), gone);
}

// A stall leaves the device there: only a serial port is gone at a broken pipe.
#[cfg(unix)]
#[test]
fn a_stalled_hid_endpoint_is_not_an_unplugging() {
    let stall = Error::from_raw_os_error(32);
    assert_eq!(hid_io(&stall), TransportError::Stalled);
    let gone = Error::from_raw_os_error(19);
    assert_eq!(hid_io(&gone), TransportError::Disconnected);
}

#[test]
fn an_error_serialport_gives_only_as_text() {
    let gone = Some(TransportError::Disconnected);
    for text in ["I/O error", "No such device", "No such device or address"] {
        assert_eq!(port_description(text), gone, "{text}");
    }
    assert_eq!(port_description("Invalid argument"), None);
}
