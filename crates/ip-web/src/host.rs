//! The `Host` header, against DNS rebinding: a web page of another site, whose name is
//! made to resolve to this computer, would otherwise let the user's browser read the
//! panel to it. An address or `localhost` cannot be turned that way. A deviation: the
//! original takes any name.

use std::net::{Ipv4Addr, Ipv6Addr};

use crate::response::Status;

/// What the head of a request says it was sent to.
pub(crate) enum Host {
    Absent,
    One(Vec<u8>),
    Repeated,
}

impl Host {
    pub(crate) fn of(headers: &[httparse::Header<'_>]) -> Self {
        let mut values = headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("Host"));
        match (values.next(), values.next()) {
            (None, _) => Self::Absent,
            (Some(header), None) => Self::One(header.value.trim_ascii().to_vec()),
            (Some(_), Some(_)) => Self::Repeated,
        }
    }

    /// Whether `Host` repeats the authority of a target in absolute form, which HTTP
    /// puts ahead of it: the two must not tell different stories.
    pub(crate) fn repeats(&self, authority: &str) -> bool {
        matches!(self, Self::One(value) if value.eq_ignore_ascii_case(authority.as_bytes()))
    }

    /// Whether the request is to be answered. A client of HTTP/1.0 may give no `Host`:
    /// no browser is one, so rebinding does not come that way.
    pub(crate) fn check(&self, old_protocol: bool, allowed: &[String]) -> Result<(), Status> {
        match self {
            Self::Absent if old_protocol => Ok(()),
            Self::Absent | Self::Repeated => Err(Status::BadRequest),
            Self::One(value) => {
                let name = std::str::from_utf8(value).ok().and_then(name);
                match name.ok_or(Status::BadRequest)? {
                    Name::Address => Ok(()),
                    Name::Word(word) if accepted(word, allowed) => Ok(()),
                    Name::Word(_) => Err(Status::Forbidden),
                }
            }
        }
    }
}

enum Name<'a> {
    /// An IPv6 address, which only brackets can hold.
    Address,
    /// A name or an IPv4 address.
    Word(&'a str),
}

/// `host[:port]` without its port, None when it is not one.
fn name(value: &str) -> Option<Name<'_>> {
    if let Some(rest) = value.strip_prefix('[') {
        let (address, after) = rest.split_once(']')?;
        address.parse::<Ipv6Addr>().ok()?;
        let port_is_good = after.is_empty() || after.strip_prefix(':').is_some_and(port);
        return port_is_good.then_some(Name::Address);
    }
    let (word, after) = match value.split_once(':') {
        Some((word, after)) => (word, Some(after)),
        None => (value, None),
    };
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"-._".contains(&byte);
    let good = !word.is_empty() && word.bytes().all(allowed) && after.is_none_or(port);
    good.then_some(Name::Word(word))
}

/// Digits only: parsing alone would take a sign.
fn port(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit()) && text.parse::<u16>().is_ok()
}

fn accepted(word: &str, allowed: &[String]) -> bool {
    let name = undotted(word);
    word.parse::<Ipv4Addr>().is_ok()
        || name.eq_ignore_ascii_case("localhost")
        || allowed
            .iter()
            .any(|other| undotted(other).eq_ignore_ascii_case(name))
}

/// A name with its final dot, the one of the root, is the same name.
fn undotted(name: &str) -> &str {
    name.strip_suffix('.').unwrap_or(name)
}
