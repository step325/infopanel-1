//! The opening of a ChiZhu panel: endpoints, init and answer (`TDT:620-849`).

use std::time::Duration;

use ip_transport::{BulkTransport, Endpoint, InEndpoint, OutEndpoint, Timeout, TransportError};

use super::channel::Channel;
use super::chizhu::{identify, is_booting};
use super::opened::{Opened, Shape, pause, settle};
use super::{CHIZHU_USB_ID, Identity, ThermalrightConfig, ThermalrightLinks, ThermalrightModel};
use crate::message::send_message;
use crate::{PanelError, RunContext};

pub(super) const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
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
fn introduce(
    bulk: &mut dyn BulkTransport,
    (out, into): (OutEndpoint, InEndpoint),
    saved: Option<&'static ThermalrightModel>,
    context: RunContext<'_>,
) -> Result<Identity, PanelError> {
    let init = super::chizhu_init();
    let mut reply = [0; ANSWER];
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            pause(BOOT_WAIT, context)?;
        }
        send_message(&[&init], TIMEOUT, context, |data, timeout| {
            bulk.write(out, data, timeout)
        })?;
        // As the C#, which goes on with the saved model on any error.
        let length = match bulk.read(into, &mut reply, TIMEOUT) {
            Ok(length) => length,
            Err(TransportError::Disconnected) => {
                return Err(TransportError::Disconnected.into());
            }
            Err(_) => 0,
        };
        let heard = (length > 0).then(|| &reply[..length]);
        if !heard.is_some_and(is_booting) {
            return identify(heard, saved);
        }
    }
    Err(PanelError::Handshake("the panel is still booting"))
}

pub(super) fn open(
    links: &mut ThermalrightLinks,
    config: &ThermalrightConfig,
    reached: &mut bool,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let (device, claim) = links.bulk(CHIZHU_USB_ID, &config.device_id)?;
    // Interface 0: the opener selects configuration 1 only if it must.
    let mut bulk = links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?;
    *reached = true;
    let (out, into) = endpoints(bulk.as_ref());
    let identity = introduce(bulk.as_mut(), (out, into), config.model, context)?;
    settle(context)?;
    Ok(Opened {
        shape: Shape::of(identity.model),
        channel: Channel::ChiZhu { bulk, out },
        identity,
        claim,
    })
}
