//! Transports of the USB panels: bulk, HID, serial and SCSI pass-through, the
//! identity of the devices and the clock of the drivers.
//!
//! The drivers only see these traits, never a USB or serial library, and take a
//! [`Timeout`] to every operation. [`FakeDevice`], [`FakeEnumerator`] and
//! [`FakeClock`] stand in for the hardware in the tests.

mod bulk;
mod clock;
mod device;
mod endpoint;
mod error;
mod fake;
mod hid;
mod scsi;
mod serial;
mod timeout;

pub use bulk::{BulkRead, BulkTransport, BulkWrite};
pub use clock::{Clock, WallTime};
pub use device::{DeviceEnumerator, DeviceInfo, ReportLengths, TransportKind, UsbId};
pub use endpoint::{ControlKind, ControlRequest, Endpoint, InEndpoint, OutEndpoint, Recipient};
pub use error::TransportError;
pub use fake::{FakeClock, FakeDevice, FakeEnumerator, Operation, Record};
pub use hid::{HidTransport, InputReport, ReportId};
pub use scsi::{ScsiData, ScsiDescriptor, ScsiTransport};
pub use serial::{SerialSettings, SerialTransport};
pub use timeout::Timeout;
