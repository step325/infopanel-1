//! Where the two families differ (analysis 07, section 3.6).

use ip_transport::Timeout;

/// One of the two protocols over the same packets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Family {
    /// Turing Smart Screen over bulk USB.
    #[cfg_attr(not(feature = "turing-usb"), allow(dead_code, reason = "lianli only"))]
    TuringUsb,
    /// Lian Li screens.
    LianLi,
}

impl Family {
    /// The value of the last four clear bytes: the C# leaves them zero for
    /// Turing and pads with PKCS7 for Lian Li.
    pub(crate) fn padding(self) -> u8 {
        match self {
            Self::TuringUsb => 0,
            Self::LianLi => 4,
        }
    }

    /// The command that stops whatever the screen is playing.
    pub(crate) fn stop_command(self) -> u8 {
        match self {
            Self::TuringUsb => 111,
            Self::LianLi => 123,
        }
    }

    /// Deadline of every write.
    pub(crate) fn write_timeout(self) -> Timeout {
        match self {
            Self::TuringUsb => Timeout::from_millis(1500),
            Self::LianLi => Timeout::from_millis(2000),
        }
    }

    /// Deadline of the answer to a command, with or without a picture.
    pub(crate) fn reply_timeout(self, picture: bool) -> Timeout {
        match self {
            Self::LianLi if picture => Timeout::from_millis(200),
            _ => self.write_timeout(),
        }
    }

    /// Whether a picture may go unanswered.
    pub(crate) fn silent_pictures(self) -> bool {
        self == Self::LianLi
    }

    /// Largest picture the screen takes; the Turing have none in the C#.
    pub(crate) fn picture_limit(self) -> Option<usize> {
        match self {
            Self::TuringUsb => None,
            Self::LianLi => Some(512_000),
        }
    }
}
