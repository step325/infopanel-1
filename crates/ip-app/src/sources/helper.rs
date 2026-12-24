//! The helper of LibreHardwareMonitor while the settings change: the old one is ended
//! before the new one is started (`ConfigModel.cs:417-434`).

#[cfg(test)]
mod tests;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ip_sensors::SensorStore;
use ip_sensors::libre::{HelperCommand, LibreService, LibreSettings};

use super::{Asked, SOURCE, STOP_LIMIT};
use crate::latest::Latest;
use crate::logging::Log;

/// A helper beside the program, as asked.
pub(super) fn libre(
    asked: Asked,
    program: &Path,
    store: Arc<SensorStore>,
) -> Result<LibreService, String> {
    if !asked.enabled {
        return Err("off in the settings".to_owned());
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
    LibreService::start(helper, wanted, store).map_err(|error| error.to_string())
}

/// Starts another helper when the settings ask for one.
pub(super) fn starter(
    program: PathBuf,
    store: Arc<SensorStore>,
    log: Log,
) -> impl FnMut(Asked) -> Option<LibreService> + Send + 'static {
    move |asked| match libre(asked, &program, store.clone()) {
        Ok(service) => {
            check_driver(&log);
            Some(service)
        }
        Err(why) => {
            log.warning(SOURCE, &format!("LibreHardwareMonitor: {why}"));
            None
        }
    }
}

/// The driver LibreHardwareMonitor reads the hardware through. The original offers to
/// install it (`App.xaml.cs:511-574`); here the log says it is missing.
pub(super) fn check_driver(log: &Log) {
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

/// What a running helper can be told.
pub(super) trait Helper: Send + 'static {
    fn set_storage(&self, on: bool);
    /// Ends it and waits for that.
    fn end(self) -> Result<(), String>;
}

impl Helper for LibreService {
    fn set_storage(&self, on: bool) {
        LibreService::set_storage(self, on);
    }

    fn end(self) -> Result<(), String> {
        self.stop(STOP_LIMIT).map_err(|error| error.to_string())
    }
}

type Slot<S> = Arc<Mutex<Option<S>>>;

fn lock<S>(slot: &Slot<S>) -> MutexGuard<'_, Option<S>> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the worker holds.
struct Change<S, F> {
    slot: Slot<S>,
    /// The interval the running helper was started with.
    interval: i32,
    start: F,
    log: Log,
}

impl<S: Helper, F: FnMut(Asked) -> Option<S>> Change<S, F> {
    fn to(&mut self, wanted: Asked) {
        let running = lock(&self.slot);
        if wanted.enabled
            && wanted.interval == self.interval
            && let Some(service) = running.as_ref()
        {
            service.set_storage(wanted.storage);
            return;
        }
        drop(running);
        // Out of the slot first: the interface is not held while the old one ends.
        let old = lock(&self.slot).take();
        if let Some(Err(why)) = old.map(Helper::end) {
            self.log.warning(SOURCE, &why);
        }
        if wanted.enabled {
            let started = (self.start)(wanted);
            *lock(&self.slot) = started;
            self.interval = wanted.interval;
        }
    }
}

/// The helper there is, changed by one worker.
pub(super) struct Supervised<S> {
    slot: Slot<S>,
    worker: Latest<Asked>,
    log: Log,
}

impl<S: Helper> Supervised<S> {
    /// Around `running`, started as `asked`; `start` starts another one.
    pub(super) fn new(
        running: Option<S>,
        asked: Asked,
        start: impl FnMut(Asked) -> Option<S> + Send + 'static,
        log: Log,
    ) -> Self {
        let slot = Arc::new(Mutex::new(running));
        let mut change = Change {
            slot: slot.clone(),
            interval: asked.interval,
            start,
            log: log.clone(),
        };
        let worker = Latest::new(move |wanted| change.to(wanted));
        Self { slot, worker, log }
    }

    /// Changes the helper as `wanted`, after what is being changed already.
    pub(super) fn ask(&self, wanted: Asked) -> io::Result<()> {
        self.worker.ask(wanted)
    }

    /// The helper running now.
    pub(super) fn running(&self) -> MutexGuard<'_, Option<S>> {
        lock(&self.slot)
    }

    /// Waits until the helper is as last asked, `limit` at most.
    pub(super) fn settle(&self, limit: Duration) -> bool {
        self.worker.settle(limit)
    }

    /// Waits for what is being changed, then ends the helper.
    pub(super) fn stop(self) {
        // One helper to end and one to start.
        if !self.settle(STOP_LIMIT * 2) {
            let why = "the helper is still being changed";
            self.log.warning(SOURCE, why);
        }
        let running = self.running().take();
        if let Some(Err(why)) = running.map(Helper::end) {
            self.log.warning(SOURCE, &why);
        }
    }
}
