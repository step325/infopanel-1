//! What a server takes besides the settings the user writes.

use crate::Limits;

/// The options of [`crate::Server::start_with_options`].
#[derive(Debug, Clone, Default)]
pub struct ServerOptions {
    /// Bounds on the clients.
    pub limits: Limits,
    /// Names, without a port, that a request may give in `Host` besides an IP address
    /// and `localhost`: a name of one's own, or that of a proxy. Compared without
    /// regard to case or to a final dot, with no wildcards.
    pub allowed_hosts: Vec<String>,
}
