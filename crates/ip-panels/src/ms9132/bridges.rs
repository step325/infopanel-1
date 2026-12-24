//! Which interfaces make up each of the connected bridges. The C# takes the
//! first of each kind with the vendor and product (`MSD:142-184`), which with
//! two bridges may be two of them.

use ip_transport::DeviceInfo;

use super::candidate::{Candidate, is_one_of, names};
use crate::siblings::{at_place, location, of_serial, serial};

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
///
/// Two HID interfaces that nothing tells apart beside one video interface are
/// both given to it, whichever devices they are of: the real list of devices
/// has to tell their places (`PIANO.md`, the MS9132 bridges, point 8).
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

/// The listed bridges, and the HID interfaces that could be of more than one.
pub(super) struct Bridges {
    pub list: Vec<Candidate>,
    orphans: Vec<DeviceInfo>,
}

impl Bridges {
    /// Whether `saved` may name an interface that no bridge surely has.
    pub fn orphan_is(&self, saved: &str) -> bool {
        let named = |hid| is_one_of(&names(&[hid]), saved);
        self.orphans.iter().any(named)
    }

    /// The bridge, if nothing listed says there is more than one. The serial
    /// numbers of its two interfaces may differ.
    pub fn only(&self) -> Option<&Candidate> {
        let [bridge] = self.list.as_slice() else {
            return None;
        };
        let mut own: Vec<&DeviceInfo> = bridge.hids.iter().collect();
        if own.is_empty() {
            own.extend(&bridge.bulk);
        }
        let orphans: Vec<&DeviceInfo> = self.orphans.iter().collect();
        let ours = |orphan: &&DeviceInfo| own.iter().all(|mine| !apart(orphan, mine));
        (of_one_device(&orphans) && orphans.iter().all(ours)).then_some(bridge)
    }
}

/// The bridges of the listed interfaces, those with video first. An interface
/// that could be of two bridges is given to neither: a command never goes to
/// one bridge and the pictures to another.
pub(super) fn group(bulks: Vec<DeviceInfo>, hids: Vec<DeviceInfo>) -> Bridges {
    let (own, left) = share(&bulks, hids);
    let could_own = |bulk: &DeviceInfo| left.iter().any(|hid| !apart(hid, bulk));
    let unsure: Vec<bool> = bulks.iter().map(could_own).collect();
    // What could be of a listed bridge is not another one.
    let listed = |hid: &DeviceInfo| bulks.iter().any(|bulk| !apart(hid, bulk));
    let (orphans, apart_from_all): (Vec<_>, Vec<_>) = left.into_iter().partition(listed);
    let shown = bulks.into_iter().zip(own).zip(unsure);
    let shown = shown.map(|((bulk, hids), unsure)| Candidate {
        unsure: unsure && hids.is_empty(),
        ..Candidate::new(Some(bulk), hids)
    });
    let list = shown.chain(silent(apart_from_all)).collect();
    Bridges { list, orphans }
}
