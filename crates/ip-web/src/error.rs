//! Why the server could not start, in words meant for the user.

use std::io;
use std::net::SocketAddr;

/// Why [`crate::Server::start`] failed. The original only wrote it in its log and left
/// the switch on; here it is returned, for the interface to show.
#[derive(Debug, thiserror::Error)]
pub enum WebError {
    /// The address of the settings is not an IP address.
    #[error("\"{0}\" is not an IP address")]
    InvalidAddress(String),
    /// The port of the settings is out of range.
    #[error("{0} is not a TCP port")]
    InvalidPort(i32),
    /// Another program listens there.
    #[error("{0} is already in use by another program")]
    PortInUse(SocketAddr),
    /// The system does not let this program listen there.
    #[error("not allowed to listen on {0}: choose another port")]
    PermissionDenied(SocketAddr),
    /// The address belonged to a network that is not there any more.
    #[error("{0} is not an address of this computer")]
    AddressNotAvailable(SocketAddr),
    /// Any other refusal of the system.
    #[error("cannot listen on {address}: {source}")]
    Listen {
        /// Where it was asked to listen.
        address: SocketAddr,
        /// What the system said.
        source: io::Error,
    },
    /// The thread of the server could not be started.
    #[error("cannot start the web server: {0}")]
    Thread(#[source] io::Error),
}
