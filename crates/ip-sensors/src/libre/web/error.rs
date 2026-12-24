//! What can go wrong with an external LibreHardwareMonitor.

use thiserror::Error;

/// The sensors of the external program cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WebError {
    /// The configured host or port cannot be used.
    #[error("the address of LibreHardwareMonitor must be a host name or IP address and a port")]
    InvalidAddress,
    /// The web server could never read these credentials.
    #[error("the user name cannot contain ':', and it and the password must be Latin-1 text")]
    UnsendableCredentials,
    /// Nothing answers: not open, web server off, other port, firewall.
    #[error(
        "cannot reach LibreHardwareMonitor ({0}): open it, turn on Options > Remote Web \
         Server > Run and check the address and port"
    )]
    Unreachable(String),
    /// It did not answer in time.
    #[error("LibreHardwareMonitor did not answer in time")]
    Timeout,
    /// Authentication is turned on and was not satisfied.
    #[error(
        "the web server of LibreHardwareMonitor {} user name and password",
        if *.sent { "refused the" } else { "asks for a" }
    )]
    Unauthorized {
        /// Whether credentials had been sent.
        sent: bool,
    },
    /// Another HTTP answer.
    #[error("the web server answered HTTP {0}: is this the port of LibreHardwareMonitor?")]
    Status(u16),
    /// More than any tree of sensors.
    #[error("the answer of the web server is too large")]
    TooLarge,
    /// Something else answered, or the format changed.
    #[error("the answer is not the data.json of LibreHardwareMonitor: {0}")]
    Format(&'static str),
    /// This version does not publish the numbers.
    #[error("LibreHardwareMonitor {0} does not publish raw values: 0.9.5 or later is needed")]
    TooOld(String),
}
