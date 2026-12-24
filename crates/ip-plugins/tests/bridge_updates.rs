//! What changes while a plugin runs: values, units and names.

#![allow(clippy::unwrap_used, clippy::panic)]

mod bridge_common;

use std::sync::Arc;

use bridge_common::{container, rig, sensor, table, text, update};
use ip_sensors::{Cell, SensorId, Value};
use serde_json::{Value as Json, json};

fn entries() -> Json {
    let top = json!({"Id": "top", "Name": "Top", "Type": "table",
        "TableValue": table(["Process", "CPU"], 1.0, "%")});
    let all = json!([sensor("temp", 20.0, "°C"), text("hi", "hello"), top]);
    json!([container("c", false, all)])
}

#[test]
fn a_new_value_replaces_the_old_and_old_snapshots_keep_theirs() {
    let mut rig = rig();
    rig.load("k", "p", entries());
    let before = rig.store.snapshot();
    let value = json!({"Value": 68.0, "ValueMin": 1.0, "ValueMax": 68.0, "ValueAvg": 44.0,
        "Unit": "°C"});
    rig.update(
        "p",
        json!([
            update("c", "temp", "sensor", "SensorValue", value),
            update("c", "hi", "text", "TextValue", json!("bye")),
        ]),
    );

    let temp = rig.reading("/p/c/temp").unwrap();
    assert_eq!((temp.now(), &*temp.name), (Some(68.0), "temp name"));
    assert_eq!(rig.value("/p/c/hi"), Value::Text("bye".into()));
    let id = SensorId::Plugin("/p/c/temp".into());
    assert_eq!(before.get(&id).unwrap().now(), Some(20.0));
}

/// The original keeps the unit of the first load (`PluginHostConnection.cs:389-393`): the
/// weather plugin turns to imperial numbers that still read `°C`.
#[test]
fn a_new_unit_is_taken_with_the_value_that_brings_it() {
    let mut rig = rig();
    rig.load("k", "p", entries());
    let value = json!({"Value": 68.0, "Unit": "°F"});
    rig.update(
        "p",
        json!([update("c", "temp", "sensor", "SensorValue", value)]),
    );
    assert_eq!(&*rig.reading("/p/c/temp").unwrap().unit, "°F");
    // A value without a unit is a sensor without a unit: the host omits nulls.
    let value = json!({"Value": 1.0});
    rig.update(
        "p",
        json!([update("c", "temp", "sensor", "SensorValue", value)]),
    );
    assert_eq!(&*rig.reading("/p/c/temp").unwrap().unit, "");
}

/// The original updates the cells in place and keeps column names and units
/// (`PluginHostConnection.cs:494-532`).
#[test]
fn a_table_of_the_same_shape_takes_its_new_names_and_units() {
    let mut rig = rig();
    rig.load("k", "p", entries());
    let new = table(["Program", "Power"], 2.0, "W");
    rig.update("p", json!([update("c", "top", "table", "TableValue", new)]));

    let Value::Table(top) = rig.value("/p/c/top") else {
        panic!("not a table");
    };
    assert_eq!(top.columns, [Arc::from("Program"), Arc::from("Power")]);
    let Cell::Number { numbers, unit } = &top.rows[0][1] else {
        panic!("not a number");
    };
    assert_eq!((numbers.now, &**unit), (2.0, "W"));
}

#[test]
fn updates_that_do_not_fit_their_entry_are_ignored() {
    let mut rig = rig();
    rig.load("k", "p", entries());
    let before = rig.store.snapshot();
    let value = json!({"Value": 1.0});
    rig.update(
        "p",
        json!([
            // Another kind than the entry's.
            update("c", "hi", "sensor", "SensorValue", value.clone()),
            update("c", "temp", "text", "TextValue", json!("x")),
            // The host repeats a null text at every round.
            update("c", "hi", "text", "TextValue", Json::Null),
            update("c", "temp", "sensor", "SensorValue", Json::Null),
            // An entry added after the load is not known.
            update("c", "late", "sensor", "SensorValue", value.clone()),
        ]),
    );
    rig.update(
        "unknown",
        json!([update("c", "temp", "sensor", "SensorValue", value)]),
    );
    // Nothing changed, so nothing was published.
    assert!(Arc::ptr_eq(&before, &rig.store.snapshot()));
    assert_eq!(rig.reading("/p/c/temp").unwrap().now(), Some(20.0));
    assert_eq!(rig.value("/p/c/hi"), Value::Text("hello".into()));
}

/// A reload or a restart sends the list again: that is when names of entries change.
#[test]
fn a_new_load_brings_the_new_names_and_drops_what_is_gone() {
    let mut rig = rig();
    rig.load("k", "p", entries());
    let renamed = json!({"Id": "temp", "Name": "Outside", "Type": "sensor",
        "SensorValue": {"Value": 3.0, "Unit": "K"}});
    rig.load("k", "p", json!([container("c", false, json!([renamed]))]));

    let temp = rig.reading("/p/c/temp").unwrap();
    assert_eq!((&*temp.name, &*temp.unit), ("Outside", "K"));
    assert_eq!(rig.paths("p"), ["/p/c/temp"]);
}
