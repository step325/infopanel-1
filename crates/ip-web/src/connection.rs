//! One connection, from its first request to its end.

use std::io::Read;
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

use crate::Limits;
use crate::request::{self, Incoming};
use crate::response::Response;
use crate::site::Site;

/// Answers one request after another until either side closes.
pub(crate) fn serve(mut stream: TcpStream, site: &Site, limits: &Limits) {
    // Only latency is at stake.
    let _ = stream.set_nodelay(true);
    let mut buffer = Vec::new();
    loop {
        let (response, head_only, close) =
            match request::read(&mut stream, &mut buffer, limits.request_timeout) {
                Incoming::Gone => return,
                Incoming::Refused(status) => (Response::empty(status), false, true),
                Incoming::Request(request) => {
                    let response = site.answer(&request.method, &request.target);
                    (response, request.method == "HEAD", request.close)
                }
            };
        let sent = response.send(&mut stream, head_only, close, limits.write_timeout);
        if sent.is_err() {
            return;
        }
        if close {
            return finish(stream);
        }
    }
}

/// Closing with bytes not read makes the system reset the connection, and the client
/// could lose the response: they are read and thrown away first.
fn finish(mut stream: TcpStream) {
    if stream.shutdown(Shutdown::Write).is_err() {
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut chunk = [0; 2048];
    let mut left = 64 * 1024_usize;
    while left > 0 {
        let wait = deadline.saturating_duration_since(Instant::now());
        if wait.is_zero() || stream.set_read_timeout(Some(wait)).is_err() {
            return;
        }
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(length) => left = left.saturating_sub(length),
        }
    }
}
