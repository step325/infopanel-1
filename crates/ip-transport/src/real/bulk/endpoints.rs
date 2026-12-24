//! The endpoints of `nusb` as [`Pipe`]s, and what the descriptors say of them.

use std::time::Duration;

use nusb::descriptors::TransferType as Kind;
use nusb::transfer::{Buffer, BulkOrInterrupt, Completion, EndpointDirection, TransferError};
use nusb::{Endpoint, MaybeFuture};

use super::usb_error;
use crate::pipe::{Fault, Finished, Pipe};
use crate::{
    Endpoint as Address, EndpointInfo, InEndpoint, OutEndpoint, TransferType, TransportError,
};

/// A [`Pipe`] of an open endpoint.
pub(super) trait Endpointed: Pipe + Send {
    fn halt_cleared(&mut self) -> Result<(), TransportError>;
    /// Whether a transfer given up has still not come back.
    fn is_busy(&self) -> bool;
}

fn fault(error: TransferError) -> Fault {
    match error {
        TransferError::Cancelled => Fault::Cancelled,
        TransferError::Stall => Fault::Stall,
        TransferError::Disconnected => Fault::Disconnected,
        other => Fault::Other(other.to_string()),
    }
}

fn finished(completion: Completion, incoming: bool) -> Finished {
    let actual = completion.actual_len;
    let received = completion.buffer.get(..actual).filter(|_| incoming);
    Finished {
        data: received.map(<[u8]>::to_vec).unwrap_or_default(),
        status: completion.status.map_err(fault),
        actual,
    }
}

impl<E: BulkOrInterrupt, D: EndpointDirection> Pipe for Endpoint<E, D> {
    fn max_packet_size(&self) -> usize {
        Endpoint::max_packet_size(self)
    }

    fn submit_out(&mut self, data: &[u8]) {
        self.submit(data.to_vec().into());
    }

    fn submit_in(&mut self, length: usize) {
        self.submit(Buffer::new(length));
    }

    fn wait(&mut self, timeout: Duration) -> Option<Finished> {
        let incoming = self.endpoint_address() & 0x80 != 0;
        let completion = self.wait_next_complete(timeout);
        completion.map(|completion| finished(completion, incoming))
    }

    fn cancel(&mut self) {
        self.cancel_all();
    }
}

impl<E, D> Endpointed for Endpoint<E, D>
where
    E: BulkOrInterrupt + Send,
    D: EndpointDirection + Send,
{
    fn halt_cleared(&mut self) -> Result<(), TransportError> {
        self.clear_halt().wait().map_err(usb_error)
    }

    fn is_busy(&self) -> bool {
        self.pending() > 0
    }
}

fn info(interface: u8, descriptor: &nusb::descriptors::EndpointDescriptor<'_>) -> EndpointInfo {
    let address = descriptor.address();
    EndpointInfo {
        endpoint: match address & 0x80 {
            0 => Address::Out(OutEndpoint::new(address)),
            _ => Address::In(InEndpoint::new(address)),
        },
        interface,
        transfer: match descriptor.transfer_type() {
            Kind::Control => TransferType::Control,
            Kind::Isochronous => TransferType::Isochronous,
            Kind::Bulk => TransferType::Bulk,
            Kind::Interrupt => TransferType::Interrupt,
        },
        max_packet_size: u16::try_from(descriptor.max_packet_size()).unwrap_or(u16::MAX),
    }
}

/// Every endpoint of the active configuration, in descriptor order.
pub(super) fn listed(device: &nusb::Device) -> Vec<EndpointInfo> {
    let Ok(configuration) = device.active_configuration() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for interface in configuration.interfaces() {
        let Some(setting) = interface.alt_settings().next() else {
            continue;
        };
        let number = setting.interface_number();
        found.extend(setting.endpoints().map(|endpoint| info(number, &endpoint)));
    }
    found
}

/// Opens one endpoint of the claimed interface.
pub(super) fn open<D: EndpointDirection + Send + 'static>(
    interface: &nusb::Interface,
    known: &[EndpointInfo],
    address: u8,
) -> Result<Box<dyn Endpointed>, TransportError> {
    let same = |e: &&EndpointInfo| match e.endpoint {
        Address::Out(out) => out.address() == address,
        Address::In(incoming) => incoming.address() == address,
    };
    let found = known.iter().find(same);
    let found = found.ok_or(TransportError::InvalidRequest("no such endpoint"))?;
    if found.interface != interface.interface_number() {
        let reason = "endpoint of an interface not claimed";
        return Err(TransportError::InvalidRequest(reason));
    }
    match found.transfer {
        TransferType::Bulk => {
            let opened = interface.endpoint::<nusb::transfer::Bulk, D>(address);
            Ok(Box::new(opened.map_err(usb_error)?))
        }
        TransferType::Interrupt => {
            let opened = interface.endpoint::<nusb::transfer::Interrupt, D>(address);
            Ok(Box::new(opened.map_err(usb_error)?))
        }
        _ => Err(TransportError::InvalidRequest("not a bulk endpoint")),
    }
}
