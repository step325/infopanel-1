//! The sources while the program runs: what a change of the settings does to them and
//! what the interface asks them.

use std::sync::Arc;

use ip_model::Settings;
use ip_sensors::hwinfo::{HwInfoService, HwInfoStatus};
use ip_sensors::libre::Catalog;

use super::libre::{Libre, failure_of};
use super::{Asked, SOURCE, Sources};
use crate::logging::Log;

impl Sources {
    /// The settings changed: LibreHardwareMonitor is started, stopped or told about
    /// the drives (CFG-09), by a worker that waits for the helper.
    pub(crate) fn apply(&mut self, settings: &Settings, log: &Log) {
        let wanted = Asked::of(settings, self.asked.drivers);
        self.ask(wanted, log);
    }

    /// The driver LibreHardwareMonitor reads through has been installed: the helper
    /// that runs is started again, as the original does (`SettingsPage.xaml.cs:131`).
    pub(crate) fn driver_arrived(&mut self, log: &Log) {
        let mut wanted = self.asked.clone();
        wanted.drivers += 1;
        self.ask(wanted, log);
    }

    fn ask(&mut self, wanted: Asked, log: &Log) {
        if self.asked == wanted {
            return;
        }
        self.asked = wanted.clone();
        if let Err(error) = self.libre.ask(wanted) {
            log.warning(SOURCE, &format!("LibreHardwareMonitor: {error}"));
        }
    }

    /// The HWiNFO connections being read, with the names of their groups.
    pub(crate) fn hwinfo_status(&self) -> HwInfoStatus {
        let status = self.hwinfo.as_ref().map(HwInfoService::status);
        status.unwrap_or_default()
    }

    /// What LibreHardwareMonitor found.
    pub(crate) fn libre_catalog(&self) -> Option<Arc<Catalog>> {
        self.libre.running().as_ref().and_then(Libre::catalog)
    }

    /// Why LibreHardwareMonitor gives nothing while it is on.
    pub(crate) fn libre_trouble(&self) -> Option<String> {
        if !self.asked.enabled {
            return None;
        }
        let running = self.libre.running().as_ref().and_then(Libre::trouble);
        running.or_else(|| failure_of(&self.failure))
    }
}
