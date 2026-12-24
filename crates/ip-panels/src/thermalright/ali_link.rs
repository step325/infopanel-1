//! An open ALi panel: init, pictures and acknowledgements.

use std::time::Duration;

use ip_transport::{
    BulkRead, BulkTransport, BulkWrite, InEndpoint, OutEndpoint, Timeout, TransportError,
};

use super::ali::identify;
use super::channel::Channel;
use super::chizhu_link::{OPEN_TIMEOUT, endpoints};
use super::opened::{Opened, Shape, settle};
use super::{
    ALI_USB_ID, ThermalrightConfig, ThermalrightLinks, ThermalrightModel, ali_init, ali_message,
};
use crate::message::{failed_write, send_message};
use crate::{PanelError, RunContext};

const INIT_WRITE: Timeout = Timeout::from_millis(5000);
const INIT_READ: Timeout = Timeout::from_millis(10_000);
/// The read of the answer is posted this long before the init.
const LEAD: Duration = Duration::from_millis(50);
const PICTURE: Timeout = Timeout::from_millis(100);
const ANSWER: usize = 1024;
const ACKNOWLEDGEMENT: usize = 16;

pub(super) struct AliLink {
    bulk: Box<dyn BulkTransport>,
    out: OutEndpoint,
    into: InEndpoint,
}

impl AliLink {
    fn introduce(&mut self) -> Result<Option<Vec<u8>>, PanelError> {
        let init = ali_init();
        let mut buffer = vec![0; ANSWER];
        let write = BulkWrite {
            endpoint: self.out,
            data: &init,
            timeout: INIT_WRITE,
        };
        let read = BulkRead {
            endpoint: self.into,
            buffer: &mut buffer,
            timeout: INIT_READ,
            lead: LEAD,
        };
        let read = self.bulk.write_with_pending_read(write, read);
        match read.map_err(|error| failed_write(error, 0, init.len()))? {
            Ok(0) => Ok(None),
            Ok(length) => Ok(Some(buffer[..length.min(ANSWER)].to_vec())),
            Err(TransportError::Disconnected) => Err(TransportError::Disconnected.into()),
            Err(_) => Ok(None),
        }
    }

    /// One missed acknowledgement ends the session (`TDT:1583-1586`).
    pub(super) fn send(&mut self, data: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        let message = ali_message(data);
        send_message(&[&message], PICTURE, context, |data, timeout| {
            self.bulk.write(self.out, data, timeout)
        })?;
        let mut buffer = [0; ACKNOWLEDGEMENT];
        self.bulk.read(self.into, &mut buffer, PICTURE)?;
        Ok(())
    }
}

pub(super) fn open(
    links: &mut ThermalrightLinks,
    config: &ThermalrightConfig,
    saved: &'static ThermalrightModel,
    reached: &mut bool,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let (device, claim) = links.bulk(ALI_USB_ID, &config.device_id)?;
    let bulk = links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?;
    *reached = true;
    let (out, into) = endpoints(bulk.as_ref());
    let mut link = AliLink { bulk, out, into };
    let reply = link.introduce()?;
    let identity = identify(reply.as_deref(), saved);
    settle(context)?;
    Ok(Opened {
        shape: Shape::of(identity.model),
        channel: Channel::Ali(link),
        identity,
        claim,
    })
}
