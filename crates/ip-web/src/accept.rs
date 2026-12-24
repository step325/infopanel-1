//! Taking connections and giving each a thread of its own.

use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::Limits;
use crate::connection::serve;
use crate::registry::{Admission, Connections};
use crate::response::{Response, Status};
use crate::site::Site;

/// How long the listening thread rests when there is nobody to take: the most that a
/// new connection, or a stop, waits for it.
const PAUSE: Duration = Duration::from_millis(25);

/// Runs until the connections are cut. The port is free when it returns; the threads
/// of the connections may still be at work.
pub(crate) fn accept(
    listener: TcpListener,
    site: &Arc<Site>,
    connections: &Arc<Connections>,
    limits: Limits,
) {
    while !connections.stopping() {
        match listener.accept() {
            // Windows hands down to the new socket the mode of the listening one.
            Ok((stream, _)) if stream.set_nonblocking(false).is_ok() => {
                dispatch(stream, site, connections, limits);
            }
            // A socket that cannot be set up is closed.
            Ok(_) => {}
            // Nobody there yet, or out of handles, for one: do not spin on it.
            Err(_) => thread::sleep(PAUSE),
        }
    }
}

/// Serves a connection on a thread of its own, or turns it away.
fn dispatch(
    mut stream: TcpStream,
    site: &Arc<Site>,
    connections: &Arc<Connections>,
    limits: Limits,
) {
    match connections.admit(&stream, limits.max_connections) {
        Admission::Admitted(ticket) => {
            let site = site.clone();
            // Without a thread the closure is dropped: connection and place with it.
            let _ = thread::Builder::new()
                .name("web-connection".to_owned())
                .spawn(move || {
                    serve(stream, &site, &limits);
                    // The source is let go before the place is given back.
                    drop(site);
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
