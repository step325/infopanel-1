//! One request for the tree of sensors.

use std::io;
use std::time::Duration;

use ureq::Agent;

use super::{WebError, WebSource};

/// Bytes of an answer that are accepted; a real tree is a few hundred kilobytes.
const LIMIT: u64 = 8 * 1024 * 1024;

/// A client for one server.
pub(super) struct Client {
    agent: Agent,
    source: WebSource,
}

impl Client {
    pub(super) fn new(source: WebSource, timeout: Duration) -> Self {
        // No proxy from the environment and no redirect: the credentials and the request
        // go to the configured address and nowhere else.
        let agent = Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .new_agent();
        Self { agent, source }
    }

    /// The text of `data.json`.
    pub(super) fn fetch(&self) -> Result<String, WebError> {
        let mut request = self.agent.get(self.source.url());
        if let Some(value) = self.source.authorization() {
            request = request.header("Authorization", value);
        }
        let mut response = request.call().map_err(failure)?;
        match response.status().as_u16() {
            200 => {}
            401 => {
                let sent = self.source.authorization().is_some();
                return Err(WebError::Unauthorized { sent });
            }
            other => return Err(WebError::Status(other)),
        }
        let body = response.body_mut().with_config().limit(LIMIT);
        let bytes = body.read_to_vec().map_err(failure)?;
        String::from_utf8(bytes).map_err(|_| WebError::Format("it is not UTF-8 text"))
    }
}

fn failure(error: ureq::Error) -> WebError {
    match error {
        ureq::Error::Timeout(_) => WebError::Timeout,
        ureq::Error::Io(cause)
            if matches!(
                cause.kind(),
                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
            ) =>
        {
            WebError::Timeout
        }
        ureq::Error::BodyExceedsLimit(_) => WebError::TooLarge,
        other => WebError::Unreachable(other.to_string()),
    }
}
