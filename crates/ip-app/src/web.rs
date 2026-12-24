//! The web server beside the program (`WebServerTask.cs`): started, stopped and
//! started anew as the settings ask, also while the program runs, showing the frames the
//! drawing shares, without the `FPS` band.

mod source;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Instant;

use ip_model::{Guid, WebServerSettings};
use ip_render::{SharedFrames, SkiaJpegEncoder};
use ip_web::{ProfileSummary, Server, ServerOptions, WebError};

use self::source::Source;
use crate::fps::Rate;
use crate::logging::Log;
use crate::mail::Mail;

/// The web server of the program.
pub(crate) struct Web {
    source: Arc<Source>,
    server: Option<Server>,
    /// The address and port last asked for, also when they could not be listened on,
    /// which is not tried again until the settings change.
    asked: Option<(String, i32)>,
}

/// The names a request may give in `Host` besides an address and `localhost`: those of
/// this computer, where others can reach the server.
fn allowed_hosts(listen_ip: &str, names: Vec<String>) -> Vec<String> {
    let loopback = listen_ip.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    if loopback || listen_ip.eq_ignore_ascii_case("localhost") {
        return Vec::new();
    }
    let with_local = |name: String| {
        // A name with no domain is also announced in the local one.
        let local = (!name.contains('.')).then(|| format!("{name}.local"));
        [Some(name), local].into_iter().flatten()
    };
    names.into_iter().flat_map(with_local).collect()
}

impl Web {
    pub(crate) fn new(frames: SharedFrames, rate: Rate, mail: Mail, log: Log) -> Self {
        Self {
            source: Arc::new(Source::new(frames, rate, mail, log)),
            server: None,
            asked: None,
        }
    }

    /// Makes the server that of `settings`. Gives where it listens when it has just
    /// started, and why when it could not.
    pub(crate) fn apply(
        &mut self,
        settings: &WebServerSettings,
    ) -> Result<Option<SocketAddr>, WebError> {
        self.source.set_refresh(settings.refresh_rate);
        let address = || (settings.listen_ip.clone(), settings.listen_port);
        let wanted = settings.enabled.then(address);
        if wanted == self.asked {
            return Ok(None);
        }
        self.stop();
        self.asked = wanted;
        if !settings.enabled {
            return Ok(None);
        }
        let options = ServerOptions {
            allowed_hosts: allowed_hosts(&settings.listen_ip, ip_platform::host_names()),
            ..ServerOptions::default()
        };
        let jpeg = Box::new(SkiaJpegEncoder);
        let source = self.source.clone();
        let server = Server::start_with_options(settings, source, jpeg, options)?;
        let address = server.local_addr();
        self.server = Some(server);
        Ok(Some(address))
    }

    /// Where it listens, while it does.
    pub(crate) fn address(&self) -> Option<SocketAddr> {
        self.server.as_ref().map(Server::local_addr)
    }

    /// The profiles of the list, in its order.
    pub(crate) fn show(&self, profiles: Vec<(Guid, ProfileSummary)>) {
        self.source.show(profiles);
    }

    /// The profiles asked for lately, which are to be drawn.
    pub(crate) fn watched(&self) -> HashSet<Guid> {
        self.source.watched(Instant::now())
    }

    /// Cuts the clients and frees the port.
    pub(crate) fn stop(&mut self) {
        self.asked = None;
        if let Some(server) = self.server.take() {
            // The requests waiting for a picture give up first.
            self.source.stopping(true);
            // One left behind ends by itself and asks nothing more.
            let _ = server.stop();
            self.source.stopping(false);
        }
    }
}
