use std::io;

use ip_frame::PixelFormat;
use ip_platform::PlatformError;
use thiserror::Error;

/// Why an overlay window could not do what was asked.
#[derive(Debug, Error)]
pub enum OverlayError {
    /// Not written for this system yet.
    #[error("overlay windows are not supported on this system")]
    Unsupported,
    /// The system refused an operation.
    #[error("cannot {action}: {source}")]
    System {
        /// What was being done.
        action: &'static str,
        /// What the system said.
        source: io::Error,
    },
    /// The monitors cannot be listed.
    #[error(transparent)]
    Platform(#[from] PlatformError),
    /// A window shows 8 bit frames with four channels only.
    #[error("a window cannot show a frame of format {0:?}")]
    Format(PixelFormat),
    /// The buffer of the window is not the size of the window.
    #[error("the window buffer has {actual} bytes instead of {expected}")]
    Buffer {
        /// Bytes of a buffer of the size of the window.
        expected: usize,
        /// Bytes given.
        actual: usize,
    },
    /// The window thread is gone or did not answer in time.
    #[error("the window thread {0}")]
    Thread(&'static str),
}
