//! The download of web images, over http and https with the TLS of the system. A proxy
//! set in the environment is used. The C# uses a plain `HttpClient`
//! (`LockedImage.cs:232`), which waits 100 seconds; the size is bounded here.

use std::time::Duration;

use ip_render::{Network, USER_AGENT};
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// No picture comes close.
const LIMIT: u64 = 64 * 1024 * 1024;
/// The default of `HttpClient`, for the request, its redirects and its body.
const TIMEOUT: Duration = Duration::from_secs(100);

/// The real network of the images.
pub struct HttpImages {
    agent: Agent,
    limit: u64,
}

impl HttpImages {
    /// A client; no connection is opened until a request.
    pub fn new() -> Self {
        Self::with_limit(LIMIT)
    }

    /// One that refuses a body of more than `limit` bytes.
    pub fn with_limit(limit: u64) -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .tls_config(tls)
            .build();
        Self {
            agent: config.into(),
            limit,
        }
    }
}

impl Default for HttpImages {
    fn default() -> Self {
        Self::new()
    }
}

impl Network for HttpImages {
    fn get(&self, url: &str) -> Result<Vec<u8>, String> {
        let failed = |error: ureq::Error| error.to_string();
        let request = self.agent.get(url).header("User-Agent", USER_AGENT);
        let mut answer = request.call().map_err(failed)?;
        if !answer.status().is_success() {
            return Err(format!("the server answered {}", answer.status()));
        }
        let body = answer.body_mut().with_config().limit(self.limit);
        body.read_to_vec().map_err(failed)
    }
}
