//! Starting and stopping.

use std::net::SocketAddr;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use ip_frame::JpegEncoder;
use ip_model::WebServerSettings;

use crate::accept::accept;
use crate::limits::deadline;
use crate::listen::listen;
use crate::registry::Connections;
use crate::site::Site;
use crate::{Limits, PanelSource, ServerOptions, WebError};

/// How [`Server::stop`] ended. The port is free and the connections are cut either
/// way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopOutcome {
    /// Every call has returned and the server holds the source no more.
    Stopped,
    /// A request in progress outlasted [`Limits::stop_grace`], in a call to the source
    /// or to the encoder as a rule. Its thread is left behind: it ends once the call
    /// returns, and asks nothing more.
    Abandoned,
}

/// A running server. It stops when stopped or dropped.
#[derive(Debug)]
pub struct Server {
    address: SocketAddr,
    connections: Arc<Connections>,
    stop_grace: Duration,
    /// None once stopped.
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Listens on the address and port of the settings; whether the server is wanted
    /// at all (`enabled`) is for the caller to decide. Port 0 takes a free one.
    pub fn start(
        settings: &WebServerSettings,
        source: Arc<dyn PanelSource>,
        jpeg: Box<dyn JpegEncoder + Send + Sync>,
    ) -> Result<Self, WebError> {
        Self::start_with_limits(settings, source, jpeg, Limits::default())
    }

    /// Like [`Server::start`], with other bounds.
    pub fn start_with_limits(
        settings: &WebServerSettings,
        source: Arc<dyn PanelSource>,
        jpeg: Box<dyn JpegEncoder + Send + Sync>,
        limits: Limits,
    ) -> Result<Self, WebError> {
        let options = ServerOptions {
            limits,
            ..ServerOptions::default()
        };
        Self::start_with_options(settings, source, jpeg, options)
    }

    /// Like [`Server::start`], with other bounds and other names accepted in `Host`.
    pub fn start_with_options(
        settings: &WebServerSettings,
        source: Arc<dyn PanelSource>,
        jpeg: Box<dyn JpegEncoder + Send + Sync>,
        options: ServerOptions,
    ) -> Result<Self, WebError> {
        let limits = options.limits;
        let listener = listen(settings)?;
        let address = listener.local_addr().map_err(WebError::Thread)?;
        let connections = Arc::new(Connections::default());
        let shared = connections.clone();
        let allowed = options.allowed_hosts;
        let site = Arc::new(Site::new(source, jpeg, connections.clone(), allowed));
        let thread = thread::Builder::new()
            .name("web-server".to_owned())
            .spawn(move || accept(listener, &site, &shared, limits))
            .map_err(WebError::Thread)?;
        Ok(Self {
            address,
            connections,
            stop_grace: limits.stop_grace,
            thread: Some(thread),
        })
    }

    /// Where it listens, with the port that was taken.
    pub fn local_addr(&self) -> SocketAddr {
        self.address
    }

    /// Cuts the connections, frees the port and waits for the calls in progress, no
    /// longer than [`Limits::stop_grace`].
    pub fn stop(mut self) -> StopOutcome {
        self.shut_down()
    }

    fn shut_down(&mut self) -> StopOutcome {
        let Some(thread) = self.thread.take() else {
            return StopOutcome::Stopped;
        };
        let deadline = deadline(self.stop_grace);
        self.connections.cut();
        // No step of the listening thread blocks: it sees the cut and closes the port.
        // A panic has already been reported by the panic hook.
        let _ = thread.join();
        if self.connections.wait_until_ended(deadline) {
            StopOutcome::Stopped
        } else {
            StopOutcome::Abandoned
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Nobody to tell how it ended.
        let _ = self.shut_down();
    }
}
