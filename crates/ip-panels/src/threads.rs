//! Each panel on its own thread, stopped within a limit
//! (`Services/BeadaPanelTask.cs`, whose wait has none).

use std::collections::HashMap;
use std::io;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use ip_transport::StopSignal;

/// The thread of one panel. Dropping it asks the thread to stop.
#[derive(Debug)]
pub struct PanelThread {
    stop: StopSignal,
    /// Disconnected once the thread has ended, however it ended.
    ended: Receiver<()>,
}

impl PanelThread {
    /// Starts `job`, which must return after its stop signal is raised. A panel
    /// is not always quick to: a serial Turing one finishes the picture under
    /// way, for up to 30 s from when it sees the stop, plus the write during
    /// which the stop was raised and the exit budget. `turing_serial::STOP_LIMIT`
    /// is the whole of it.
    pub fn spawn(name: &str, job: impl FnOnce(&StopSignal) + Send + 'static) -> io::Result<Self> {
        let stop = StopSignal::new();
        let seen = stop.clone();
        let (alive, ended) = mpsc::channel();
        thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                // Held until the job returns or unwinds.
                let _alive = alive;
                job(&seen);
            })?;
        Ok(Self { stop, ended })
    }

    /// Raises the stop signal.
    pub fn request_stop(&self) {
        self.stop.stop();
    }

    /// Whether the thread has ended.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.ended.try_recv() == Err(TryRecvError::Disconnected)
    }

    /// Waits for the thread to end, `limit` at most; false if it has not. A
    /// thread stuck in a system call is left behind rather than waited for.
    #[must_use]
    pub fn wait(&self, limit: Duration) -> bool {
        self.ended.recv_timeout(limit) == Err(RecvTimeoutError::Disconnected)
    }
}

impl Drop for PanelThread {
    fn drop(&mut self) {
        self.request_stop();
    }
}

/// The running panels, by identifier.
#[derive(Debug, Default)]
pub struct PanelSet {
    panels: HashMap<String, PanelThread>,
}

impl PanelSet {
    /// Starts the panel `id`. False if its thread has not ended yet, even one
    /// already asked to stop: two threads must never hold one panel.
    pub fn start(
        &mut self,
        id: &str,
        job: impl FnOnce(&StopSignal) + Send + 'static,
    ) -> io::Result<bool> {
        if self
            .panels
            .get(id)
            .is_some_and(|panel| !panel.is_finished())
        {
            return Ok(false);
        }
        let thread = PanelThread::spawn(id, job)?;
        self.panels.insert(id.to_owned(), thread);
        Ok(true)
    }

    /// Whether `id` runs and has not been asked to stop.
    #[must_use]
    pub fn is_running(&self, id: &str) -> bool {
        let panel = self.panels.get(id);
        panel.is_some_and(|panel| !panel.stop.is_stopped() && !panel.is_finished())
    }

    /// The panels held: running, or stopping and not yet ended.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.panels.keys().cloned().collect()
    }

    /// Stops `id`, waiting `limit` at most; false if it has not ended.
    pub fn stop(&mut self, id: &str, limit: Duration) -> bool {
        let Some(panel) = self.panels.get(id) else {
            return true;
        };
        panel.request_stop();
        let ended = panel.wait(limit);
        if ended {
            self.panels.remove(id);
        }
        ended
    }

    /// Stops every panel at once, waiting `limit` at most for all of them
    /// together; returns those that have not ended. A shorter limit than the
    /// worst case of [`PanelThread::spawn`] may leave behind a sound panel.
    pub fn stop_all(&mut self, limit: Duration) -> Vec<String> {
        self.panels.values().for_each(PanelThread::request_stop);
        let deadline = Instant::now() + limit;
        self.panels.retain(|_, panel| {
            let left = deadline.saturating_duration_since(Instant::now());
            !panel.wait(left)
        });
        self.ids()
    }
}
