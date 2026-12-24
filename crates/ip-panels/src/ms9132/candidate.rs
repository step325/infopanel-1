//! One bridge and the names it may have been saved by.

use ip_transport::{DeviceInfo, TransportKind};

use crate::claims::{Claim, Claims};
use crate::siblings::{location, serial};

const NAME: &str = r"USB\VID_345F&PID_9132\";

/// One bridge: its video interface and the HID interfaces that go with it.
pub(super) struct Candidate {
    /// The same before and after the video driver is installed, if the HID
    /// interface has a serial number.
    pub device_id: String,
    /// None for a bridge of which no video interface is listed, as when its
    /// driver is missing.
    pub bulk: Option<DeviceInfo>,
    pub hids: Vec<DeviceInfo>,
    /// Some HID interface could be of this bridge or of another: none was
    /// given.
    pub unsure: bool,
}

impl Candidate {
    pub fn new(bulk: Option<DeviceInfo>, hids: Vec<DeviceInfo>) -> Self {
        // `JonsboPanelHelper.cs:74-79`: the HID serial number comes first.
        let named = hids.iter().find_map(serial_id);
        let named = named.or_else(|| bulk.as_ref().and_then(serial_id));
        let first = bulk.as_ref().or_else(|| hids.first());
        let device_id = named
            .or_else(|| first.map(|interface| interface.instance_id.clone()))
            .unwrap_or_default();
        Self {
            device_id,
            bulk,
            hids,
            unsure: false,
        }
    }

    pub fn interfaces(&self) -> impl Iterator<Item = &DeviceInfo> {
        self.bulk.iter().chain(&self.hids)
    }

    /// Every name the bridge may have been saved by, whichever of its
    /// interfaces were listed then.
    pub fn ids(&self) -> Vec<String> {
        names(&self.interfaces().collect::<Vec<_>>())
    }

    pub fn is(&self, saved: &str) -> bool {
        is_one_of(&self.ids(), saved)
    }

    /// Claims every interface: any of them may be the only one listed later.
    /// None if one is held.
    pub fn hold(&self, claims: &Claims) -> Option<Vec<Claim>> {
        let paths = self.interfaces().map(|info| claims.hold(&info.path));
        paths.collect()
    }

    /// Whether another driver is saved with one of its interfaces, a name no
    /// other bridge has. An identifier equal to `own`, the name of the driver
    /// asking, is not another's.
    pub fn is_saved_by_another(&self, claims: &Claims, own: &str) -> bool {
        let others = self.interfaces().map(|info| &info.instance_id);
        let mut others = others.filter(|id| !id.eq_ignore_ascii_case(own));
        others.any(|id| claims.is_saved(id))
    }

    /// The panel size noted by the session that holds the bridge.
    pub fn noted_size(&self, claims: &Claims) -> Option<(u32, u32)> {
        let mut interfaces = self.interfaces();
        interfaces.find_map(|info| claims.noted_size(&info.path))
    }

    /// The identifier of one interface, which no other bridge has.
    pub fn instance_id(&self) -> Option<&str> {
        let first = self.interfaces().next();
        first.map(|info| info.instance_id.as_str())
    }

    pub fn location(&self) -> Option<String> {
        self.interfaces().find_map(location).map(str::to_owned)
    }
}

/// Whether `saved` is one of the names; Windows does not care about case.
pub(super) fn is_one_of(ids: &[String], saved: &str) -> bool {
    ids.iter().any(|id| id.eq_ignore_ascii_case(saved))
}

/// The `DeviceId` the C# builds from the serial number.
fn serial_id(interface: &DeviceInfo) -> Option<String> {
    serial(interface).map(|serial| format!("{NAME}{serial}"))
}

/// Every name the device of these interfaces may have been saved by.
pub(super) fn names(interfaces: &[&DeviceInfo]) -> Vec<String> {
    let ids = interfaces.iter().copied();
    let serials: Vec<String> = ids.clone().filter_map(serial_id).collect();
    // What the C# saves when the HID interface has no serial number, whatever
    // the video one has (`JonsboPanelHelper.cs:74-85`).
    // Without a HID interface listed, the video one has its say.
    let mut hids = ids.clone().filter(|info| info.kind == TransportKind::Hid);
    let unnamed = match hids.next() {
        Some(first) => std::iter::once(first)
            .chain(hids)
            .all(|hid| serial(hid).is_none()),
        None => serials.is_empty(),
    };
    let bare = unnamed.then(|| NAME.to_owned());
    let instances = ids.map(|info| info.instance_id.clone());
    serials.into_iter().chain(bare).chain(instances).collect()
}
