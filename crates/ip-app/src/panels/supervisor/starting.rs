//! The panels that are to start: the drivers that keep the saved ones, then one
//! thread for each.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ip_ui::PanelProblem;

use super::{Panels, Running};
use crate::panels::build::{build, claims};
use crate::panels::feed::Desk;
use crate::panels::observer::{Observer, SOURCE};
use crate::panels::spec::Spec;
use crate::panels::thread::Job;
use crate::panels::told::Told;
use crate::panels::wanted::{Entry, Identity};

/// Whether `entry` is off and another that is on names its device.
fn yields(entry: &Entry, wanted: &HashMap<&Identity, &Entry>) -> bool {
    let names = |other: &&&Entry| other.enabled && other.identity.same_device(&entry.identity);
    !entry.enabled && wanted.values().any(|other| names(&other))
}

impl Panels {
    /// Makes, before any panel starts, the drivers that keep the saved ones, on or off,
    /// so that none takes the device of another for its own. One that is off leaves its
    /// device to another that is on and names it.
    pub(super) fn reserve(&mut self, wanted: &HashMap<&Identity, &Entry>) {
        self.held.retain(|identity, built| {
            let asked = wanted.get(identity);
            asked.is_some_and(|entry| entry.spec == built.spec && !yields(entry, wanted))
        });
        for (identity, entry) in wanted {
            let spoken = self.running.contains_key(identity) || self.held.contains_key(identity);
            if spoken || !claims(&entry.spec) || yields(entry, wanted) {
                continue;
            }
            if let Some(built) = build(&entry.spec, &entry.live, &self.links, &self.masks) {
                self.held.insert((*identity).clone(), built);
            }
        }
    }

    pub(super) fn start(&mut self, entry: &Entry) -> bool {
        let identity = &entry.identity;
        let name = identity.name();
        let known = self.running.contains_key(identity) || self.refused.contains(identity);
        // Never two threads for one panel: the old one is waited for.
        if self.brake.is_pulled() || known || !self.brake.set().stop(&name, Duration::ZERO) {
            return false;
        }
        self.board.forget(identity);
        let held = self.held.remove(identity);
        let made = held.or_else(|| build(&entry.spec, &entry.live, &self.links, &self.masks));
        let Some(built) = made else {
            self.refuse(identity, &entry.spec);
            return true;
        };
        let desk = Arc::new(Desk::new(entry.live.clone()));
        let job = Job {
            driver: built.driver,
            desk: desk.clone(),
            frames: self.frames.clone(),
            observer: self.observer(identity, built.told),
            links: self.links.clone(),
        };
        match self.brake.start(&name, move |stop| job.run(stop)) {
            Ok(started) => {
                if started {
                    let running = Running {
                        spec: built.spec,
                        desk,
                        handles: built.handles,
                    };
                    self.running.insert(identity.clone(), running);
                }
                started
            }
            Err(error) => {
                self.log.error(SOURCE, &format!("{name}: {error}"));
                false
            }
        }
    }

    fn observer(&self, identity: &Identity, told: Told) -> Observer {
        Observer {
            panel: identity.clone(),
            board: self.board.clone(),
            told,
            log: self.log.clone(),
            mail: self.mail.clone(),
        }
    }

    fn refuse(&mut self, identity: &Identity, spec: &Spec) {
        let why = match spec {
            Spec::Unsupported(why) => why.clone(),
            _ => "not supported".to_owned(),
        };
        self.log
            .warning(SOURCE, &format!("{}: {why}", identity.name()));
        self.board.update(identity, |report| {
            report.status.problem = Some(PanelProblem::Other(why));
        });
        self.refused.insert(identity.clone());
    }
}
