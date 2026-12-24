//! Which interfaces make up each of the connected bridges. The C# takes the
//! first of each kind with the vendor and product (`MSD:142-184`), which with
//! two bridges may be two of them.

use ip_transport::DeviceInfo;

use crate::siblings::{at_place, location, of_serial, serial};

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
    fn new(bulk: Option<DeviceInfo>, hids: Vec<DeviceInfo>) -> Self {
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

    fn interfaces(&self) -> impl Iterator<Item = &DeviceInfo> {
        self.bulk.iter().chain(&self.hids)
    }

    /// Every name the bridge may have been saved by, whichever of its
    /// interfaces were listed then.
    pub fn ids(&self) -> Vec<String> {
        let serials = self.interfaces().filter_map(serial_id);
        let instances = self.interfaces().map(|info| info.instance_id.clone());
        serials.chain(instances).collect()
    }

    pub fn is(&self, saved: &str) -> bool {
        is_one_of(&self.ids(), saved)
    }

    /// What no other listed bridge has, unlike a serial number.
    pub fn key(&self) -> &str {
        self.interfaces().next().map_or("", |info| &info.path)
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
    serial(interface).map(|serial| format!(r"USB\VID_345F&PID_9132\{serial}"))
}

/// Whether the two say they are of different devices.
fn apart(one: &DeviceInfo, other: &DeviceInfo) -> bool {
    let differ = |a: Option<&str>, b: Option<&str>| a.is_some() && b.is_some() && a != b;
    differ(serial(one), serial(other)) || differ(location(one), location(other))
}

/// Whether none of these says it is of another device than the others.
fn of_one_device(interfaces: &[&DeviceInfo]) -> bool {
    let fits = |one: &&DeviceInfo| interfaces.iter().all(|other| !apart(one, other));
    interfaces.iter().all(fits)
}

/// Gives each HID interface to the video interface at its place, else to the
/// only one with its serial number. A single video interface also takes those
/// that may be its own, if they may all be of one device. Returns what could not
/// be given.
fn share(bulks: &[DeviceInfo], hids: Vec<DeviceInfo>) -> (Vec<Vec<DeviceInfo>>, Vec<DeviceInfo>) {
    let mut own = vec![Vec::new(); bulks.len()];
    let mut rest = Vec::new();
    for hid in hids {
        match at_place(&hid, bulks) {
            Some(at) => own[at].push(hid),
            None => rest.push(hid),
        }
    }
    let placed: Vec<bool> = own.iter().map(|hids| !hids.is_empty()).collect();
    let mut left = Vec::new();
    for hid in rest {
        let free = |&at: &usize| !placed[at] && !apart(&hid, &bulks[at]);
        match of_serial(&hid, bulks).filter(free) {
            Some(at) => own[at].push(hid),
            None => left.push(hid),
        }
    }
    if let ([bulk], [mine]) = (bulks, own.as_mut_slice())
        && mine.is_empty()
    {
        let near: Vec<&DeviceInfo> = left.iter().filter(|hid| !apart(hid, bulk)).collect();
        if of_one_device(&near) {
            let ours = |hid: &DeviceInfo| !apart(hid, bulk);
            let (ours, foreign) = left.into_iter().partition(ours);
            *mine = ours;
            left = foreign;
        }
    }
    (own, left)
}

/// The bridges seen by their HID interfaces alone.
fn silent(hids: Vec<DeviceInfo>) -> Vec<Candidate> {
    let mut bridges: Vec<Vec<DeviceInfo>> = Vec::new();
    for hid in hids {
        let same =
            |other: &DeviceInfo| (location(other), serial(other)) == (location(&hid), serial(&hid));
        match bridges.iter_mut().find(|bridge| bridge.iter().any(same)) {
            Some(bridge) => bridge.push(hid),
            None => bridges.push(vec![hid]),
        }
    }
    let alone = |hids| Candidate::new(None, hids);
    bridges.into_iter().map(alone).collect()
}

/// The bridges of the listed interfaces, those with video first. An interface
/// that could be of two bridges is given to neither: a command never goes to
/// one bridge and the pictures to another.
pub(super) fn group(bulks: Vec<DeviceInfo>, hids: Vec<DeviceInfo>) -> Vec<Candidate> {
    let (own, mut left) = share(&bulks, hids);
    let could_own = |bulk: &DeviceInfo| left.iter().any(|hid| !apart(hid, bulk));
    let unsure: Vec<bool> = bulks.iter().map(could_own).collect();
    // What could be of a listed bridge is not another one.
    left.retain(|hid| bulks.iter().all(|bulk| apart(hid, bulk)));
    let shown = bulks.into_iter().zip(own).zip(unsure);
    let shown = shown.map(|((bulk, hids), unsure)| Candidate {
        unsure: unsure && hids.is_empty(),
        ..Candidate::new(Some(bulk), hids)
    });
    shown.chain(silent(left)).collect()
}
