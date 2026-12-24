//! The real network: HTTPS only, with the TLS and the certificates of the system. Nothing
//! about the user or the computer is sent; the original puts the name of the computer in
//! its `User-Agent` (`InfoPanelApiService.cs:26-32`).

use std::time::Duration;

use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use super::{Fetch, FetchError, Response};

/// GitHub refuses requests without a `User-Agent`.
const USER_AGENT: &str = "infopanel-rs";
/// For one request, its redirects and its body.
const TIMEOUT: Duration = Duration::from_secs(120);

/// HTTPS through `ureq`. A proxy set in the environment is used.
pub struct HttpFetch {
    agent: Agent,
}

impl HttpFetch {
    /// A client; no connection is opened until a request.
    pub fn new() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .https_only(true)
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .user_agent(USER_AGENT)
            .tls_config(tls)
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Default for HttpFetch {
    fn default() -> Self {
        Self::new()
    }
}

impl Fetch for HttpFetch {
    fn get(&self, url: &str, limit: u64) -> Result<Response, FetchError> {
        let failed = |error: ureq::Error| FetchError(error.to_string());
        let mut answer = self.agent.get(url).call().map_err(failed)?;
        let number = |name: &str| -> Option<u64> {
            let value = answer.headers().get(name)?;
            value.to_str().ok()?.parse().ok()
        };
        let rate_remaining = number("x-ratelimit-remaining").and_then(|n| n.try_into().ok());
        let rate_reset = number("x-ratelimit-reset");
        let status = answer.status().as_u16();
        let body = answer.body_mut().with_config().limit(limit);
        Ok(Response {
            status,
            body: body.read_to_vec().map_err(failed)?,
            rate_remaining,
            rate_reset,
        })
    }
}
