//! Starts and stops the panels as the settings ask: one thread for each enabled
//! panel, never two for one (`DoWorkAsync` of the C# tasks).

mod reports;
mod starting;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use ip_model::Guid;
use ip_render::SharedFrames;
use ip_transport::StopSignal;

use super::Hardware;
use super::board::Board;
use super::brake::Brake;
use super::build::{Built, Handles};
use super::feed::Desk;
use super::links::Links;
use super::masks::Masks;
use super::observer::SOURCE;
use super::search::Search;
use super::spec::Spec;
use super::wanted::{Entry, Identity};
use crate::logging::Log;
use crate::mail::Mail;

/// How long the panels are waited for when the system suspends or its session ends:
/// Windows gives a suspend about two seconds.
pub(crate) const SUSPEND_LIMIT: Duration = Duration::from_millis(1500);

/// A panel asked to run.
struct Running {
    spec: Spec,
    desk: Arc<Desk>,
    handles: Handles,
}

/// The panels of the program.
pub(crate) struct Panels {
    pub(super) links: Arc<Links>,
    frames: SharedFrames,
    log: Log,
    mail: Mail,
    board: Board,
    brake: Brake,
    running: HashMap<Identity, Running>,
    /// Drivers of saved panels not running, which keep them from the others.
    held: HashMap<Identity, Built>,
    /// What was last asked.
    wanted: Vec<Entry>,
    /// Models not supported, not to be tried again (05-22).
    refused: HashSet<Identity>,
    masks: Masks,
    /// Raised at the end, for the searches under way.
    ending: StopSignal,
}

/// One entry for each panel: the first enabled one, else the first.
fn each(entries: &[Entry]) -> HashMap<&Identity, &Entry> {
    let mut found: HashMap<&Identity, &Entry> = HashMap::new();
    for entry in entries {
        let kept = found.entry(&entry.identity).or_insert(entry);
        if !kept.enabled && entry.enabled {
            *kept = entry;
        }
    }
    found
}

impl Panels {
    pub(crate) fn new(
        hardware: Arc<dyn Hardware>,
        frames: SharedFrames,
        log: Log,
        mail: Mail,
    ) -> Self {
        Self {
            links: Arc::new(Links::new(hardware)),
            frames,
            brake: Brake::new(log.clone()),
            log,
            mail,
            board: Board::default(),
            running: HashMap::new(),
            held: HashMap::new(),
            wanted: Vec::new(),
            refused: HashSet::new(),
            masks: Masks::default(),
            ending: StopSignal::new(),
        }
    }

    /// A search over the same devices and claims as the panels.
    pub(crate) fn search(&self) -> Search {
        Search::new(self.links.clone(), self.ending.clone())
    }

    /// Ends the searches and stops every panel, waiting `limit` for them. With the brake
    /// already pulled, at a suspend or at the end of the session, nothing is waited for:
    /// whoever pulled it does.
    pub(crate) fn shutdown(&mut self, limit: Duration) {
        // The program stops twice on the way out: a stuck panel is waited for once.
        if self.ending.is_stopped() {
            return;
        }
        self.ending.stop();
        if self.brake.is_pulled() {
            self.running.clear();
        } else {
            self.suspend_within(limit);
        }
    }

    /// The profiles the enabled panels show, which are to be drawn.
    pub(crate) fn profiles(&self) -> HashSet<Guid> {
        let shown = self.wanted.iter().filter(|entry| entry.enabled);
        shown.filter_map(|entry| entry.live.profile).collect()
    }

    /// Makes the running panels those of `entries`; true if some started or
    /// stopped. Nothing at the end of the session, whose wait holds the threads.
    pub(crate) fn supervise(&mut self, entries: Vec<Entry>) -> bool {
        if self.brake.is_ending() {
            return false;
        }
        self.wanted = entries;
        let entries = std::mem::take(&mut self.wanted);
        let wanted = each(&entries);
        let mut changed = self.stop_unwanted(&wanted);
        self.reserve(&wanted);
        for entry in entries.iter().filter(|entry| entry.enabled) {
            let first = wanted.get(&entry.identity);
            if first.is_some_and(|first| std::ptr::eq(*first, entry)) {
                changed |= self.start(entry);
            }
        }
        for (identity, running) in &self.running {
            if let Some(entry) = wanted.get(identity) {
                running.desk.set_live(entry.live.clone());
                running.handles.apply(&entry.live, &self.masks);
            }
        }
        self.wanted = entries;
        changed
    }

    fn stop_unwanted(&mut self, wanted: &HashMap<&Identity, &Entry>) -> bool {
        let keeps = |identity: &Identity, running: &Running| {
            let asked = wanted.get(identity);
            asked.is_some_and(|entry| entry.enabled && entry.spec == running.spec)
                && self.brake.set().is_running(&identity.name())
        };
        let going: Vec<Identity> = self
            .running
            .iter()
            .filter(|(identity, running)| !keeps(identity, running))
            .map(|(identity, _)| identity.clone())
            .collect();
        for identity in &going {
            self.running.remove(identity);
            // Without waiting: the next rounds see it end.
            self.brake.set().stop(&identity.name(), Duration::ZERO);
            self.log
                .info(SOURCE, &format!("{}: stopped", identity.name()));
        }
        let gone = |identity: &Identity| !wanted.get(identity).is_some_and(|e| e.enabled);
        self.refused.retain(|identity| !gone(identity));
        !going.is_empty()
    }

    /// What stops the panels from another thread; those it has stopped are seen to
    /// have ended at the next [`Self::supervise`].
    pub(crate) fn brake(&self) -> Brake {
        self.brake.clone()
    }

    /// Stops every panel and waits `limit` for them; nothing starts until
    /// [`Self::resume`].
    pub(crate) fn suspend_within(&mut self, limit: Duration) {
        self.running.clear();
        self.brake.pull(limit);
    }

    pub(crate) fn resume(&mut self) {
        self.brake.release();
    }
}
