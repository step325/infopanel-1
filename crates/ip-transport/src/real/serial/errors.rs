//! What a failure of `serialport` means, at the opening and on an open port.

use serialport::ErrorKind;

use super::Port;
use crate::TransportError;
use crate::fault::port_description;

/// An error of a call on an open port: `NoDevice` there is a port that has gone.
pub(super) fn port_error(error: serialport::Error) -> TransportError {
    match error.kind() {
        ErrorKind::NoDevice => TransportError::Disconnected,
        ErrorKind::Io(kind) => TransportError::from_io(&kind.into()),
        _ => port_description(&error.description)
            .unwrap_or_else(|| TransportError::System(error.to_string())),
    }
}

/// An error of the opening of `path`: there `serialport` says `NoDevice` of a
/// port that is absent and of one that is busy or refused.
pub(super) fn open_error(error: serialport::Error, path: &str) -> TransportError {
    match error.kind() {
        ErrorKind::NoDevice => not_opened(path),
        _ => port_error(error),
    }
}

/// Windows gives `NoDevice` for a port not found and for one denied.
#[cfg(windows)]
fn not_opened(path: &str) -> TransportError {
    let device = match path.starts_with('\\') {
        true => path.to_owned(),
        false => format!(r"\\.\{path}"),
    };
    crate::real::refusal(&device).unwrap_or(TransportError::AccessDenied)
}

/// Linux gives `NoDevice` only for a port another program holds.
#[cfg(not(windows))]
fn not_opened(_path: &str) -> TransportError {
    TransportError::AccessDenied
}

/// A port that does not even say how much it holds has gone, whatever the failed
/// call said. A deadline keeps its count of bytes.
pub(super) fn on_port(port: &Port, error: TransportError) -> TransportError {
    match error {
        TransportError::Timeout { .. } | TransportError::InvalidRequest(_) => error,
        _ if port.bytes_to_read().is_err() => TransportError::Disconnected,
        _ => error,
    }
}
