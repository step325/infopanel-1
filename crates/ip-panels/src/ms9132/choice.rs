//! Which of the connected bridges a saved panel is.

use ip_transport::BulkTransport;

use super::bridges::Candidate;
use super::control::Control;
use super::discovery::{Ms9132Links, OPEN_TIMEOUT};
use super::edid::family;
use super::{EdidFamily, Ms9132Kind, VIDEO_INTERFACE};
use crate::claims::Claim;
use crate::{PanelError, RunContext};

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
    let Some(claim) = links.claims.hold(&candidate.device_id) else {
        return Ok(None);
    };
    let bulk = links
        .opener
        .open_bulk(video, VIDEO_INTERFACE, OPEN_TIMEOUT)?;
    let (control, size) = links.control(candidate, context)?;
    Ok(Some(Taken {
        bulk,
        control,
        serial: video.serial_number.clone(),
        size,
        claim,
    }))
}

/// Among the bridges no driver is saved with: the only one there is, or else the
/// only one whose EDID is that of `kind`. Never guessed among two.
fn another(
    links: &mut Ms9132Links,
    others: &[Candidate],
    kind: Ms9132Kind,
    context: RunContext<'_>,
) -> Result<Taken, PanelError> {
    let mut opened = Vec::new();
    // One that does not open must not hide the others.
    let mut failed = PanelError::NotFound;
    for candidate in others {
        match open(links, candidate, context) {
            Ok(taken) => opened.extend(taken),
            Err(PanelError::Stopped) => return Err(PanelError::Stopped),
            Err(error) => failed = error,
        }
    }
    if opened.len() > 1 {
        opened.retain(|taken| taken.size.is_some_and(|size| is_own(kind, size)));
    }
    opened.retain(|taken| may_drive(kind, taken.size));
    match opened.len() {
        1 => opened.pop().ok_or(failed),
        0 => Err(failed),
        _ => Err(PanelError::NotFound),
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
    for candidate in &named {
        match open(links, candidate, context)? {
            Some(taken) if may_drive(kind, taken.size) => return Ok(taken),
            _ => {}
        }
    }
    others.retain(|candidate| !candidate.ids().any(|id| links.claims.is_saved(id)));
    another(links, &others, kind, context)
}
