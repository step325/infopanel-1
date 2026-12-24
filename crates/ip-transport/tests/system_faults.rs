//! What the errors of the system become. The numbers are those of `errno.h` and
//! `winerror.h`; which one a real unplugging gives was not observed.

use std::io::{Error, ErrorKind};

use ip_transport::TransportError;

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
