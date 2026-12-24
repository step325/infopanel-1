//! A claimed interface as a [`BulkTransport`].

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::thread;
use std::time::Instant;

use nusb::transfer::{In, Out};

use super::control;
use super::endpoints::{self, Endpointed};
use super::halt::clear;
use crate::pipe::{InQueue, send};
use crate::{
    BulkRead, BulkTransport, BulkWrite, ControlRequest, Endpoint, EndpointInfo, InEndpoint,
    OutEndpoint, Timeout, TransportError,
};

type Reader = (Box<dyn Endpointed>, InQueue);

pub(super) struct Usb {
    device: nusb::Device,
    interface: nusb::Interface,
    outs: HashMap<u8, Box<dyn Endpointed>>,
    ins: HashMap<u8, Reader>,
    /// A call past its deadline is still under way: nothing else is sent.
    lost: bool,
}

/// An endpoint with a transfer that never came back is given up.
fn usable(pipe: &dyn Endpointed) -> Result<(), TransportError> {
    match pipe.is_busy() {
        true => Err(TransportError::Disconnected),
        false => Ok(()),
    }
}

impl Usb {
    pub fn new(device: nusb::Device, interface: nusb::Interface) -> Self {
        Self {
            device,
            interface,
            outs: HashMap::new(),
            ins: HashMap::new(),
            lost: false,
        }
    }

    fn alive(&self) -> Result<(), TransportError> {
        match self.lost {
            true => Err(TransportError::Disconnected),
            false => Ok(()),
        }
    }

    fn writer(&mut self, endpoint: OutEndpoint) -> Result<&mut dyn Endpointed, TransportError> {
        self.alive()?;
        let known = endpoints::listed(&self.device);
        let pipe = match self.outs.entry(endpoint.address()) {
            Entry::Occupied(open) => open.into_mut(),
            Entry::Vacant(free) => {
                let opened = endpoints::open::<Out>(&self.interface, &known, endpoint.address());
                free.insert(opened?)
            }
        };
        usable(pipe.as_ref())?;
        Ok(pipe.as_mut())
    }

    fn reader(&mut self, endpoint: InEndpoint) -> Result<&mut Reader, TransportError> {
        self.alive()?;
        let known = endpoints::listed(&self.device);
        let reader = match self.ins.entry(endpoint.address()) {
            Entry::Occupied(open) => open.into_mut(),
            Entry::Vacant(free) => {
                let opened = endpoints::open::<In>(&self.interface, &known, endpoint.address());
                free.insert((opened?, InQueue::default()))
            }
        };
        usable(reader.0.as_ref())?;
        Ok(reader)
    }

    /// Both ends of an exchange, already opened.
    fn both(
        &mut self,
        out: OutEndpoint,
        incoming: InEndpoint,
    ) -> Result<(&mut Box<dyn Endpointed>, &mut Reader), TransportError> {
        self.writer(out)?;
        self.reader(incoming)?;
        let out = self.outs.get_mut(&out.address());
        let incoming = self.ins.get_mut(&incoming.address());
        out.zip(incoming).ok_or(TransportError::Disconnected)
    }
}

impl BulkTransport for Usb {
    fn endpoints(&self) -> Vec<EndpointInfo> {
        endpoints::listed(&self.device)
    }

    fn write(
        &mut self,
        endpoint: OutEndpoint,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        if data.is_empty() {
            let reason = "empty bulk write, use write_zlp";
            return Err(TransportError::InvalidRequest(reason));
        }
        send(self.writer(endpoint)?, data, timeout)
    }

    fn write_zlp(&mut self, endpoint: OutEndpoint, timeout: Timeout) -> Result<(), TransportError> {
        send(self.writer(endpoint)?, &[], timeout)
    }

    fn read(
        &mut self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        if buffer.is_empty() {
            return Err(TransportError::InvalidRequest("empty read buffer"));
        }
        let (pipe, queue) = self.reader(endpoint)?;
        queue.read(pipe.as_mut(), buffer, timeout)
    }

    fn control_in(
        &mut self,
        request: ControlRequest,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        self.alive()?;
        let length = u16::try_from(buffer.len()).unwrap_or(u16::MAX);
        let data = control::input(&self.interface, request, length, timeout)?;
        let length = data.len().min(buffer.len());
        buffer[..length].copy_from_slice(&data[..length]);
        Ok(length)
    }

    fn control_out(
        &mut self,
        request: ControlRequest,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        self.alive()?;
        control::output(&self.interface, request, data, timeout)
    }

    fn clear_halt(&mut self, endpoint: Endpoint, timeout: Timeout) -> Result<(), TransportError> {
        match endpoint {
            Endpoint::Out(out) => {
                self.writer(out)?;
                let (lost, address) = (&mut self.lost, out.address());
                clear(&mut self.outs, address, lost, timeout, |pipe| {
                    pipe.halt_cleared()
                })
            }
            Endpoint::In(incoming) => {
                self.reader(incoming)?;
                let (lost, address) = (&mut self.lost, incoming.address());
                clear(&mut self.ins, address, lost, timeout, |(pipe, queue)| {
                    queue.clear();
                    pipe.halt_cleared()
                })
            }
        }
    }

    fn write_with_pending_read(
        &mut self,
        write: BulkWrite<'_>,
        read: BulkRead<'_>,
    ) -> Result<Result<usize, TransportError>, TransportError> {
        if read.buffer.is_empty() || write.data.is_empty() {
            return Err(TransportError::InvalidRequest("empty buffer"));
        }
        let (out, (pipe, queue)) = self.both(write.endpoint, read.endpoint)?;
        let posted = queue.post(pipe.as_mut(), read.buffer.len());
        let started = Instant::now();
        thread::sleep(read.lead);
        if let Err(error) = send(out.as_mut(), write.data, write.timeout) {
            queue.abandon(pipe.as_mut(), posted);
            return Err(error);
        }
        // The deadline runs from the posting.
        let left = read.timeout.as_duration().saturating_sub(started.elapsed());
        let left = Timeout::from_millis(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
        Ok(queue.finish(pipe.as_mut(), posted, read.buffer, left))
    }
}
