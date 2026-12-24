//! Serial ports. Every panel uses 8 data bits, no parity and one stop bit, so
//! only speed, control lines and flow control are settings. Dropping the
//! transport closes the port.

use crate::{Timeout, TransportError};

/// Settings of a serial port.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SerialSettings {
    /// Speed in baud.
    pub baud_rate: u32,
    /// State of DTR, set explicitly on opening.
    pub dtr: bool,
    /// State of RTS, set explicitly on opening.
    pub rts: bool,
    /// Whether RTS/CTS flow control is on, which then drives RTS.
    pub rts_cts: bool,
}

impl SerialSettings {
    /// A speed with both control lines off, as `System.IO.Ports` opens a port
    /// (Turing Rev A sets nothing else).
    #[must_use]
    pub const fn new(baud_rate: u32) -> Self {
        Self {
            baud_rate,
            dtr: false,
            rts: false,
            rts_cts: false,
        }
    }

    /// The same settings with RTS/CTS flow control, which only the waking of a
    /// sleeping 5" Turing uses (Linux port).
    #[must_use]
    pub const fn with_rts_cts(self) -> Self {
        Self {
            rts_cts: true,
            ..self
        }
    }

    /// The same settings with DTR and RTS on.
    #[must_use]
    pub const fn with_dtr_rts(self) -> Self {
        Self {
            dtr: true,
            rts: true,
            ..self
        }
    }
}

/// An open serial port. Its methods are named apart from those of the bulk
/// transport because one fake implements both.
pub trait SerialTransport: Send {
    /// Applies speed and control lines.
    fn configure(
        &mut self,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<(), TransportError>;

    /// Sends all of `data`, which is not empty, or fails.
    fn send(&mut self, data: &[u8], timeout: Timeout) -> Result<(), TransportError>;

    /// Waits for at least one byte and returns how many were put in `buffer`.
    fn receive(&mut self, buffer: &mut [u8], timeout: Timeout) -> Result<usize, TransportError>;

    /// Bytes already received and not yet read.
    fn bytes_available(&mut self, timeout: Timeout) -> Result<usize, TransportError>;

    /// Empties the input buffer.
    fn discard_input(&mut self, timeout: Timeout) -> Result<(), TransportError>;

    /// Empties the output buffer.
    fn discard_output(&mut self, timeout: Timeout) -> Result<(), TransportError>;
}
