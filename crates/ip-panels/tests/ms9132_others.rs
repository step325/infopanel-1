//! A bridge that cannot be opened among homonyms. The nearest,
//! `ms9132_devices.rs`, has every bridge openable and is at its limit of lines.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError;
use ip_panels::ms9132::Ms9132Kind;
use ip_transport::{TransportError, TransportKind};
use ms9::{Bench, at, case, queue};

#[test]
fn a_bridge_that_does_not_open_is_not_passed_over_for_a_homonym() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    // Both have the saved name; the first one refuses to open.
    bench.enumerator.set_devices(vec![
        at(TransportKind::Hid, "SER1", "hid-8", Some("port-8")),
        at(TransportKind::Bulk, "SER1", "usb-8", Some("port-8")),
        at(TransportKind::Hid, "SER1", "hid-1", Some("port-1")),
        at(TransportKind::Bulk, "SER1", "usb-1", Some("port-1")),
    ]);
    bench.opener.fail_next(TransportError::AccessDenied);
    queue(&bench.panel, &bench.edid, &case("vmax.txt", "default"));
    let opened = bench.open_with(bench.driver(), 100);
    let denied = PanelError::Transport(TransportError::AccessDenied);
    assert_eq!(opened.err(), Some(denied));
}
