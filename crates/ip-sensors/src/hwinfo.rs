//! Pure reader of the HWiNFO shared memory (`Global\HWiNFO_SENS_SM2`).
//!
//! [`Monitor`] opens each memory of a [`MemorySource`], takes [`Header::SIZE`] bytes, asks
//! [`Header::required_len`] how much to copy, and parses the copy. A copy during which the
//! header changed is thrown away; a write that leaves the header alone is not noticed, as
//! in C#. [`HwInfoService`] runs the monitor on its own thread. On Windows the source is
//! `WindowsSource`; elsewhere there is [`FakeSource`].
//!
//! Nothing of the layout is remembered between calls: groups are read every time, so memory
//! that was still empty, or a group added later, is seen at the next parse.

mod codepage;
mod connection;
mod copy;
mod demo;
mod diagnose;
mod entries;
mod error;
mod fake;
mod header;
mod kind;
mod layout;
mod monitor;
mod named;
mod pattern;
mod sample;
mod scrub;
mod service;
mod source;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

pub use codepage::CodePage;
pub use connection::{Connection, GroupName, HwInfoStatus};
pub use diagnose::{SampleReport, Uncleaned, save_sample};
pub use error::{LayoutError, ReadError, Region};
pub use fake::{FakeMemory, FakeSource};
pub use header::Header;
pub use kind::HwInfoKind;
pub use layout::{Layout, ReadingBlock, SensorBlock, parse};
pub use monitor::{MAX_BAD_ROUNDS, Monitor, POLL_INTERVAL, PROBE_EVERY, RETRY_DELAY};
pub use sample::{Sample, SampleError};
pub use service::{HwInfoService, Pause, STOP_LIMIT, ServiceError, run};
pub use source::{Memory, MemorySource, OpenError};
#[cfg(windows)]
pub use windows::{WindowsMemory, WindowsSource};
