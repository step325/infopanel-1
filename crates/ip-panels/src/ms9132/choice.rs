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
    /// All those left are saved by other drivers.
    reserved: bool,
    /// One is in use by a driver of the other panel.
    lent: bool,
}

impl Survey {
    /// The bridge to take. With more than one candidate, all of them must have
    /// opened: the one left is not taken because another does not answer now.
    /// `orphan` says that the name is also that of an interface of no bridge.
    fn choose(self, orphan: bool) -> Result<Taken, PanelError> {
        if self.unsure || orphan {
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
        fitting.pop().ok_or(if self.reserved || self.lent {
            PanelError::Busy
        } else if self.driverless {
            PanelError::NoVideoInterface
        } else if self.foreign {
            PanelError::OtherFamily
        } else {
            PanelError::NotFound
        })
    }
}

/// What came of a bridge left to choose from; none if it is not surely put
/// together.
type Judged = Option<Result<Opened, PanelError>>;

impl Survey {
    fn note(&mut self, judged: Judged) {
        match judged {
            None => self.unsure = true,
            Some(Ok(Opened::Mine(taken))) => self.mine.push(taken),
            Some(Ok(Opened::Unknown(taken))) => self.unknown.push(taken),
            Some(Ok(Opened::Foreign)) => self.foreign = true,
            Some(Ok(Opened::Held)) => self.held = true,
            Some(Ok(Opened::Lent)) => self.lent = true,
            Some(Err(error)) => self.failed = Some(error),
        }
    }
}

/// Opens the bridges that bear the saved name. First left out are those no one
/// can drive for lack of video, those of the other panel and those its driver
/// has in use; then, if more than one is left, those another driver saved by one
/// of their interfaces. The one left is not taken either if a driver of the same
/// panel saved it so: that driver's own may be unplugged, or be this very one
/// saved more precisely.
fn survey(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    bearing: &[&Candidate],
    saved: &str,
    context: RunContext<'_>,
) -> Result<Survey, PanelError> {
    let mut survey = Survey::default();
    let mut left = Vec::new();
    for &candidate in bearing {
        if candidate.bulk.is_none() {
            survey.driverless = true;
            continue;
        }
        let judged = match candidate.unsure {
            true => None,
            false => Some(open(links, kind, candidate, context)),
        };
        match judged {
            Some(Err(PanelError::Stopped)) => return Err(PanelError::Stopped),
            Some(Ok(Opened::Foreign)) => survey.foreign = true,
            Some(Ok(Opened::Lent)) => survey.lent = true,
            judged => left.push((candidate, judged)),
        }
    }
    if left.len() > 1 {
        left.retain(|(candidate, _)| !candidate.is_saved_by_another(&links.claims, saved));
        survey.reserved = left.is_empty();
    }
    // One not surely put together is `Ambiguous` whoever saved it. A driver
    // that names an interface of the bridge is as precise as the peer: the
    // first to open has it.
    if let [(candidate, Some(_))] = left.as_slice()
        && !candidate.has_interface(saved)
        && candidate.is_saved_by_a_peer(&links.claims, saved, kind)
    {
        survey.reserved = true;
        left.clear();
    }
    for (_, judged) in left {
        survey.note(judged);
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
        Opened::Held | Opened::Lent => Err(PanelError::NotFound),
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
    survey(links, kind, &bearing, saved, context)?.choose(orphan)
}
