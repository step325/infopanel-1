//! Transports of the USB panels: bulk, HID, serial and SCSI pass-through, the
//! identity of the devices, their opening and the clock of the drivers.
//!
//! The drivers only see these traits, never a USB or serial library, and take a
//! [`Timeout`] to every operation. `SystemEnumerator` and `SystemOpener`, behind
//! the features `bulk`, `hid`, `serial` and `scsi`, are the real ones. [`FakeDevice`], [`FakeEnumerator`],
//! [`FakeOpener`] and [`FakeClock`] stand in for the hardware in the tests.

mod bulk;
mod clock;
pub mod deadline;
mod device;
mod endpoint;
mod error;
mod fake;
pub mod fault;
mod hid;
mod opener;
pub mod pipe;
#[cfg(any(
    feature = "bulk",
    feature = "hid",
    feature = "serial",
    feature = "scsi"
))]
mod real;
mod scsi;
mod serial;
mod stop;
pub mod system;
mod timeout;
pub mod wire;

pub use bulk::{BulkRead, BulkTransport, BulkWrite};
pub use clock::{Clock, WallTime};
pub use device::{DeviceEnumerator, DeviceInfo, ReportLengths, TransportKind, UsbId};
pub use endpoint::{
    ControlKind, ControlRequest, Endpoint, EndpointInfo, InEndpoint, OutEndpoint, Recipient,
    TransferType,
};
pub use error::TransportError;
pub use fake::{FakeClock, FakeDevice, FakeEnumerator, FakeOpener, Opening, Operation, Record};
pub use hid::{HidTransport, InputReport, ReportId};
pub use opener::DeviceOpener;
#[cfg(any(
    feature = "bulk",
    feature = "hid",
    feature = "serial",
    feature = "scsi"
))]
pub use real::{SystemEnumerator, SystemOpener};
pub use scsi::{ScsiData, ScsiDescriptor, ScsiTransport};
pub use serial::{SerialSettings, SerialTransport};
pub use stop::StopSignal;
pub use timeout::Timeout;
