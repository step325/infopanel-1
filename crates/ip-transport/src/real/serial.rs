//! Serial ports over `serialport`. A write may block past the deadline of the
//! port (on Linux the file is blocking), so every call runs on the thread of the
//! port, which has a deadline of its own.

use std::io::{ErrorKind, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serialport::{ClearBuffer, FlowControl, SerialPort};

use crate::deadline::{Guarded, send_all};
use crate::{DeviceInfo, SerialSettings, SerialTransport, Timeout, TransportError};

/// Bytes of one write of the system.
const PIECE: usize = 4096;
/// What the thread is given beyond the deadline of the port.
const MARGIN: u32 = 500;

type Port = Box<dyn SerialPort>;

struct Serial {
    port: Guarded<Port>,
}

fn port_error(error: serialport::Error) -> TransportError {
    match error.kind() {
        serialport::ErrorKind::Io(kind) => TransportError::from_io(&kind.into()),
        _ => TransportError::System(error.to_string()),
    }
}

/// Speed and control lines; 8 data bits, no parity and one stop bit are what a
/// port opens with.
fn apply(port: &mut Port, settings: &SerialSettings) -> Result<(), TransportError> {
    port.set_baud_rate(settings.baud_rate).map_err(port_error)?;
    let flow = match settings.rts_cts {
        true => FlowControl::Hardware,
        false => FlowControl::None,
    };
    port.set_flow_control(flow).map_err(port_error)?;
    port.write_data_terminal_ready(settings.dtr)
        .map_err(port_error)?;
    if !settings.rts_cts {
        port.write_request_to_send(settings.rts)
            .map_err(port_error)?;
    }
    Ok(())
}

pub(super) fn open(
    info: &DeviceInfo,
    settings: &SerialSettings,
) -> Result<Box<dyn SerialTransport>, TransportError> {
    let builder = serialport::new(&info.path, settings.baud_rate).dtr_on_open(settings.dtr);
    let mut port = builder.open().map_err(port_error)?;
    apply(&mut port, settings)?;
    Ok(Box::new(Serial {
        port: Guarded::new(port),
    }))
}

fn set_deadline(port: &mut Port, timeout: Timeout) -> Result<(), TransportError> {
    port.set_timeout(timeout.as_duration()).map_err(port_error)
}

/// One write of the system; zero when the deadline of the port passed.
fn write_piece(port: &mut Port, rest: &[u8], left: Timeout) -> Result<usize, TransportError> {
    set_deadline(port, left)?;
    match port.write(&rest[..rest.len().min(PIECE)]) {
        Ok(taken) => Ok(taken),
        Err(error) if error.kind() == ErrorKind::TimedOut => Ok(0),
        Err(error) => Err(TransportError::from_io(&error)),
    }
}

fn read_some(port: &mut Port, capacity: usize) -> Result<Vec<u8>, TransportError> {
    let mut data = vec![0; capacity];
    let length = port
        .read(&mut data)
        .map_err(|e| TransportError::from_io(&e))?;
    // Nothing from a port that was ready to be read: it hung up.
    if length == 0 {
        return Err(TransportError::Disconnected);
    }
    data.truncate(length);
    Ok(data)
}

fn outer(timeout: Timeout) -> Timeout {
    Timeout::from_millis(timeout.as_millis() + MARGIN)
}

impl SerialTransport for Serial {
    fn configure(
        &mut self,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let settings = *settings;
        self.port.run(timeout, move |port| apply(port, &settings))
    }

    fn send(&mut self, data: &[u8], timeout: Timeout) -> Result<(), TransportError> {
        if data.is_empty() {
            return Err(TransportError::InvalidRequest("empty serial write"));
        }
        let data = data.to_vec();
        let taken = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&taken);
        let outcome = self.port.run(outer(timeout), move |port| {
            send_all(&data, timeout, |rest, left| {
                let n = write_piece(port, rest, left)?;
                counted.fetch_add(n, Ordering::Relaxed);
                Ok(n)
            })
        });
        // A write that never returned: what had left before it.
        outcome.map_err(|error| match error {
            TransportError::Timeout { transferred } => TransportError::Timeout {
                transferred: transferred.max(taken.load(Ordering::Relaxed)),
            },
            other => other,
        })
    }

    fn receive(&mut self, buffer: &mut [u8], timeout: Timeout) -> Result<usize, TransportError> {
        if buffer.is_empty() {
            return Err(TransportError::InvalidRequest("empty read buffer"));
        }
        let capacity = buffer.len();
        let data = self.port.run(outer(timeout), move |port| {
            set_deadline(port, timeout)?;
            read_some(port, capacity)
        })?;
        buffer[..data.len()].copy_from_slice(&data);
        Ok(data.len())
    }

    fn bytes_available(&mut self, timeout: Timeout) -> Result<usize, TransportError> {
        self.port.run(timeout, |port| {
            let waiting = port.bytes_to_read().map_err(port_error)?;
            Ok(waiting as usize)
        })
    }

    fn discard_input(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        self.port.run(timeout, |port| {
            port.clear(ClearBuffer::Input).map_err(port_error)
        })
    }

    fn discard_output(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        self.port.run(timeout, |port| {
            port.clear(ClearBuffer::Output).map_err(port_error)
        })
    }
}
