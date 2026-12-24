//! Launching one host and the threads that talk to it.

use std::io;
use std::thread;
use std::time::Duration;

use super::HostProcess;
use super::launch::Launched;
use super::serve::End;
use super::session::{Context, Signal};
use super::slot::HostClient;
use crate::connect;

/// A host that is connected.
pub(super) struct Running {
    pub(super) client: HostClient,
    pub(super) process: Box<dyn HostProcess>,
}

fn spawn(name: &str, work: impl FnOnce() + Send + 'static) -> Result<(), End> {
    let thread = thread::Builder::new().name(name.to_owned()).spawn(work);
    match thread {
        Ok(_) => Ok(()),
        Err(error) => Err(End::lost(format!("cannot start a thread: {error}"))),
    }
}

/// Launches the host of run `run` and sends `InitializeAsync`.
pub(super) fn open(context: &Context, run: u64) -> Result<Running, End> {
    let launched = launch(context, run)?;
    let launched = launched.map_err(|error| End::lost(format!("cannot launch: {error}")))?;
    let (client, mut dispatcher) = connect(launched.reader, launched.writer);
    let signals = context.sender.clone();
    spawn("plugin-read", move || {
        let told = signals.clone();
        // The error that ends the reading says no more than the closed pipe.
        let _ = dispatcher.run(|item| {
            let _ = told.send(Signal::Told(run, item));
        });
        let _ = signals.send(Signal::Closed(run));
    })?;
    let (caller, signals) = (client.clone(), context.sender.clone());
    // No limit here: the wait ends with the answer or with the pipe.
    spawn("plugin-initialize", move || {
        let answer = caller
            .initialize()
            .and_then(|call| call.wait(Duration::MAX));
        let _ = signals.send(Signal::Answered(run, answer));
    })?;
    Ok(Running {
        client,
        process: launched.process,
    })
}

/// Launches on another thread, so that a stop does not wait for a host slow to connect. A
/// host that connects after that is dropped with its channel, which kills it; until then the
/// thread holds `done`, so the folder is not taken for free.
fn launch(context: &Context, run: u64) -> Result<io::Result<Launched>, End> {
    let launcher = context.launcher.clone();
    let dll = context.spec.dll_path.clone();
    let limit = context.timings.connect;
    let (signals, done) = (context.sender.clone(), context.done.clone());
    spawn("plugin-launch", move || {
        let _ = signals.send(Signal::Launched(run, launcher.launch(&dll, limit)));
        drop(done);
    })?;
    loop {
        match context.signals.recv() {
            Ok(Signal::Launched(of, launched)) if of == run => return Ok(launched),
            Ok(Signal::Stop) | Err(_) => return Err(End::Stopped),
            // What is left of an earlier run.
            Ok(_) => {}
        }
    }
}
