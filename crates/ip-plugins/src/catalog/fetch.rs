//! The one thing the catalogue asks of the network.

/// An answer, whatever its status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// HTTP status.
    pub status: u16,
    /// The body.
    pub body: Vec<u8>,
    /// `x-ratelimit-remaining`: questions GitHub still answers this hour.
    pub rate_remaining: Option<u32>,
    /// `x-ratelimit-reset`: when the count starts again, in seconds since 1970.
    pub rate_reset: Option<u64>,
}

/// No answer: no network, a broken connection or a body over the limit.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("request failed: {0}")]
pub struct FetchError(pub String);

/// Gets one address.
pub trait Fetch: Send + Sync {
    /// Asks for `url` and reads at most `limit` bytes of the answer.
    fn get(&self, url: &str, limit: u64) -> Result<Response, FetchError>;
}
