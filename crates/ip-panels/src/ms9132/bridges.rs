//! Which interfaces make up each of the connected bridges. The C# takes the
//! first of each kind with the vendor and product (`MSD:142-184`), which with
//! two bridges may be two of them.

use ip_transport::DeviceInfo;

use crate::siblings::{at_place, of_serial};

/// One bridge: its video interface and the HID interfaces that go with it.
pub(super) struct Candidate {
    pub device_id: String,
    /// None for a bridge of which no video interface is listed, as when its
    /// driver is missing.
    pub bulk: Option<DeviceInfo>,
    pub hids: Vec<DeviceInfo>,
}

impl Candidate {
    /// Every name the bridge may be saved by: the one of its `DeviceId` and
    /// those of its interfaces, as a bridge saved while its video driver was
    /// missing is named by its HID one.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        let interfaces = self.bulk.iter().chain(&self.hids);
        let ids = interfaces.map(|interface| interface.instance_id.as_str());
        std::iter::once(self.device_id.as_str()).chain(ids)
    }

    pub fn is(&self, saved: &str) -> bool {
        self.ids().any(|id| id.eq_ignore_ascii_case(saved))
    }

    pub fn location(&self) -> Option<String> {
        let first = self.bulk.as_ref().or_else(|| self.hids.first());
        first.and_then(|interface| interface.location.clone())
    }
}

/// The `DeviceId` the C# builds from the serial number.
fn device_id(interface: &DeviceInfo) -> String {
    match &interface.serial_number {
        Some(serial) => format!(r"USB\VID_345F&PID_9132\{serial}"),
        None => interface.instance_id.clone(),
    }
}

/// Whether the two say they are of different devices.
fn apart(one: &DeviceInfo, other: &DeviceInfo) -> bool {
    let differ = |a: &Option<String>, b: &Option<String>| a.is_some() && b.is_some() && a != b;
    differ(&one.serial_number, &other.serial_number) || differ(&one.location, &other.location)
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
    let mut bridges: Vec<Candidate> = Vec::new();
    for hid in hids {
        let same = |bridge: &&mut Candidate| {
            let of = |other: &DeviceInfo| {
                (&other.location, &other.serial_number) == (&hid.location, &hid.serial_number)
            };
            bridge.hids.iter().any(of)
        };
        match bridges.iter_mut().find(same) {
            Some(bridge) => bridge.hids.push(hid),
            None => bridges.push(Candidate {
                device_id: device_id(&hid),
                bulk: None,
                hids: vec![hid],
            }),
        }
    }
    bridges
}

/// The bridges of the listed interfaces, those with video first. An interface
/// that could be of two bridges is given to neither: a command never goes to
/// one bridge and the pictures to another.
pub(super) fn group(bulks: Vec<DeviceInfo>, hids: Vec<DeviceInfo>) -> Vec<Candidate> {
    let (own, mut left) = share(&bulks, hids);
    // What could be of a listed bridge is not another one.
    left.retain(|hid| bulks.iter().all(|bulk| apart(hid, bulk)));
    let shown = bulks.into_iter().zip(own).map(|(bulk, hids)| Candidate {
        device_id: device_id(&bulk),
        bulk: Some(bulk),
        hids,
    });
    shown.chain(silent(left)).collect()
}
