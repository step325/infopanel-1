//! The connections open at a time, so that they can be bounded and cut.

use std::collections::HashMap;
use std::net::{Shutdown, TcpStream};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Instant;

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
    /// Told each time a connection ends.
    ended: Condvar,
}

/// The place of one connection, given back when dropped, a panic included.
pub(crate) struct Ticket {
    connections: Arc<Connections>,
    id: u64,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        lock(&self.connections.state).open.remove(&self.id);
        self.connections.ended.notify_all();
    }
}

pub(crate) enum Admission {
    Admitted(Ticket),
    Full,
    /// The server is stopping, or the socket is already unusable.
    Refused,
}

impl Connections {
    pub(crate) fn admit(self: &Arc<Self>, stream: &TcpStream, max: usize) -> Admission {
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
            connections: self.clone(),
            id,
        })
    }

    pub(crate) fn stopping(&self) -> bool {
        lock(&self.state).stopping
    }

    /// Waits for the threads of the connections to give their places back: false if
    /// some are still there at the deadline.
    pub(crate) fn wait_until_ended(&self, deadline: Instant) -> bool {
        let left = deadline.saturating_duration_since(Instant::now());
        let open = |state: &mut State| !state.open.is_empty();
        let (state, _) = self
            .ended
            .wait_timeout_while(lock(&self.state), left, open)
            .unwrap_or_else(PoisonError::into_inner);
        state.open.is_empty()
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
