//! Which saved entries keep their device from the others. The nearest tests are those
//! of `wanted`, which tell which entries are on and have no drivers.

// The devices have fields that are kept of the file: they are changed, not built.
#![allow(clippy::field_reassign_with_default, clippy::panic)]

use std::collections::HashSet;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ip_model::{JonsboDevice, JonsboPanelModel, Listed, Settings, VmaxDevice};
use ip_render::SharedFrames;
use ip_transport::{DeviceEnumerator, DeviceOpener, FakeEnumerator, FakeOpener};

use super::{Panels, SUSPEND_LIMIT};
use crate::logging::Log;
use crate::mail::mailbox;
use crate::panels::Hardware;
use crate::panels::wanted::entries;

const BRIDGE: &str = r"USB\VID_345F&PID_9132\SER1";

#[derive(Debug, Default)]
struct Nothing {
    devices: FakeEnumerator,
    opener: FakeOpener,
}

impl Hardware for Nothing {
    fn enumerator(&self) -> Box<dyn DeviceEnumerator> {
        Box::new(self.devices.clone())
    }

    fn opener(&self) -> Box<dyn DeviceOpener> {
        Box::new(self.opener.clone())
    }

    fn judges_drivers(&self) -> bool {
        false
    }
}

fn bridge_settings(family_on: bool, entry_on: bool) -> Settings {
    let mut settings = Settings::default();
    let mut ds339 = JonsboDevice::default();
    ds339.model = JonsboPanelModel::DS339;
    ds339.base.device_id = BRIDGE.to_owned();
    ds339.base.enabled = entry_on;
    settings.devices.jonsbo.push(Listed::Known(ds339));
    settings.multi_device.jonsbo = family_on;
    settings
}

fn with_vmax(mut settings: Settings) -> Settings {
    let mut vmax = VmaxDevice::default();
    vmax.base.device_id = BRIDGE.to_owned();
    vmax.base.enabled = true;
    settings.devices.vmax.push(Listed::Known(vmax));
    settings.multi_device.vmax = true;
    settings
}

fn panels() -> Panels {
    let (mail, _inbox) = mailbox();
    let hardware = Arc::new(Nothing::default());
    Panels::new(hardware, SharedFrames::new(), Log::silent(), mail)
}

/// The names of the panels that keep their device without running, and how many run.
fn supervised(panels: &mut Panels, settings: &Settings) -> (Vec<String>, usize) {
    panels.supervise(entries(settings, &HashSet::new()));
    let held = panels.held.keys().map(|identity| identity.name()).collect();
    (held, panels.running.len())
}

/// One bridge saved as a DS339 and as a VMAX: the entry that is off, or of a family
/// that is off, leaves the bridge to the one that is on, also if it kept it before.
#[test]
fn an_entry_that_is_off_leaves_its_device_to_one_that_is_on() {
    for (family_on, entry_on) in [(true, false), (false, true)] {
        let off = bridge_settings(family_on, entry_on);
        let mut panels = panels();
        let (held, running) = supervised(&mut panels, &off);
        assert_eq!((held.len(), running), (1, 0), "{held:?}");
        let (held, running) = supervised(&mut panels, &with_vmax(off));
        panels.shutdown(SUSPEND_LIMIT);
        assert_eq!(held, Vec::<String>::new(), "{family_on} {entry_on}");
        assert_eq!(running, 1, "the VMAX");
    }
}

/// With no other entry that is on for its device, an entry that is off keeps it, so
/// that the driver of another saved panel does not take it for its own.
#[test]
fn an_entry_that_is_off_keeps_the_device_nobody_else_names() {
    let mut panels = panels();
    let (held, running) = supervised(&mut panels, &bridge_settings(true, true));
    assert_eq!((held.len(), running), (0, 1));
    let (held, running) = supervised(&mut panels, &bridge_settings(true, false));
    assert_eq!((held.len(), running), (1, 0), "switched off: {held:?}");
    // An entry that is on for another device changes nothing.
    let mut other = with_vmax(bridge_settings(true, false));
    let Listed::Known(vmax) = &mut other.devices.vmax[0] else {
        panic!("unreadable");
    };
    vmax.base.device_id = r"USB\VID_345F&PID_9132\SER2".to_owned();
    let (held, running) = supervised(&mut panels, &other);
    panels.shutdown(SUSPEND_LIMIT);
    assert_eq!((held.len(), running), (1, 1), "{held:?}");
}

/// The suspend of Windows waits about two seconds: a panel that does not stop in time
/// is left behind, not waited for as at the end of the program.
#[test]
fn a_suspend_waits_for_a_stuck_panel_no_longer_than_it_is_given() {
    let mut panels = panels();
    let stuck = |_: &ip_transport::StopSignal| thread::sleep(Duration::from_secs(20));
    assert!(panels.brake.start("stuck", stuck).unwrap_or(false));
    let asked = Instant::now();
    panels.suspend_within(Duration::from_millis(200));
    assert!(
        asked.elapsed() < Duration::from_secs(5),
        "{:?}",
        asked.elapsed()
    );
    let started = panels.brake.start("other", |_| {});
    assert!(!started.unwrap_or(true), "nothing starts while pulled");
    let held = panels.brake.set().ids();
    assert_eq!(held, ["stuck"], "still held: never two of them");
}

/// Shorter than the stop at the end, and than what Windows gives a suspend.
#[test]
fn the_limit_of_a_suspend_is_shorter_than_that_of_the_end() {
    assert!(SUSPEND_LIMIT < ip_panels::turing_serial::STOP_LIMIT);
    assert!(SUSPEND_LIMIT < Duration::from_secs(2));
}
