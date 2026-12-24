//! Starting and stopping.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use ip_frame::JpegEncoder;
use ip_model::WebServerSettings;

use crate::accept::accept;
use crate::limits::deadline;
use crate::listen::listen;
use crate::registry::Connections;
use crate::site::Site;
use crate::{Limits, PanelSource, WebError};

/// How [`Server::stop`] ended. The port is free and the connections are cut either
/// way, unless the address has gone with its network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopOutcome {
    /// Every call has returned and the server holds the source no more.
    Stopped,
    /// Something outlasted [`Limits::stop_grace`], a call to the source or to the
    /// encoder as a rule. Its thread is left behind: it ends once the call returns,
    /// and asks nothing more. Also when the listening thread could not be woken.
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
        let listener = listen(settings)?;
        let address = listener.local_addr().map_err(WebError::Thread)?;
        let connections = Arc::new(Connections::default());
        let shared = connections.clone();
        let site = Arc::new(Site::new(source, jpeg, connections.clone()));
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
        let ended = self.end_listening(thread, deadline);
        if self.connections.wait_until_ended(deadline) && ended {
            StopOutcome::Stopped
        } else {
            StopOutcome::Abandoned
        }
    }

    /// Wakes the listening thread and waits for it: false if it is still there at
    /// the deadline.
    fn end_listening(&self, thread: JoinHandle<()>, deadline: Instant) -> bool {
        // A client that connects after the cut wakes the thread too: it then closes
        // the port and our own connection is refused. So a refusal says nothing, and
        // the thread is asked. If the address has gone with its network it cannot be
        // woken: it is left behind rather than hanging the program.
        let woken = self.wake();
        while !woken && !thread.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        let ended = woken || thread.is_finished();
        if ended {
            // A panic has already been reported by the panic hook.
            let _ = thread.join();
        }
        ended
    }

    /// Unblocks the listening thread with a connection of our own.
    fn wake(&self) -> bool {
        let mut target = self.address;
        if target.ip().is_unspecified() {
            target.set_ip(match target.ip() {
                IpAddr::V4(_) => Ipv4Addr::LOCALHOST.into(),
                IpAddr::V6(_) => Ipv6Addr::LOCALHOST.into(),
            });
        }
        TcpStream::connect_timeout(&target, Duration::from_secs(1)).is_ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        // Nobody to tell how it ended.
        let _ = self.shut_down();
    }
}
