//! Which saved entries keep their device from the others. The nearest tests are those
//! of `wanted`, which tell which entries are on and have no drivers.

// The devices have fields that are kept of the file: they are changed, not built.
#![allow(clippy::field_reassign_with_default)]

use std::collections::HashSet;
use std::sync::Arc;

use ip_model::{JonsboDevice, JonsboPanelModel, Listed, Settings, VmaxDevice};
use ip_render::SharedFrames;
use ip_transport::{DeviceEnumerator, DeviceOpener, FakeEnumerator, FakeOpener};

use super::Panels;
use crate::logging::Log;
use crate::mail::mailbox;
use crate::panels::Hardware;
use crate::panels::wanted::entries;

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

/// One bridge saved as a DS339 and as a VMAX: only an entry that is on, of a family
/// that is on, keeps the bridge from the other.
#[test]
fn an_entry_that_is_off_does_not_keep_its_device() {
    let id = r"USB\VID_345F&PID_9132\SER1";
    for (family_on, entry_on) in [(true, false), (false, true)] {
        let mut settings = Settings::default();
        let mut ds339 = JonsboDevice::default();
        ds339.model = JonsboPanelModel::DS339;
        ds339.base.device_id = id.to_owned();
        ds339.base.enabled = entry_on;
        settings.devices.jonsbo.push(Listed::Known(ds339));
        settings.multi_device.jonsbo = family_on;
        let mut vmax = VmaxDevice::default();
        vmax.base.device_id = id.to_owned();
        vmax.base.enabled = true;
        settings.devices.vmax.push(Listed::Known(vmax));
        settings.multi_device.vmax = true;
        let (mail, _inbox) = mailbox();
        let hardware = Arc::new(Nothing::default());
        let mut panels = Panels::new(hardware, SharedFrames::new(), Log::silent(), mail);
        panels.supervise(entries(&settings, &HashSet::new()));
        let held: Vec<_> = panels.held.keys().map(|identity| identity.name()).collect();
        let running = panels.running.len();
        panels.shutdown();
        assert_eq!(held, Vec::<String>::new(), "{family_on} {entry_on}");
        assert_eq!(running, 1, "the VMAX");
    }
}
