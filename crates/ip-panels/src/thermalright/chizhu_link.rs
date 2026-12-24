//! The opening of a ChiZhu panel: endpoints, init and answer (`TDT:620-849`).

use std::time::Duration;

use ip_transport::{BulkTransport, Endpoint, InEndpoint, OutEndpoint, Timeout, TransportError};

use super::channel::send_message;
use super::chizhu::{identify, is_booting};
use super::{Identity, ThermalrightModel, chizhu_init};
use crate::{PanelError, RunContext};

const TIMEOUT: Timeout = Timeout::from_millis(5000);
const ATTEMPTS: u32 = 5;
const BOOT_WAIT: Duration = Duration::from_millis(3000);
const ANSWER: usize = 1024;

/// The first endpoint of each direction, or those of the C# when none is listed.
pub(super) fn endpoints(bulk: &dyn BulkTransport) -> (OutEndpoint, InEndpoint) {
    let (mut out, mut into) = (None, None);
    for info in bulk.endpoints() {
        match info.endpoint {
            Endpoint::Out(endpoint) => out = out.or(Some(endpoint)),
            Endpoint::In(endpoint) => into = into.or(Some(endpoint)),
        }
    }
    let out = out.unwrap_or(OutEndpoint::new(0x01));
    (out, into.unwrap_or(InEndpoint::new(0x81)))
}

/// Sends the init until the panel has booted, five times at most. The C# then
/// sends pictures to a panel still booting; this leaves it for the next opening.
pub(super) fn introduce(
    bulk: &mut dyn BulkTransport,
    (out, into): (OutEndpoint, InEndpoint),
    saved: Option<&'static ThermalrightModel>,
    context: RunContext<'_>,
) -> Result<Identity, PanelError> {
    let init = chizhu_init();
    let mut reply = [0; ANSWER];
    for attempt in 0..ATTEMPTS {
        if attempt > 0 && !context.wait(BOOT_WAIT) {
            return Err(PanelError::Stopped);
        }
        send_message(&[&init], TIMEOUT, context, |data, timeout| {
            bulk.write(out, data, timeout)
        })?;
        let length = match bulk.read(into, &mut reply, TIMEOUT) {
            Ok(length) => length,
            Err(TransportError::Timeout { .. }) => 0,
            Err(error) => return Err(error.into()),
        };
        let heard = (length > 0).then(|| &reply[..length]);
        if !heard.is_some_and(is_booting) {
            return identify(heard, saved);
        }
    }
    Err(PanelError::Handshake("the panel is still booting"))
}
