//! The connections open at a time, so that they can be bounded and cut.

use std::collections::HashMap;
use std::net::{Shutdown, TcpStream};
use std::sync::Mutex;

use crate::cache::lock;

#[derive(Debug, Default)]
struct State {
    stopping: bool,
    next: u64,
    /// A handle of every connection, to cut it when the server stops.
    open: HashMap<u64, TcpStream>,
}

#[derive(Debug, Default)]
pub(crate) struct Connections {
    state: Mutex<State>,
}

/// The place of one connection, given back when dropped, a panic included.
pub(crate) struct Ticket<'a> {
    connections: &'a Connections,
    id: u64,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        lock(&self.connections.state).open.remove(&self.id);
    }
}

pub(crate) enum Admission<'a> {
    Admitted(Ticket<'a>),
    Full,
    /// The server is stopping, or the socket is already unusable.
    Refused,
}

impl Connections {
    pub(crate) fn admit(&self, stream: &TcpStream, max: usize) -> Admission<'_> {
        let mut state = lock(&self.state);
        if state.stopping {
            return Admission::Refused;
        }
        if state.open.len() >= max {
            return Admission::Full;
        }
        let Ok(handle) = stream.try_clone() else {
            return Admission::Refused;
        };
        let id = state.next;
        state.next = id.wrapping_add(1);
        state.open.insert(id, handle);
        Admission::Admitted(Ticket {
            connections: self,
            id,
        })
    }

    pub(crate) fn stopping(&self) -> bool {
        lock(&self.state).stopping
    }

    /// Admits nobody else and closes what is open.
    pub(crate) fn cut(&self) {
        let mut state = lock(&self.state);
        state.stopping = true;
        for stream in state.open.values() {
            // Already closed by the other side is as good.
            let _ = stream.shutdown(Shutdown::Both);
        }
    }
}
