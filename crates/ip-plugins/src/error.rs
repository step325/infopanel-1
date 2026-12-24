//! What can go wrong on the connection with a plugin host.

use std::io;

/// Result of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// A failure of the connection or of one call.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Reading or writing the pipe failed.
    #[error("pipe error: {0}")]
    Io(#[from] io::Error),
    /// The stream is not made of framed messages any more.
    #[error("broken message framing: {0}")]
    Framing(&'static str),
    /// A message declares more bytes than [`crate::framing::MAX_MESSAGE`].
    #[error("message of {0} bytes is over the limit")]
    TooLarge(usize),
    /// One message or one answer is not what the protocol says.
    #[error("message that cannot be decoded: {0}")]
    Decode(#[from] serde_json::Error),
    /// The host answered a call with an error.
    #[error("the plugin host answered with error {code}: {message}")]
    Remote {
        /// JSON-RPC code: -32000 for an exception, -32601 for an unknown method.
        code: i64,
        /// Text of the error, in the language of the host's process.
        message: String,
    },
    /// No answer in the time given.
    #[error("no answer from the plugin host in time")]
    Timeout,
    /// The pipe is closed.
    #[error("the connection with the plugin host is closed")]
    Closed,
}

impl Error {
    /// Whether the connection is unusable after this error.
    pub fn is_fatal(&self) -> bool {
        match self {
            Self::Io(_) | Self::Framing(_) | Self::TooLarge(_) | Self::Closed => true,
            Self::Decode(_) | Self::Remote { .. } | Self::Timeout => false,
        }
    }
}
