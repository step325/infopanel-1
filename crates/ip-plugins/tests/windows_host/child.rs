//! What this program does when the launcher runs it as a host. What it has to do is in the
//! name of the "DLL".

use std::fs::{File, OpenOptions};
use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ip_plugins::framing::{read_frame, write_frame};
use serde_json::{Value, json};

/// No test lasts this long: a child left behind ends by itself.
const LIFETIME: Duration = Duration::from_secs(60);

// The grandchild is left alone on purpose: the launcher has to end it.
#[allow(clippy::zombie_processes)]
pub fn host(pipe: &str, dll: &str) {
    match dll {
        "leaves.dll" => return,
        "silent.dll" => return std::thread::sleep(LIFETIME),
        _ => {}
    }
    if let Some(marker) = dll.strip_prefix("where:") {
        let here = std::env::current_dir().unwrap();
        return std::fs::write(marker, here.display().to_string()).unwrap();
    }
    let path = format!(r"\\.\pipe\{pipe}");
    let mut pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    if let Some(marker) = dll.strip_prefix("tree:") {
        let program = std::env::current_exe().unwrap();
        let _grandchild = Command::new(program)
            .args(["--linger", marker])
            .spawn()
            .unwrap();
        return std::thread::sleep(LIFETIME);
    }
    serve(&mut pipe);
}

/// Holds a lock on `marker` for as long as it lives.
pub fn linger(marker: &Path) {
    let file = File::create(marker).unwrap();
    file.lock().unwrap();
    std::thread::sleep(LIFETIME);
}

fn send(pipe: &mut File, message: &Value) {
    write_frame(pipe, message.to_string().as_bytes()).unwrap();
}

/// One call at a time: enough for a synchronous handle.
fn serve(pipe: &mut File) {
    let mut reader = BufReader::new(pipe.try_clone().unwrap());
    while let Ok(Some(body)) = read_frame(&mut reader) {
        let call: Value = serde_json::from_slice(&body).unwrap();
        match call["method"].as_str().unwrap() {
            "InitializeAsync" => {
                let plugins = json!([{"Id": "test", "Name": "Test"}]);
                let loaded = json!({"jsonrpc": "2.0", "method": "OnPluginsLoaded",
                    "params": [plugins, {}]});
                send(pipe, &loaded);
            }
            // The separate host closes the pipe without answering.
            "ShutdownAsync" => return,
            _ if call["params"][1] == "Crash" => std::process::exit(3),
            _ => {}
        }
        let result = match call["method"].as_str().unwrap() {
            "InitializeAsync" => json!([{"Id": "test", "Name": "Test"}]),
            _ => Value::Null,
        };
        send(
            pipe,
            &json!({"jsonrpc": "2.0", "id": call["id"], "result": result}),
        );
    }
}
