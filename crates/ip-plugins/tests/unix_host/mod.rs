//! The launcher of `host_live.rs`: on Linux a named pipe of .NET is a Unix socket called
//! `CoreFxPipe_<name>` in the temporary folder of the client.

use std::io;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use ip_plugins::{HostLauncher, HostProcess, HostProgram, Launched, pipe_name};

const STEP: Duration = Duration::from_millis(10);

/// One host that was run.
pub struct Run {
    child: Mutex<Child>,
    killed: Mutex<bool>,
}

impl Run {
    pub fn status(&self) -> Option<ExitStatus> {
        self.child.lock().unwrap().try_wait().unwrap()
    }

    /// Whether the manager had to kill it.
    pub fn killed(&self) -> bool {
        *self.killed.lock().unwrap()
    }

    /// The crash of a host.
    pub fn crash(&self) {
        self.child.lock().unwrap().kill().unwrap();
    }
}

pub struct UnixLauncher {
    pub program: HostProgram,
    /// Holds the sockets and, under `data`, what the host saves.
    pub home: PathBuf,
    pub runs: Mutex<Vec<Arc<Run>>>,
}

impl HostLauncher for UnixLauncher {
    fn launch(&self, dll: &Path, limit: Duration) -> io::Result<Launched> {
        let name = pipe_name();
        let listener = UnixListener::bind(self.home.join(format!("CoreFxPipe_{name}")))?;
        listener.set_nonblocking(true)?;
        let child = Command::new(self.program.program())
            .args(self.program.arguments(&name, dll))
            // The stand-in of the shared memory writes under the working folder.
            .current_dir(&self.home)
            .env("TMPDIR", &self.home)
            .env("XDG_DATA_HOME", self.home.join("data"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let run = Arc::new(Run {
            child: Mutex::new(child),
            killed: Mutex::new(false),
        });
        self.runs.lock().unwrap().push(run.clone());
        let process = Box::new(Process(run));
        let stream = accept(&listener, limit)?;
        Ok(Launched {
            reader: Box::new(stream.try_clone()?),
            writer: Box::new(stream),
            process,
        })
    }

    fn memory_bytes(&self, _pid: u32) -> Option<u64> {
        None
    }
}

fn accept(listener: &UnixListener, limit: Duration) -> io::Result<UnixStream> {
    let end = Instant::now() + limit;
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false)?;
                return Ok(stream);
            }
            Err(error) if Instant::now() > end => return Err(error),
            Err(_) => thread::sleep(STEP),
        }
    }
}

struct Process(Arc<Run>);

impl HostProcess for Process {
    fn id(&self) -> u32 {
        self.0.child.lock().unwrap().id()
    }

    fn wait(&mut self, limit: Duration) -> bool {
        let end = Instant::now() + limit;
        loop {
            if self.0.status().is_some() {
                return true;
            }
            if Instant::now() >= end {
                return false;
            }
            thread::sleep(STEP);
        }
    }

    fn kill(&mut self) {
        if self.0.status().is_none() {
            *self.0.killed.lock().unwrap() = true;
            self.0.crash();
            self.wait(Duration::from_secs(5));
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.kill();
    }
}
