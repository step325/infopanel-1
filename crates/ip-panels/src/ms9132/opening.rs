//! Opening one bridge and telling by its EDID whose panel it is.

use ip_transport::BulkTransport;

use super::candidate::Candidate;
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
    /// One for each of its interfaces.
    pub claims: Vec<Claim>,
}

/// What the EDID of a bridge says to the driver of one panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edid {
    Mine,
    /// Of the other panel, or of a third one: never driven.
    Foreign,
    /// Not read, or of a size sold behind several panels.
    Unknown,
}

fn edid_of(kind: Ms9132Kind, size: Option<(u32, u32)>) -> Edid {
    let Some(size) = size else {
        return Edid::Unknown;
    };
    // The only size of each panel that says which it is.
    let (mine, other) = match kind {
        Ms9132Kind::Ds339 => ((376, 960), (320, 960)),
        Ms9132Kind::Vmax46 => ((320, 960), (376, 960)),
    };
    if size == mine {
        Edid::Mine
    } else if size == other || family(size) == EdidFamily::ValkyrieV360 {
        Edid::Foreign
    } else {
        Edid::Unknown
    }
}

/// Notes on every interface of a held bridge the size its panel said.
pub(super) fn note_size(claims: &[Claim], size: (u32, u32)) {
    for claim in claims {
        claim.note_size(size);
    }
}

/// What came of opening one bridge.
pub(super) enum Opened {
    /// Another driver holds it.
    Held,
    /// A driver of the other panel has it in use.
    Lent,
    Foreign,
    Mine(Taken),
    Unknown(Taken),
}

/// Opens the video interface first: without it nothing is powered on. The EDID
/// is read even if it does not open: a bridge of the other panel is left out
/// all the same.
pub(super) fn open(
    links: &mut Ms9132Links,
    kind: Ms9132Kind,
    candidate: &Candidate,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let Some(claims) = candidate.hold(&links.claims) else {
        // Who holds it has told whose panel it is, or it may be this one.
        let noted = candidate.noted_size(&links.claims);
        let lent = candidate.is_used_by_another_panel(&links.claims, kind);
        // A size known to be of this driver makes it its bridge, whoever has it.
        return Ok(match edid_of(kind, noted) {
            Edid::Foreign => Opened::Foreign,
            Edid::Unknown if lent => Opened::Lent,
            _ => Opened::Held,
        });
    };
    let Some(video) = &candidate.bulk else {
        return Err(PanelError::NoVideoInterface);
    };
    let bulk = links.opener.open_bulk(video, VIDEO_INTERFACE, OPEN_TIMEOUT);
    let control = links.control(candidate, context);
    match &control {
        Err(PanelError::Stopped) => return Err(PanelError::Stopped),
        Ok((_, Some(size))) => note_size(&claims, *size),
        _ => {}
    }
    let edid = control.as_ref().map(|(_, size)| edid_of(kind, *size));
    if edid == Ok(Edid::Foreign) {
        return Ok(Opened::Foreign);
    }
    let bulk = bulk?;
    let (control, size) = control?;
    let taken = Taken {
        bulk,
        control,
        serial: siblings::serial(video).map(str::to_owned),
        claims,
    };
    Ok(match edid_of(kind, size) {
        Edid::Mine => Opened::Mine(taken),
        _ => Opened::Unknown(taken),
    })
}
