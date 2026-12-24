//! The host's side of an in-memory connection, driven by a test.

use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::pipe::{self, Reader};
use super::process::Life;
use crate::framing;

/// A call of the app.
#[derive(Debug, Clone, PartialEq)]
pub struct FakeRequest {
    /// Id of the call.
    pub id: Value,
    /// Method of `IPluginHostService`.
    pub method: String,
    /// Its arguments.
    pub params: Value,
}

/// A host that does only what the test tells it. Dropping it is a crash.
pub struct FakeHost {
    dll: PathBuf,
    from_app: BufReader<Reader>,
    life: Life,
}

impl FakeHost {
    pub(super) fn new(dll: PathBuf, from_app: Reader, life: Life) -> Self {
        let from_app = BufReader::new(from_app);
        Self {
            dll,
            from_app,
            life,
        }
    }

    /// The DLL it was launched for.
    pub fn dll(&self) -> &Path {
        &self.dll
    }

    /// The next call; `None` when the app closed the pipe or said nothing for a while.
    pub fn request(&mut self) -> Option<FakeRequest> {
        let body = framing::read_frame(&mut self.from_app).ok()??;
        let mut message: Value = serde_json::from_slice(&body).ok()?;
        Some(FakeRequest {
            id: message.get_mut("id")?.take(),
            method: message.get("method")?.as_str()?.to_owned(),
            params: message.get_mut("params")?.take(),
        })
    }

    /// Answers a call.
    pub fn reply(&mut self, request: &FakeRequest, result: Value) {
        self.send(&json!({"jsonrpc": "2.0", "id": request.id, "result": result}));
    }

    /// Answers a call with an exception.
    pub fn fail(&mut self, request: &FakeRequest, message: &str) {
        let error = json!({"code": -32000, "message": message});
        self.send(&json!({"jsonrpc": "2.0", "id": request.id, "error": error}));
    }

    /// Sends a notification.
    pub fn notify(&mut self, method: &str, params: Value) {
        self.send(&json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    /// Plays `InitializeAsync` as the real host does: the notification, then the answer.
    /// `false` if the next call is another one.
    pub fn serve_initialize(&mut self, plugins: Value, containers: Value) -> bool {
        let Some(request) = self.request() else {
            return false;
        };
        if request.method != "InitializeAsync" {
            return false;
        }
        self.notify("OnPluginsLoaded", json!([plugins, containers]));
        self.reply(&request, plugins);
        true
    }

    /// Stops reading: what the app writes from now on fails, what the host writes still
    /// arrives.
    pub fn stop_reading(&mut self) {
        let (_, nothing) = pipe::one_way(None);
        self.from_app = BufReader::new(nothing);
    }

    /// Closes the pipe and keeps the process alive.
    pub fn close_pipe(&mut self) {
        self.life.change(|state| state.pipe = None);
    }

    /// Ends the process, which closes the pipe.
    pub fn exit(&mut self) {
        self.life.change(|state| {
            state.exited = true;
            state.pipe = None;
        });
    }

    /// Ends the process while something else keeps the pipe open.
    pub fn exit_leaving_the_pipe_open(&mut self) {
        self.life.change(|state| state.exited = true);
    }

    /// Waits for the process to end, by itself or killed.
    pub fn wait_exit(&self, limit: Duration) -> bool {
        self.life.wait_exit(limit)
    }

    /// Whether the app killed the process.
    pub fn was_killed(&self) -> bool {
        self.life.state().killed
    }

    /// A write after the pipe is gone is lost, as for a real process that has ended.
    fn send(&mut self, message: &Value) {
        let mut frame = Vec::new();
        let body = message.to_string();
        if framing::write_frame(&mut frame, body.as_bytes()).is_ok() {
            let _ = self.life.write(&frame);
        }
    }
}

impl Drop for FakeHost {
    fn drop(&mut self) {
        self.exit();
    }
}
