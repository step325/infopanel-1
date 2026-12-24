//! The two ways to read LibreHardwareMonitor: the helper beside the program, with the
//! library, or another LibreHardwareMonitor already open, through its web server.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use ip_sensors::SensorStore;
use ip_sensors::libre::web::{WebService, WebSource, WebState};
use ip_sensors::libre::{
    Catalog, HelperCommand, LibreService, LibreSettings, LibreState, STOP_LIMIT,
};

use super::helper::Helper;
use super::{Asked, SOURCE};
use crate::logging::Log;

/// The source that is running.
pub(super) enum Libre {
    Helper(LibreService),
    Web(WebService),
}

impl Libre {
    /// What was found.
    pub(super) fn catalog(&self) -> Option<Arc<Catalog>> {
        match self {
            Self::Helper(service) => service.catalog(),
            Self::Web(service) => service.catalog(),
        }
    }

    /// Why it gives nothing now; `None` while it reads or is starting.
    pub(super) fn trouble(&self) -> Option<String> {
        match self {
            Self::Helper(service) => {
                let status = service.status();
                let reading = matches!(status.state, LibreState::Running { .. });
                status.last_error.filter(|_| !reading)
            }
            Self::Web(service) => {
                let status = service.status();
                let failed = status.state == WebState::Unavailable;
                status.last_error.filter(|_| failed).map(|e| e.to_string())
            }
        }
    }

    /// Whether it is past its start: it has read or it has given up.
    pub(super) fn settled(&self, read: bool) -> bool {
        read || match self {
            Self::Helper(service) => service.status().state == LibreState::Failed,
            Self::Web(service) => service.status().state == WebState::Unavailable,
        }
    }

    /// One line for `--dump-sensors` and the end of the log.
    pub(super) fn status_line(&self) -> String {
        let (state, error) = match self {
            Self::Helper(service) => {
                let status = service.status();
                let error = status.last_error.unwrap_or_default();
                (format!("{:?}", status.state), error)
            }
            Self::Web(service) => {
                let status = service.status();
                let error = status.last_error.map(|e| e.to_string());
                let state = format!("external, {:?}", status.state);
                (state, error.unwrap_or_default())
            }
        };
        let line = format!("LibreHardwareMonitor: {state} {error}");
        line.trim_end().to_owned()
    }
}

impl Helper for Libre {
    fn set_storage(&self, on: bool) {
        // The external program reads what its own menu says.
        if let Self::Helper(service) = self {
            service.set_storage(on);
        }
    }

    fn end(self) -> Result<(), String> {
        let done = match self {
            Self::Helper(service) => service.stop(STOP_LIMIT),
            Self::Web(service) => service.stop(STOP_LIMIT),
        };
        done.map_err(|error| error.to_string())
    }
}

/// The source the settings ask for.
fn source(asked: &Asked, program: &Path, store: Arc<SensorStore>) -> Result<Libre, String> {
    if !asked.enabled {
        return Err("off in the settings".to_owned());
    }
    if let Some(address) = &asked.external {
        let source = WebSource::from_address(address).map_err(|error| error.to_string())?;
        let service = WebService::start(source, store);
        return service.map(Libre::Web).map_err(|error| error.to_string());
    }
    let helper = HelperCommand::beside(program);
    if !helper.program().is_file() {
        let path = helper.program().display();
        return Err(format!("the helper is not there: {path}"));
    }
    let wanted = LibreSettings {
        storage: asked.storage,
        storage_interval: asked.interval,
    };
    let service = LibreService::start(helper, wanted, store);
    service
        .map(Libre::Helper)
        .map_err(|error| error.to_string())
}

/// Why the last start failed.
pub(super) type Failure = Arc<Mutex<Option<String>>>;

pub(super) fn failure_of(failure: &Failure) -> Option<String> {
    let held = failure.lock().unwrap_or_else(PoisonError::into_inner);
    held.clone()
}

/// Starts the sources the settings ask for, one after another; why one does not start
/// goes to the log and to `failure`.
pub(super) fn starter(
    program: PathBuf,
    store: Arc<SensorStore>,
    failure: Failure,
    log: Log,
) -> impl FnMut(Asked) -> Option<Libre> + Send + 'static {
    move |asked| {
        let started = source(&asked, &program, store.clone());
        let why = started.as_ref().err().filter(|_| asked.enabled);
        if let Some(why) = why {
            log.warning(SOURCE, &format!("LibreHardwareMonitor: {why}"));
        } else if asked.enabled && asked.external.is_none() {
            check_driver(&log);
        }
        let mut held = failure.lock().unwrap_or_else(PoisonError::into_inner);
        *held = why.cloned();
        started.ok()
    }
}

/// The driver LibreHardwareMonitor reads the hardware through. The original offers to
/// install it (`App.xaml.cs:511-574`); here the log says it is missing.
fn check_driver(log: &Log) {
    #[cfg(windows)]
    {
        let status = ip_sensors::pawnio::detect();
        if !status.is_installed() || status.needs_update() {
            let page = ip_sensors::pawnio::DOWNLOAD_PAGE;
            log.warning(SOURCE, &format!("PawnIO: {status}; see {page}"));
        }
    }
    #[cfg(not(windows))]
    let _ = log;
}
