//! Errors of the drivers and of their lifecycle.

use ip_frame::{FrameError, JpegError};
use ip_transport::TransportError;

/// Why a panel could not be driven.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PanelError {
    /// No connected device is the configured panel.
    #[error("panel not found")]
    NotFound,
    /// The panel is there, but its video interface is not among the devices:
    /// the driver of that interface may be missing.
    #[error("video interface of the panel not found: its driver may be missing")]
    NoVideoInterface,
    /// Several bridges could be the panel and nothing listed tells them apart:
    /// none is opened on a guess.
    #[error("several panels could be this one and cannot be told apart")]
    Ambiguous,
    /// The panel is there, but another session of the application holds it.
    #[error("panel in use by another session")]
    Busy,
    /// The bridge saved is behind a panel of the other family, which this
    /// driver never drives.
    #[error("the panel is of the other family: choose it again from the list")]
    OtherFamily,
    /// The transport failed.
    #[error("transport: {0}")]
    Transport(#[from] TransportError),
    /// The frame cannot be sent as it is.
    #[error("frame: {0}")]
    Frame(#[from] FrameError),
    /// The picture could not be encoded, or does not fit the limit of the panel.
    #[error("JPEG: {0}")]
    Jpeg(#[from] JpegError),
    /// The panel answered with the wrong number of bytes.
    #[error("answer of {0} bytes")]
    Response(usize),
    /// The frame has the wrong pixel format or alpha type for this panel.
    #[error("frame pixel format not taken by this panel")]
    Format,
    /// A message cannot be built.
    #[error("invalid message: {0}")]
    Message(&'static str),
    /// The panel answered with something no model is known by, and the
    /// settings name none: nothing is sent to it blind. The text says what it
    /// answered, for the user to choose the model.
    #[error("unknown panel model ({0})")]
    UnknownModel(String),
    /// The panel did not introduce itself as expected.
    #[error("handshake failed: {0}")]
    Handshake(&'static str),
    /// The panel stopped confirming the pictures it was sent: the count is of
    /// those in a row.
    #[error("{0} pictures in a row not acknowledged")]
    Unacknowledged(u32),
    /// The renderer failed.
    #[error("drawing failed: {0}")]
    Draw(String),
    /// A message to the panel was cut short and it still waits for its end. The
    /// session is over: nothing more is written on it, and the next opening
    /// starts from scratch. The panel may have to be plugged in again.
    #[error("message cut short, {0} bytes still expected by the panel")]
    Unfinished(usize),
    /// A stop was requested while the panel was being opened.
    #[error("stopped")]
    Stopped,
}
