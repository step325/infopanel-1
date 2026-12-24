//! The process of an in-memory host, and the end of the pipe it holds open.

use std::io::{self, Write};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::pipe::Writer;
use crate::HostProcess;

#[derive(Default)]
pub(super) struct State {
    pub(super) pipe: Option<Writer>,
    pub(super) exited: bool,
    pub(super) killed: bool,
}

/// Shared by the host side and the process the manager holds.
#[derive(Clone, Default)]
pub(super) struct Life(Arc<(Mutex<State>, Condvar)>);

impl Life {
    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the state and wakes whoever waits for the end.
    pub(super) fn change(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.state());
        self.0.1.notify_all();
    }

    pub(super) fn wait_exit(&self, limit: Duration) -> bool {
        let waiting = self
            .0
            .1
            .wait_timeout_while(self.state(), limit, |s| !s.exited);
        waiting.unwrap_or_else(PoisonError::into_inner).0.exited
    }

    pub(super) fn write(&self, data: &[u8]) -> io::Result<()> {
        match &mut self.state().pipe {
            Some(pipe) => pipe.write_all(data),
            None => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}

pub(super) struct FakeProcess {
    pub(super) life: Life,
    pub(super) pid: u32,
}

impl HostProcess for FakeProcess {
    fn id(&self) -> u32 {
        self.pid
    }

    fn wait(&mut self, limit: Duration) -> bool {
        self.life.wait_exit(limit)
    }

    fn kill(&mut self) {
        self.life.change(|state| {
            if !state.exited {
                state.exited = true;
                state.killed = true;
                state.pipe = None;
            }
        });
    }
}

impl Drop for FakeProcess {
    fn drop(&mut self) {
        self.kill();
    }
}
