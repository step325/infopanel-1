//! Where the web server is and how to get in.

use std::fmt;
use std::net::Ipv6Addr;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::WebError;

/// The port LibreHardwareMonitor listens on unless told otherwise.
pub const DEFAULT_PORT: u16 = 8085;

/// The web server of one LibreHardwareMonitor.
#[derive(Clone, PartialEq, Eq)]
pub struct WebSource {
    url: String,
    authorization: Option<String>,
}

impl Default for WebSource {
    /// The one of this PC.
    fn default() -> Self {
        Self {
            url: url("127.0.0.1", DEFAULT_PORT),
            authorization: None,
        }
    }
}

/// The credentials stay out of the logs.
impl fmt::Debug for WebSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebSource")
            .field("url", &self.url)
            .field("authorization", &self.authorization.is_some())
            .finish()
    }
}

impl WebSource {
    /// A host name or an IP address, and a port.
    pub fn new(host: &str, port: u16) -> Result<Self, WebError> {
        let bare = host
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .unwrap_or(host);
        let valid = if bare.contains(':') {
            bare.parse::<Ipv6Addr>().is_ok()
        } else {
            let foreign = |c: char| c.is_whitespace() || c.is_control() || "/\\@?#[]%".contains(c);
            !bare.is_empty() && !bare.contains(foreign)
        };
        if !valid || port == 0 {
            return Err(WebError::InvalidAddress);
        }
        Ok(Self {
            url: url(bare, port),
            authorization: None,
        })
    }

    /// The source a line of the settings names: `host`, `host:port` or, for an IPv6
    /// address with a port, `[address]:port`; an empty line is the one of this PC.
    pub fn from_address(written: &str) -> Result<Self, WebError> {
        let written = written.trim();
        if written.is_empty() {
            return Ok(Self::default());
        }
        let colons = written.matches(':').count();
        let (host, port) = match written.rsplit_once(':') {
            // The brackets close before the port; more colons without them are IPv6.
            Some((host, port)) if host.ends_with(']') || colons == 1 => (host, Some(port)),
            _ => (written, None),
        };
        let port = match port {
            Some(port) => port.parse().map_err(|_| WebError::InvalidAddress)?,
            None => DEFAULT_PORT,
        };
        Self::new(host, port)
    }

    /// Adds the user name and password of the web server. HttpListener of Windows splits
    /// them at the first colon and reads their bytes as Latin-1.
    pub fn with_credentials(mut self, user: &str, password: &str) -> Result<Self, WebError> {
        if user.contains(':') {
            return Err(WebError::UnsendableCredentials);
        }
        let latin1: Result<Vec<u8>, _> = format!("{user}:{password}")
            .chars()
            .map(u8::try_from)
            .collect();
        let bytes = latin1.map_err(|_| WebError::UnsendableCredentials)?;
        self.authorization = Some(format!("Basic {}", STANDARD.encode(bytes)));
        Ok(self)
    }

    /// The address of the tree of sensors.
    pub fn url(&self) -> &str {
        &self.url
    }

    pub(super) fn authorization(&self) -> Option<&str> {
        self.authorization.as_deref()
    }
}

/// The path has to be exact: the server compares it as a whole.
fn url(host: &str, port: u16) -> String {
    if host.contains(':') {
        format!("http://[{host}]:{port}/data.json")
    } else {
        format!("http://{host}:{port}/data.json")
    }
}
