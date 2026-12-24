//! The devices of the computer as the panels see them.

use std::fmt::Debug;

use ip_sensors::pawnio;
use ip_transport::{DeviceEnumerator, DeviceOpener, SystemEnumerator, SystemOpener};

/// Where the panels are listed and opened; the tests give fakes.
pub trait Hardware: Debug + Send + Sync {
    /// A new list of the devices.
    fn enumerator(&self) -> Box<dyn DeviceEnumerator>;

    /// A new way to open them.
    fn opener(&self) -> Box<dyn DeviceOpener>;

    /// Whether a panel can have the wrong driver here, which is so on Windows.
    fn judges_drivers(&self) -> bool;

    /// The driver LibreHardwareMonitor reads through; `None` where there is none to
    /// have.
    fn pawnio(&self) -> Option<pawnio::Status> {
        #[cfg(windows)]
        {
            Some(pawnio::detect())
        }
        #[cfg(not(windows))]
        {
            None
        }
    }
}

/// The devices of this computer.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemHardware;

impl Hardware for SystemHardware {
    fn enumerator(&self) -> Box<dyn DeviceEnumerator> {
        Box::new(SystemEnumerator)
    }

    fn opener(&self) -> Box<dyn DeviceOpener> {
        Box::new(SystemOpener)
    }

    fn judges_drivers(&self) -> bool {
        cfg!(windows)
    }
}
