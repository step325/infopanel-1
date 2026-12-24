//! The tree of the plugin sensors. Deduced from `PluginHostConnection.cs:310-350` and
//! `PluginSensors.xaml.cs:58-122`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod bridge_common;

use bridge_common::{Rig, container, rig, sensor, text, update};
use ip_plugins::SensorEntry;
use ip_sensors::SensorId;
use serde_json::json;

/// One line for each entry of the tree of the first plugin: container, name and path.
fn lines(rig: &Rig) -> Vec<String> {
    let tree = rig.bridge.catalog();
    let lines = tree[0].containers.iter().flat_map(|container| {
        let entry = |entry: &SensorEntry| {
            let SensorId::Plugin(path) = &entry.id else {
                panic!("{:?}", entry.id);
            };
            format!("{}: {} = {path}", container.name, entry.name)
        };
        container.entries.iter().map(entry)
    });
    lines.collect()
}

#[test]
fn the_tree_of_plugins_containers_and_entries_can_be_asked_at_any_time() {
    // `PluginSensors.xaml.cs:95-121` builds its tree from the names of each reading.
    let mut rig = rig();
    let values = json!([sensor("load", 12.5, "%"), text("hi", "Città")]);
    let drive = json!([sensor("free", 3.0, " GB")]);
    rig.load(
        "k",
        "p",
        json!([
            container("values", false, values),
            container("drive", true, drive),
            // Of two with the same path the last has it (`SENSORHASH[id] = ...`).
            container("again", true, json!([sensor("free", 4.0, " GB")])),
            container("empty", false, json!([])),
        ]),
    );
    let tree = rig.bridge.catalog();
    assert_eq!((&*tree[0].id, &*tree[0].name), ("p", "p name"));
    let expected = [
        "values: load name = /p/values/load",
        "values: hi = /p/values/hi",
        "again: free name = /p/free",
    ];
    assert_eq!(lines(&rig), expected);
    rig.unload("k", "p");
    assert!(rig.bridge.catalog().is_empty());
}

/// `containers[containerDto.Id] = proxyContainer` (`PluginHostConnection.cs:342`): the last
/// stays, in the place of the first.
#[test]
fn of_two_containers_with_the_same_id_only_the_last_is_kept() {
    let mut rig = rig();
    let of = |id: &str, entry: &str| container(id, false, json!([sensor(entry, 1.0, "")]));
    rig.load(
        "k",
        "p",
        json!([of("cpu", "a"), of("gpu", "g"), of("cpu", "b")]),
    );
    assert_eq!(rig.paths("p"), ["/p/cpu/b", "/p/gpu/g"]);
    let expected = ["cpu: b name = /p/cpu/b", "gpu: g name = /p/gpu/g"];
    assert_eq!(lines(&rig), expected);
    assert_eq!(rig.bridge.catalog()[0].containers.len(), 2);

    // The host still sends the values of the dropped one.
    let value = json!({"Value": 5.0});
    rig.update(
        "p",
        json!([update("cpu", "a", "sensor", "SensorValue", value)]),
    );
    assert_eq!(rig.paths("p"), ["/p/cpu/b", "/p/gpu/g"]);
}

/// The tree of the original is built from the readings: no entry, no node.
#[test]
fn a_plugin_without_entries_is_not_in_the_tree() {
    let mut rig = rig();
    rig.load("k", "q", json!([]));
    rig.load("j", "r", json!([container("c", false, json!([]))]));
    assert!(rig.bridge.catalog().is_empty());
}
