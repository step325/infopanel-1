//! Which bridge a saved panel is opened on: only one that bears its name, or the
//! only one there is (`docs/rust-port/PIANO.md`, the MS9132 bridges).

use ip_transport::BulkTransport;

use super::bridges::{Bridges, Candidate};
use super::control::Control;
use super::discovery::{Ms9132Links, OPEN_TIMEOUT};
use super::edid::family;
use super::{EdidFamily, Ms9132Kind, VIDEO_INTERFACE};
use crate::claims::Claim;
use crate::{PanelError, RunContext, siblings};

/// A bridge with both interfaces open.
pub(super) struct Taken {
    pub bulk: Box<dyn BulkTransport>,
    pub control: Control,
    /// Serial number of the device.
    pub serial: Option<String>,
    pub size: Option<(u32, u32)>,
    /// One for each of its interfaces.
    pub claims: Vec<Claim>,
}

/// Whether the EDID is that of the panel of `kind`: one that cannot be read is
/// of no family.
fn may_drive(kind: Ms9132Kind, size: Option<(u32, u32)>) -> bool {
    let wanted = match kind {
        Ms9132Kind::Ds339 => EdidFamily::Ds339,
        Ms9132Kind::Vmax46 => EdidFamily::Vmax,
    };
    size.is_some_and(|size| family(size) == wanted)
}

/// Opens the video interface first: without it nothing is powered on. None if
/// another driver holds the bridge.
fn open(
    links: &mut Ms9132Links,
    candidate: &Candidate,
    context: RunContext<'_>,
) -> Result<Option<Taken>, PanelError> {
    let Some(claims) = candidate.hold(&links.claims) else {
        return Ok(None);
    };
    let Some(video) = &candidate.bulk else {
        return Err(PanelError::NoVideoInterface);
    };
    let bulk = links
        .opener
        .open_bulk(video, VIDEO_INTERFACE, OPEN_TIMEOUT)?;
    let (control, size) = links.control(candidate, context)?;
    Ok(Some(Taken {
        bulk,
        control,
        serial: siblings::serial(video).map(str::to_owned),
        size,
        claims,
    }))
}

/// The one bridge of those that bear `saved` which is free, opens and is of the
/// family of `kind`. One that does not must not hide it.
fn named(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    candidates: &[&Candidate],
    mut doubtful: bool,
    context: RunContext<'_>,
) -> Result<Taken, PanelError> {
    let mut fitting = Vec::new();
    let mut held = false;
    let mut failed = PanelError::NotFound;
    for candidate in candidates {
        if candidate.unsure {
            doubtful = true;
            continue;
        }
        match open(links, candidate, context) {
            Ok(Some(taken)) if may_drive(kind, taken.size) => fitting.push(taken),
            Ok(Some(_)) => {}
            Ok(None) => held = true,
            Err(PanelError::Stopped) => return Err(PanelError::Stopped),
            Err(error) => failed = error,
        }
    }
    if fitting.len() > 1 {
        return Err(PanelError::Ambiguous);
    }
    fitting.pop().ok_or(match (doubtful, held) {
        (true, _) => PanelError::Ambiguous,
        (false, true) => PanelError::Busy,
        (false, false) => failed,
    })
}

/// The only bridge connected, whatever its name, if it is free, no driver is
/// saved with it and it is of the family of `kind`.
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
    let taken = open(links, candidate, context)?;
    let fitting = taken.filter(|taken| may_drive(kind, taken.size));
    fitting.ok_or(PanelError::NotFound)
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
    let doubtful = bridges.orphan_is(saved);
    match bearing.is_empty() && !doubtful {
        true => only(links, kind, &bridges, context),
        false => named(links, kind, &bearing, doubtful, context),
    }
}
