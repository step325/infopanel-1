//! The sources while the program runs: what a change of the settings does to them and
//! what the interface asks them.

use std::path::Path;
use std::sync::Arc;
use std::thread;

use ip_model::Settings;
use ip_sensors::SensorStore;
use ip_sensors::hwinfo::{HwInfoService, HwInfoStatus};
use ip_sensors::libre::{Catalog, LibreService};

use super::{Asked, SOURCE, STOP_LIMIT, Sources, check_driver, libre};
use crate::logging::Log;

impl Sources {
    /// The settings changed: LibreHardwareMonitor is started, stopped or told about
    /// the drives (CFG-09). A stop waits for the helper, so it has a thread of its own.
    pub(crate) fn apply(
        &mut self,
        settings: &Settings,
        program: &Path,
        store: &Arc<SensorStore>,
        log: &Log,
    ) {
        let wanted = Asked::of(settings);
        let before = std::mem::replace(&mut self.asked, wanted);
        if before == wanted {
            return;
        }
        if let Some(service) = &self.libre
            && wanted.enabled
            && wanted.interval == before.interval
        {
            service.set_storage(wanted.storage);
            return;
        }
        if let Some(service) = self.libre.take() {
            let told = log.clone();
            let stop = move || {
                if let Err(error) = service.stop(STOP_LIMIT) {
                    told.warning(SOURCE, &error.to_string());
                }
            };
            if let Err(error) = thread::Builder::new().spawn(stop) {
                log.warning(SOURCE, &error.to_string());
            }
        }
        if !wanted.enabled {
            return;
        }
        match libre(settings, program, store.clone()) {
            Ok(service) => {
                self.libre = Some(service);
                check_driver(log);
            }
            Err(why) => log.warning(SOURCE, &format!("LibreHardwareMonitor: {why}")),
        }
    }

    /// The HWiNFO connections being read, with the names of their groups.
    pub(crate) fn hwinfo_status(&self) -> HwInfoStatus {
        let status = self.hwinfo.as_ref().map(HwInfoService::status);
        status.unwrap_or_default()
    }

    /// What the LibreHardwareMonitor helper found.
    pub(crate) fn libre_catalog(&self) -> Option<Arc<Catalog>> {
        self.libre.as_ref().and_then(LibreService::catalog)
    }
}
