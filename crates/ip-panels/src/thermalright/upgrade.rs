//! The move of a Trofeo from HID to the bulk interface of the same device
//! (`TDT:1742-1811`). The C# takes the first bulk device of the vendor and
//! product, so two panels would both send to one.

use ip_transport::{BulkTransport, DeviceInfo, Endpoint, OutEndpoint, Timeout, TransportKind};

use super::{TROFEO_USB_ID, ThermalrightLinks};
use crate::siblings::{at_place, of_serial};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// The endpoint TRCC uses, when the device lists none.
const DEFAULT_OUT: OutEndpoint = OutEndpoint::new(0x02);

/// The one of `bulks` that belongs to the device of `hid`: that at its place or
/// with its serial number; failing both, the only one, when only one panel is
/// connected.
fn belonging(hid: &DeviceInfo, mut bulks: Vec<DeviceInfo>, panels: usize) -> Option<DeviceInfo> {
    let found = at_place(hid, &bulks).or_else(|| of_serial(hid, &bulks));
    let alone = || (panels == 1 && bulks.len() == 1).then_some(0);
    found.or_else(alone).map(|at| bulks.swap_remove(at))
}

/// The first OUT endpoint of the last interface that has one.
fn out_endpoint(bulk: &dyn BulkTransport) -> OutEndpoint {
    let mut chosen = None;
    for info in bulk.endpoints() {
        if let Endpoint::Out(endpoint) = info.endpoint
            && chosen.is_none_or(|(interface, _)| interface != info.interface)
        {
            chosen = Some((info.interface, endpoint));
        }
    }
    chosen.map_or(DEFAULT_OUT, |(_, endpoint)| endpoint)
}

/// The bulk interface of the panel on `hid`, open; none leaves the pictures on
/// HID, as does any failure to list or open it.
pub(super) fn bulk_of(
    links: &mut ThermalrightLinks,
    hid: &DeviceInfo,
    panels: usize,
) -> Option<(Box<dyn BulkTransport>, OutEndpoint)> {
    let bulks = links
        .listed(TransportKind::Bulk, |d| d.usb_id == Some(TROFEO_USB_ID))
        .ok()?;
    let device = belonging(hid, bulks, panels)?;
    // Interface 0, as the C# claims.
    let bulk = links.opener.open_bulk(&device, 0, OPEN_TIMEOUT).ok()?;
    let out = out_endpoint(bulk.as_ref());
    Some((bulk, out))
}
