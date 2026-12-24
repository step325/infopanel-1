//! From the settings to a listening socket.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};

use ip_model::WebServerSettings;

use crate::WebError;

/// Only an IP address, or `localhost`: the original hands any other name to Kestrel,
/// which then listens on every interface.
fn ip_address(text: &str) -> Result<IpAddr, WebError> {
    if text.eq_ignore_ascii_case("localhost") {
        return Ok(IpAddr::V4(Ipv4Addr::LOCALHOST));
    }
    text.parse()
        .map_err(|_| WebError::InvalidAddress(text.to_owned()))
}

/// Binds before anything else, so that a failure reaches whoever asked to start. The
/// socket does not block: stopping must not depend on a connection getting through,
/// which none does once the address has gone with its network.
pub(crate) fn listen(settings: &WebServerSettings) -> Result<TcpListener, WebError> {
    let ip = ip_address(&settings.listen_ip)?;
    let port = u16::try_from(settings.listen_port)
        .map_err(|_| WebError::InvalidPort(settings.listen_port))?;
    let address = SocketAddr::new(ip, port);
    let listener = TcpListener::bind(address).map_err(|error| refusal(address, error))?;
    let ready = listener.set_nonblocking(true);
    ready.map_err(|error| refusal(address, error))?;
    Ok(listener)
}

fn refusal(address: SocketAddr, source: io::Error) -> WebError {
    match source.kind() {
        ErrorKind::AddrInUse => WebError::PortInUse(address),
        ErrorKind::PermissionDenied => WebError::PermissionDenied(address),
        ErrorKind::AddrNotAvailable => WebError::AddressNotAvailable(address),
        _ => WebError::Listen { address, source },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deduced: a port cannot be made forbidden in a test, so only the mapping of the
    /// error that the system would give is checked.
    #[test]
    fn a_forbidden_port_is_told_apart_and_named() {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 80));
        let error = refusal(address, ErrorKind::PermissionDenied.into());
        assert!(matches!(error, WebError::PermissionDenied(_)));
        assert!(error.to_string().contains("127.0.0.1:80"));
        let other = refusal(address, ErrorKind::Unsupported.into());
        assert!(matches!(other, WebError::Listen { .. }));
    }
}
