//! What each fake host does: it loads one plugin and answers what the program asks.

use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ip_plugins::fake::{FakeHost, FakeRequest};
use serde_json::{Value, json};

/// What the hosts were asked: the folder, the method and its arguments.
pub type Said = Arc<Mutex<Vec<(String, String, Value)>>>;

/// The methods asked of the host of `folder`, in order.
pub fn said(all: &Said, folder: &str) -> Vec<String> {
    let all = all.lock().unwrap();
    let of_folder = all.iter().filter(|(name, _, _)| name == folder);
    of_folder.map(|(_, method, _)| method.clone()).collect()
}

fn id_of(folder: &str) -> String {
    folder.trim_start_matches("InfoPanel.").to_ascii_lowercase()
}

fn setting(value: &Value) -> Value {
    json!({"Key": "seconds", "DisplayName": "Show seconds", "Type": "Boolean", "Value": value})
}

/// One plugin with a button, a switch and an image.
fn metadata(id: &str, config: &Path) -> Value {
    json!([{
        "Id": id, "Name": format!("Module {id}"), "IsConfigurable": true,
        "ConfigFilePath": config,
        "Actions": [{"MethodName": "Start", "DisplayName": format!("Start {id}")}],
        "ConfigProperties": [setting(&json!(false))],
        "ImageDescriptors": [{"Id": "canvas", "Name": "Canvas", "Width": 4, "Height": 2,
            "MmfName": "first", "BufferSize": 80}],
    }])
}

fn containers(id: &str) -> Value {
    let load = json!({"Id": "load", "Name": "Load", "Type": "sensor",
        "SensorValue": {"Value": 1.5, "Unit": "%"}});
    let face = json!({"Id": "face", "Name": "Face", "Type": "text",
        "TextValue": format!("plugin-image://{id}/canvas")});
    let cell = json!({"Type": "text", "TextValue": "one"});
    let table = json!({"Id": "table", "Name": "Table", "Type": "table",
        "TableValue": {"Columns": ["Name"], "Rows": [[cell]], "DefaultFormat": "0:80"}});
    json!({ id: [{"Id": "values", "Name": "Values", "Entries": [load, face, table]}] })
}

fn answer(host: &mut FakeHost, id: &str, request: &FakeRequest) {
    let config = host.dll().with_extension("ini");
    match request.method.as_str() {
        "InitializeAsync" => {
            let plugins = metadata(id, &config);
            host.notify("OnPluginsLoaded", json!([plugins, containers(id)]));
            host.reply(request, plugins);
        }
        "ApplyConfigAsync" => {
            let value = request.params.get(2).cloned().unwrap_or_default();
            host.reply(request, json!([setting(&value)]));
        }
        "InvokeActionAsync" => {
            host.reply(request, Value::Null);
            let why = "no clock at http://user:secret@host/x?token=secret";
            host.notify("OnPluginError", json!([id, why]));
        }
        _ => host.reply(request, Value::Null),
    }
}

fn serve(mut host: FakeHost, all: &Said) {
    let folder = host.dll().file_stem().unwrap_or_default();
    let folder = folder.to_string_lossy().into_owned();
    let id = id_of(&folder);
    loop {
        let Some(request) = host.request() else {
            if host.wait_exit(Duration::from_millis(20)) {
                return;
            }
            continue;
        };
        all.lock().unwrap().push((
            folder.clone(),
            request.method.clone(),
            request.params.clone(),
        ));
        // A plugin that never ends: asked to leave, its host says nothing and stays.
        if folder.contains("Deaf") && request.method == "ShutdownAsync" {
            continue;
        }
        answer(&mut host, &id, &request);
        if request.method == "ShutdownAsync" {
            host.exit();
            return;
        }
    }
}

/// Drives every host launched, each on a thread of its own.
pub fn drive(hosts: Receiver<FakeHost>, all: Said) {
    thread::spawn(move || {
        for host in hosts {
            let all = all.clone();
            thread::spawn(move || serve(host, &all));
        }
    });
}
