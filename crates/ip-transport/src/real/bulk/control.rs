//! Control transfers on a claimed interface.

use nusb::transfer::{ControlIn, ControlOut, ControlType, Recipient, TransferError};
use nusb::{Interface, MaybeFuture};

use crate::{ControlKind, ControlRequest, Recipient as To, Timeout, TransportError};

fn control_type(kind: ControlKind) -> ControlType {
    match kind {
        ControlKind::Standard => ControlType::Standard,
        ControlKind::Class => ControlType::Class,
        ControlKind::Vendor => ControlType::Vendor,
    }
}

fn recipient(to: To) -> Recipient {
    match to {
        To::Device => Recipient::Device,
        To::Interface => Recipient::Interface,
        To::Endpoint => Recipient::Endpoint,
        To::Other => Recipient::Other,
    }
}

fn failure(error: TransferError) -> TransportError {
    match error {
        TransferError::Cancelled => TransportError::Timeout { transferred: 0 },
        TransferError::Stall => TransportError::Stalled,
        TransferError::Disconnected => TransportError::Disconnected,
        other => TransportError::System(other.to_string()),
    }
}

/// A control transfer from the device of at most `length` bytes.
pub(super) fn input(
    interface: &Interface,
    request: ControlRequest,
    length: u16,
    timeout: Timeout,
) -> Result<Vec<u8>, TransportError> {
    let setup = ControlIn {
        control_type: control_type(request.kind),
        recipient: recipient(request.recipient),
        request: request.request,
        value: request.value,
        index: request.index,
        length,
    };
    let transfer = interface.control_in(setup, timeout.as_duration());
    transfer.wait().map_err(failure)
}

/// A control transfer to the device.
pub(super) fn output(
    interface: &Interface,
    request: ControlRequest,
    data: &[u8],
    timeout: Timeout,
) -> Result<(), TransportError> {
    let setup = ControlOut {
        control_type: control_type(request.kind),
        recipient: recipient(request.recipient),
        request: request.request,
        value: request.value,
        index: request.index,
        data,
    };
    let transfer = interface.control_out(setup, timeout.as_duration());
    transfer.wait().map_err(failure)
}
