//! The sensor sources the settings ask for: the HWiNFO shared memory and the
//! LibreHardwareMonitor helper. They fill one store, which the drawing reads.

use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ip_model::Settings;
use ip_sensors::hwinfo::{FakeSource, HwInfoService};
use ip_sensors::libre::{LibreService, LibreState};
use ip_sensors::{BlockKey, SensorStore};

use crate::logging::Log;

mod helper;
mod live;

use helper::{Supervised, check_driver, libre, starter};

const SOURCE: &str = "sensors";
const STOP_LIMIT: Duration = Duration::from_secs(5);

/// The settings of LibreHardwareMonitor: in use, with the drives, how often.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Asked {
    enabled: bool,
    storage: bool,
    interval: i32,
}

impl Asked {
    fn of(settings: &Settings) -> Self {
        let sensors = &settings.sensors;
        Self {
            enabled: sensors.libre_hardware_monitor,
            storage: sensors.libre_hardware_monitor_storage,
            interval: sensors.libre_hardware_monitor_storage_interval,
        }
    }
}

/// The sources that are running.
pub(crate) struct Sources {
    hwinfo: Option<HwInfoService>,
    libre: Supervised<LibreService>,
    /// What the settings last asked of LibreHardwareMonitor.
    asked: Asked,
    /// Why a source is not running.
    notes: Vec<String>,
}

/// HWiNFO, or the invented PC of `demo`; `None` where this system has none.
fn hwinfo(demo: bool, store: Arc<SensorStore>) -> Result<Option<HwInfoService>, String> {
    let started = if demo {
        Some(HwInfoService::start(FakeSource::demo(), store))
    } else {
        #[cfg(windows)]
        let real = Some(HwInfoService::start(
            ip_sensors::hwinfo::WindowsSource::new(),
            store,
        ));
        #[cfg(not(windows))]
        let real = None;
        real
    };
    started.transpose().map_err(|error| error.to_string())
}

impl Sources {
    /// Starts what the settings ask for. One that cannot start is told to the log, and
    /// the program goes on without it.
    pub(crate) fn start(
        settings: &Settings,
        program: &Path,
        demo: bool,
        store: &Arc<SensorStore>,
        log: &Log,
    ) -> Self {
        let mut notes = Vec::new();
        let mut note = |name: &str, why: String| {
            log.warning(SOURCE, &format!("{name}: {why}"));
            notes.push(format!("{name}: {why}"));
        };
        let hwinfo = match hwinfo(demo, store.clone()) {
            Ok(Some(service)) => Some(service),
            Ok(None) => {
                note("HWiNFO", "not available on this system".to_owned());
                None
            }
            Err(why) => {
                note("HWiNFO", why);
                None
            }
        };
        let asked = Asked::of(settings);
        let first = libre(asked, program, store.clone())
            .map_err(|why| note("LibreHardwareMonitor", why))
            .ok();
        if first.is_some() {
            check_driver(log);
        }
        let start = starter(program.to_owned(), store.clone(), log.clone());
        Self {
            hwinfo,
            libre: Supervised::new(first, asked, start, log.clone()),
            asked,
            notes,
        }
    }

    /// Whether every source that runs has said what it has, or that it has nothing.
    fn settled(&self, store: &SensorStore) -> bool {
        let hwinfo = self.hwinfo.as_ref().is_none_or(|service| {
            let status = service.status();
            !status.connections.is_empty() || status.local_error.is_some()
        });
        let libre = self.libre.running().as_ref().is_none_or(|service| {
            let read = store.snapshot().block(&BlockKey::Libre).next().is_some();
            read || service.status().state == LibreState::Failed
        });
        hwinfo && libre
    }

    /// Waits for the first readings, `limit` at most.
    pub(crate) fn wait_settled(&self, store: &SensorStore, limit: Duration) {
        let started = Instant::now();
        while !self.settled(store) && started.elapsed() < limit {
            thread::sleep(Duration::from_millis(20));
        }
    }

    /// One line for each source: what it reads, or why it does not.
    pub(crate) fn status_lines(&self) -> Vec<String> {
        let mut lines = self.notes.clone();
        if let Some(service) = &self.hwinfo {
            let status = service.status();
            lines.push(match status.local_error {
                Some(error) => format!("HWiNFO: {error}"),
                None => format!("HWiNFO: {} connections", status.connections.len()),
            });
        }
        if let Some(service) = self.libre.running().as_ref() {
            let status = service.status();
            let error = status.last_error.unwrap_or_default();
            let line = format!("LibreHardwareMonitor: {:?} {error}", status.state);
            lines.push(line.trim_end().to_owned());
        }
        lines
    }

    /// Stops the sources, each within a time limit.
    pub(crate) fn stop(self, log: &Log) {
        for line in self.status_lines() {
            log.info(SOURCE, &line);
        }
        self.libre.stop();
        if let Some(Err(error)) = self.hwinfo.map(|service| service.stop(STOP_LIMIT)) {
            log.warning(SOURCE, &error.to_string());
        }
    }
}
