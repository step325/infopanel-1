//! The listening thread.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread::{self, JoinHandle, Scope};
use std::time::Duration;

use ip_frame::JpegEncoder;
use ip_model::WebServerSettings;

use crate::connection::serve;
use crate::listen::listen;
use crate::registry::{Admission, Connections};
use crate::response::{Response, Status};
use crate::site::Site;
use crate::{Limits, PanelSource, WebError};

/// A running server. It stops when stopped or dropped.
#[derive(Debug)]
pub struct Server {
    address: SocketAddr,
    connections: Arc<Connections>,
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
        let site = Site::new(source, jpeg);
        let thread = thread::Builder::new()
            .name("web-server".to_owned())
            .spawn(move || accept(listener, &site, &shared, &limits))
            .map_err(WebError::Thread)?;
        Ok(Self {
            address,
            connections,
            thread: Some(thread),
        })
    }

    /// Where it listens, with the port that was taken.
    pub fn local_addr(&self) -> SocketAddr {
        self.address
    }

    /// Cuts the connections, waits for their threads and frees the port.
    pub fn stop(self) {
        drop(self);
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
        self.connections.cut();
        // If the address has gone with its network the thread cannot be woken: it
        // is left behind rather than hanging the program.
        if let Some(thread) = self.thread.take()
            && self.wake()
        {
            // A panic of the source has already been reported by the panic hook.
            let _ = thread.join();
        }
    }
}

fn accept(listener: TcpListener, site: &Site, connections: &Connections, limits: &Limits) {
    thread::scope(|scope| {
        for stream in listener.incoming() {
            if connections.stopping() {
                break;
            }
            let Ok(stream) = stream else {
                // Out of handles, for one: do not spin on it.
                thread::sleep(Duration::from_millis(50));
                continue;
            };
            dispatch(scope, stream, site, connections, limits);
        }
        // Free the port before waiting for the connections.
        drop(listener);
    });
}

/// Serves a connection on a thread of its own, or turns it away.
fn dispatch<'scope>(
    scope: &'scope Scope<'scope, '_>,
    mut stream: TcpStream,
    site: &'scope Site,
    connections: &'scope Connections,
    limits: &'scope Limits,
) {
    match connections.admit(&stream, limits.max_connections) {
        Admission::Admitted(ticket) => {
            // Without a thread the closure is dropped: connection and place with it.
            let _ = thread::Builder::new()
                .name("web-connection".to_owned())
                .spawn_scoped(scope, move || {
                    serve(stream, site, limits);
                    drop(ticket);
                });
        }
        Admission::Full => {
            let refusal = Response::empty(Status::Unavailable);
            // A new socket takes these few bytes at once; a failure changes nothing.
            let _ = refusal.send(&mut stream, false, true, Duration::from_millis(100));
            let _ = stream.shutdown(Shutdown::Write);
        }
        Admission::Refused => {}
    }
}
