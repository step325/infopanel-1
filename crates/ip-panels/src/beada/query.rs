//! `GetPanelInfo` on an open interface, with the startup drain of the Linux
//! port (`BeadaPanelHelper.QueryPanelInfo`). The Windows program writes and
//! reads once; the drain only reads, so the panel receives the same bytes.

use ip_transport::{BulkTransport, InEndpoint, Timeout, TransportError};

use super::{
    BeadaPanelInfo, PUSH_IN, STATUS_IN, STATUS_OUT, StatusLinkKind, parse_panel_info, status_link,
};
use crate::PanelError;

const PACKET: usize = 512;
const DRAIN_READS: usize = 4;
const DRAIN_TIMEOUT: Timeout = Timeout::from_millis(50);
const PUSH_TIMEOUT: Timeout = Timeout::from_millis(500);

/// One packet, padded with zeros; none if nothing came.
fn read_packet(
    bulk: &mut dyn BulkTransport,
    endpoint: InEndpoint,
    timeout: Timeout,
) -> Result<Option<[u8; PACKET]>, TransportError> {
    let mut packet = [0; PACKET];
    match bulk.read(endpoint, &mut packet, timeout) {
        Ok(0) => Ok(None),
        Ok(_) => Ok(Some(packet)),
        Err(TransportError::Disconnected) => Err(TransportError::Disconnected),
        Err(_) => Ok(None),
    }
}

/// Empties what the panel has queued, which would otherwise keep it from taking
/// commands, and returns the first description found in it.
fn drain(
    bulk: &mut dyn BulkTransport,
    endpoint: InEndpoint,
) -> Result<Option<BeadaPanelInfo>, TransportError> {
    let mut found = None;
    for _ in 0..DRAIN_READS {
        let Some(packet) = read_packet(bulk, endpoint, DRAIN_TIMEOUT)? else {
            break;
        };
        found = found.or_else(|| parse_panel_info(&packet));
    }
    Ok(found)
}

/// Asks the panel who it is, with `timeout` for the question and the answer. A
/// description that was already queued serves when no better one comes.
pub(super) fn query(
    bulk: &mut dyn BulkTransport,
    timeout: Timeout,
) -> Result<Option<BeadaPanelInfo>, PanelError> {
    let queued = match drain(bulk, STATUS_IN)? {
        Some(info) => Some(info),
        None => drain(bulk, PUSH_IN)?,
    };
    let question = status_link(StatusLinkKind::GetPanelInfo, &[])?;
    match bulk.write(STATUS_OUT, &question, timeout) {
        Ok(()) => {}
        Err(TransportError::Disconnected) => return Err(TransportError::Disconnected.into()),
        Err(_) => return Ok(queued),
    }
    let mut reply = read_packet(bulk, STATUS_IN, timeout)?;
    if reply.is_none() {
        reply = read_packet(bulk, PUSH_IN, PUSH_TIMEOUT)?;
    }
    let answered = reply.and_then(|packet| parse_panel_info(&packet));
    Ok(answered.or(queued))
}
