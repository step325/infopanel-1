//! Which bridge a saved panel is opened on: only one that bears its name, or the
//! only one there is (`docs/rust-port/PIANO.md`, the MS9132 bridges).

use super::Ms9132Kind;
use super::bridges::Bridges;
use super::candidate::Candidate;
use super::discovery::Ms9132Links;
use super::opening::{Opened, Taken, open};
use crate::{PanelError, RunContext};

/// The bridges that bear the saved name, by what came of each.
#[derive(Default)]
struct Survey {
    mine: Vec<Taken>,
    unknown: Vec<Taken>,
    held: bool,
    failed: Option<PanelError>,
    /// One is not surely put together.
    unsure: bool,
    foreign: bool,
    driverless: bool,
}

impl Survey {
    /// The bridge to take. With more than one candidate, all of them must have
    /// opened: the one left is not taken because another does not answer now.
    /// `orphan` says that the name is also that of an interface of no bridge.
    fn choose(self, orphan: bool) -> Result<Taken, PanelError> {
        if self.unsure || (orphan && self.mine.is_empty()) {
            return Err(PanelError::Ambiguous);
        }
        if self.held {
            return Err(PanelError::Busy);
        }
        if let Some(error) = self.failed {
            return Err(error);
        }
        let mut fitting = match self.mine.is_empty() {
            true => self.unknown,
            false => self.mine,
        };
        if fitting.len() > 1 {
            return Err(PanelError::Ambiguous);
        }
        fitting.pop().ok_or(match (self.driverless, self.foreign) {
            (true, _) => PanelError::NoVideoInterface,
            (false, true) => PanelError::OtherFamily,
            (false, false) => PanelError::NotFound,
        })
    }
}

/// Opens the bridges that bear the saved name. Left out are those no one can
/// drive for lack of video, those of the other panel and, among several, those
/// another driver saved by one of their interfaces.
fn survey(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    bearing: &[&Candidate],
    context: RunContext<'_>,
) -> Result<Survey, PanelError> {
    let mut survey = Survey::default();
    for candidate in bearing {
        if candidate.bulk.is_none() {
            survey.driverless = true;
        } else if bearing.len() > 1 && candidate.is_saved_by_interface(&links.claims) {
            continue;
        } else if candidate.unsure {
            survey.unsure = true;
        } else {
            match open(links, kind, candidate, context) {
                Ok(Opened::Mine(taken)) => survey.mine.push(taken),
                Ok(Opened::Unknown(taken)) => survey.unknown.push(taken),
                Ok(Opened::Foreign) => survey.foreign = true,
                Ok(Opened::Held) => survey.held = true,
                Err(PanelError::Stopped) => return Err(PanelError::Stopped),
                Err(error) => survey.failed = Some(error),
            }
        }
    }
    Ok(survey)
}

/// The only bridge connected, whatever its name, if it is free, no driver is
/// saved with it and it is not of another family than that of `kind`.
fn only(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    bridges: &Bridges,
    context: RunContext<'_>,
) -> Result<Taken, PanelError> {
    let Some(candidate) = bridges.only() else {
        return Err(PanelError::NotFound);
    };
    if candidate.ids().iter().any(|id| links.claims.is_saved(id)) {
        return Err(PanelError::NotFound);
    }
    if candidate.unsure {
        return Err(PanelError::Ambiguous);
    }
    match open(links, kind, candidate, context)? {
        Opened::Mine(taken) | Opened::Unknown(taken) => Ok(taken),
        Opened::Foreign => Err(PanelError::OtherFamily),
        Opened::Held => Err(PanelError::NotFound),
    }
}

/// Opens the bridge of the panel saved as `saved`.
pub(super) fn take(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    saved: &str,
    context: RunContext<'_>,
) -> Result<Taken, PanelError> {
    let bridges = links.bridges()?;
    let bearing: Vec<&Candidate> = bridges.list.iter().filter(|c| c.is(saved)).collect();
    let orphan = bridges.orphan_is(saved);
    if bearing.is_empty() && !orphan {
        return only(links, kind, &bridges, context);
    }
    survey(links, kind, &bearing, context)?.choose(orphan)
}
