//! Which of the connected bridges a saved panel is.

use ip_transport::BulkTransport;

use super::bridges::Candidate;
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
    pub claim: Claim,
}

fn is_own(kind: Ms9132Kind, size: (u32, u32)) -> bool {
    let wanted = match kind {
        Ms9132Kind::Ds339 => EdidFamily::Ds339,
        Ms9132Kind::Vmax46 => EdidFamily::Vmax,
    };
    family(size) == wanted
}

/// Whether the driver of `kind` may drive a panel of this size. The DS339 one
/// follows the EDID, as in the C#; the VMAX one would program 320x960 on any
/// panel, so it takes its own only. An unreadable EDID forbids nothing.
fn may_drive(kind: Ms9132Kind, size: Option<(u32, u32)>) -> bool {
    size.is_none_or(|size| match kind {
        Ms9132Kind::Ds339 => family(size) != EdidFamily::ValkyrieV360,
        Ms9132Kind::Vmax46 => is_own(kind, size),
    })
}

/// Opens the video interface first: without it nothing is powered on. None if
/// another driver holds the bridge.
fn open(
    links: &mut Ms9132Links,
    candidate: &Candidate,
    context: RunContext<'_>,
) -> Result<Option<Taken>, PanelError> {
    let Some(video) = &candidate.bulk else {
        return Err(PanelError::NoVideoInterface);
    };
    if candidate.unsure {
        return Err(PanelError::Ambiguous);
    }
    let Some(claim) = links.claims.hold(candidate.key()) else {
        return Ok(None);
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
        claim,
    }))
}

/// The bridges of `candidates` that open and are held by no other driver, and
/// why the last of the others did not.
fn open_all(
    links: &mut Ms9132Links,
    candidates: &[Candidate],
    context: RunContext<'_>,
) -> Result<(Vec<Taken>, Option<PanelError>), PanelError> {
    let mut opened = Vec::new();
    // One that does not open must not hide the others.
    let mut failed = None;
    for candidate in candidates {
        match open(links, candidate, context) {
            Ok(taken) => opened.extend(taken),
            Err(PanelError::Stopped) => return Err(PanelError::Stopped),
            Err(error) => failed = Some(error),
        }
    }
    Ok((opened, failed))
}

/// The one the driver of `kind` takes: the only one there is, or else the only
/// one whose EDID is that of `kind`. Never guessed among two.
fn single(mut opened: Vec<Taken>, kind: Ms9132Kind) -> Result<Option<Taken>, PanelError> {
    if opened.len() > 1 {
        opened.retain(|taken| taken.size.is_some_and(|size| is_own(kind, size)));
        if opened.is_empty() {
            return Err(PanelError::Ambiguous);
        }
    }
    opened.retain(|taken| may_drive(kind, taken.size));
    match opened.len() {
        0 | 1 => Ok(opened.pop()),
        _ => Err(PanelError::Ambiguous),
    }
}

/// Opens the bridge of the panel saved as `saved`.
pub(super) fn take(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    saved: &str,
    context: RunContext<'_>,
) -> Result<Taken, PanelError> {
    let (named, mut others): (Vec<_>, Vec<_>) = links
        .candidates()?
        .into_iter()
        .partition(|candidate| candidate.is(saved));
    let (opened, failed) = open_all(links, &named, context)?;
    // A bridge of that name which does not open may be the saved one.
    if let Some(error) = failed {
        return Err(error);
    }
    if let Some(taken) = single(opened, kind)? {
        return Ok(taken);
    }
    others.retain(|candidate| !candidate.ids().iter().any(|id| links.claims.is_saved(id)));
    let (opened, failed) = open_all(links, &others, context)?;
    // Among bridges of other names, the saved one is just not found.
    let taken = single(opened, kind).map_err(|_| PanelError::NotFound)?;
    taken.ok_or(failed.unwrap_or(PanelError::NotFound))
}
