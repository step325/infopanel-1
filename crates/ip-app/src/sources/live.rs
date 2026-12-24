//! The sources while the program runs: what a change of the settings does to them and
//! what the interface asks them.

use std::sync::Arc;

use ip_model::Settings;
use ip_sensors::hwinfo::{HwInfoService, HwInfoStatus};
use ip_sensors::libre::{Catalog, LibreService};

use super::{Asked, SOURCE, Sources};
use crate::logging::Log;

impl Sources {
    /// The settings changed: LibreHardwareMonitor is started, stopped or told about
    /// the drives (CFG-09), by a worker that waits for the helper.
    pub(crate) fn apply(&mut self, settings: &Settings, log: &Log) {
        let wanted = Asked::of(settings);
        if std::mem::replace(&mut self.asked, wanted) == wanted {
            return;
        }
        if let Err(error) = self.libre.ask(wanted) {
            log.warning(SOURCE, &format!("LibreHardwareMonitor: {error}"));
        }
    }

    /// The HWiNFO connections being read, with the names of their groups.
    pub(crate) fn hwinfo_status(&self) -> HwInfoStatus {
        let status = self.hwinfo.as_ref().map(HwInfoService::status);
        status.unwrap_or_default()
    }

    /// What the LibreHardwareMonitor helper found.
    pub(crate) fn libre_catalog(&self) -> Option<Arc<Catalog>> {
        self.libre
            .running()
            .as_ref()
            .and_then(LibreService::catalog)
    }
}
