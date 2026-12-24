//! A bridge that cannot be opened does not hide the one that can. The nearest,
//! `ms9132_devices.rs`, has every bridge openable and is at its limit of lines.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ms9132::Ms9132Kind;
use ip_transport::{TransportError, TransportKind};
use ms9::{Bench, case, listed, queue};

#[test]
fn a_bridge_that_does_not_open_is_passed_over() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    // Neither has the saved name; the first one refuses to open.
    bench.enumerator.set_devices(vec![
        listed(TransportKind::Hid, "SER8", "hid-8"),
        listed(TransportKind::Bulk, "SER8", "usb-8"),
        listed(TransportKind::Hid, "SER9", "hid-1"),
        listed(TransportKind::Bulk, "SER9", "usb-1"),
    ]);
    bench.opener.fail_next(TransportError::AccessDenied);
    queue(&bench.panel, &bench.edid, &case("vmax.txt", "default"));
    assert!(bench.open_with(bench.driver(), 100).is_ok());
}
