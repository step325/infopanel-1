//! The loop that keeps one helper alive.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::process::{Event, Helper};
use super::status::Shared;
use super::{Backoff, Command, HelperCommand, LibreSettings, LibreState};
use super::{Outcome, PROTOCOL, Session, Timings};
use crate::{BlockKey, SensorStore};

/// Why a run ended.
enum End {
    /// The service asked for it.
    Stopped,
    /// The helper failed; `patience` is how long it may still take to leave.
    Lost { why: String, patience: Duration },
    /// It speaks another protocol: starting it again would change nothing.
    Incompatible(u32),
}

pub(super) struct Supervisor {
    pub(super) command: HelperCommand,
    pub(super) settings: LibreSettings,
    pub(super) store: Arc<SensorStore>,
    pub(super) timings: Timings,
    pub(super) shared: Shared,
    pub(super) events: Receiver<Event>,
    pub(super) sender: Sender<Event>,
}

impl Supervisor {
    /// Runs helpers until told to stop or until there is no point in another one.
    pub(super) fn run(mut self) {
        let mut backoff = Backoff::new(self.timings.restart);
        for run in 0_u64.. {
            let started = Instant::now();
            let failure = self.one_run(run);
            self.store.remove(&BlockKey::Libre);
            self.shared.set_catalog(None);
            let Some(why) = failure else {
                return self.shared.set_state(LibreState::Stopped);
            };
            let delay = match why {
                Ok(why) => {
                    self.shared.set_error(why);
                    backoff.after_run(started.elapsed())
                }
                Err(incompatible) => {
                    self.shared.set_error(incompatible);
                    None
                }
            };
            let Some(delay) = delay else {
                return self.shared.set_state(LibreState::Failed);
            };
            self.shared.count_restart();
            if !self.wait(delay) {
                return self.shared.set_state(LibreState::Stopped);
            }
        }
    }

    /// One helper from start to end. `None` after a requested stop; otherwise what went
    /// wrong, as `Err` when another helper would fail the same way.
    fn one_run(&mut self, run: u64) -> Option<Result<String, String>> {
        self.shared.set_state(LibreState::Starting);
        let mut helper = match Helper::spawn(&self.command, run, &self.sender, &self.shared) {
            Ok(helper) => helper,
            Err(error) => return Some(Ok(format!("cannot start the helper: {error}"))),
        };
        helper.send(&self.settings.start_command());
        match self.watch(run, &mut helper) {
            End::Stopped => {
                helper.send(&Command::Stop);
                helper.finish(self.timings.grace);
                None
            }
            End::Lost { why, patience } => Some(Ok(match helper.finish(patience) {
                Some(status) => format!("{why} ({status})"),
                None => why,
            })),
            End::Incompatible(version) => {
                helper.finish(Duration::ZERO);
                Some(Err(format!(
                    "the helper speaks protocol {version}, not {PROTOCOL}"
                )))
            }
        }
    }

    /// Follows a running helper. It has to say hello in time and then keep talking.
    fn watch(&mut self, run: u64, helper: &mut Helper) -> End {
        let mut session = Session::default();
        let mut limit = self.timings.hello;
        let mut heard = Instant::now();
        let mut reported = String::new();
        loop {
            let left = limit.saturating_sub(heard.elapsed());
            let text = match self.events.recv_timeout(left) {
                Ok(Event::Line { run: of, text }) if of == run => text,
                Ok(Event::Closed { run: of }) if of == run => {
                    return End::Lost {
                        why: format!("the helper closed its output{reported}"),
                        patience: self.timings.grace,
                    };
                }
                Ok(Event::Stop) | Err(RecvTimeoutError::Disconnected) => return End::Stopped,
                Ok(Event::Storage(on)) => {
                    self.settings.storage = on;
                    helper.send(&Command::Storage { on });
                    continue;
                }
                // The end of an earlier helper.
                Ok(_) => continue,
                Err(RecvTimeoutError::Timeout) => {
                    return End::Lost {
                        why: format!("no message from the helper for {limit:?}{reported}"),
                        patience: Duration::ZERO,
                    };
                }
            };
            match session.handle(&text, &self.store) {
                Outcome::Ignored => continue,
                Outcome::Incompatible(version) => return End::Incompatible(version),
                Outcome::Hello { version, elevated } => {
                    limit = self.timings.silence;
                    self.shared
                        .set_state(LibreState::Running { version, elevated });
                }
                Outcome::Progress => self.shared.set_catalog(session.catalog()),
                Outcome::Reported(error) => {
                    reported = format!(" after reporting {error}");
                    self.shared.set_error(error);
                }
            }
            heard = Instant::now();
        }
    }

    /// Waits before a restart; `false` if the service asked to stop meanwhile.
    fn wait(&mut self, delay: Duration) -> bool {
        let start = Instant::now();
        loop {
            match self
                .events
                .recv_timeout(delay.saturating_sub(start.elapsed()))
            {
                Ok(Event::Stop) | Err(RecvTimeoutError::Disconnected) => return false,
                Ok(Event::Storage(on)) => self.settings.storage = on,
                Ok(Event::Line { .. } | Event::Closed { .. }) => {}
                Err(RecvTimeoutError::Timeout) => return true,
            }
        }
    }
}
