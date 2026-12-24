//! Plugin data in the sensor store, under the ids the profiles saved. Deduced from
//! `PluginHostConnection.cs:310-410,462-573` and `PluginProcessManager.cs:305-364`;
//! `host_live.rs` observes the same with the real host.

#![allow(clippy::unwrap_used, clippy::panic)]

mod bridge_common;

use bridge_common::{container, rig, sensor, table, text};
use ip_sensors::{Cell, Numbers, Table, Value};
use serde_json::json;

fn numbers(now: f64, min: f64, max: f64, average: f64) -> Numbers {
    Numbers {
        now,
        min,
        max,
        average: Some(average),
    }
}

#[test]
fn an_entry_has_the_long_path_and_an_ephemeral_one_the_short() {
    let mut rig = rig();
    rig.load(
        "k",
        "p",
        json!([
            container(
                "values",
                false,
                json!([sensor("load", 12.5, "%"), text("hi", "Città")])
            ),
            container("drive", true, json!([sensor("free", 3.0, " GB")])),
        ]),
    );

    assert_eq!(
        rig.paths("p"),
        ["/p/values/load", "/p/values/hi", "/p/free"]
    );
    let load = rig.reading("/p/values/load").unwrap();
    assert_eq!(
        (&*load.name, &*load.unit, &*load.kind),
        ("load name", "%", "")
    );
    assert_eq!(load.value, Value::Number(numbers(12.5, 1.0, 90.0, 40.0)));
    assert_eq!(rig.value("/p/values/hi"), Value::Text("Città".into()));
    // The unit is kept as the plugin wrote it, the leading space included.
    assert_eq!(&*rig.reading("/p/free").unwrap().unit, " GB");
    assert!(rig.reading("/p/drive/free").is_none());
}

#[test]
fn a_table_keeps_its_columns_cells_and_format() {
    let mut rig = rig();
    let entry = json!({"Id": "top", "Name": "Top", "Type": "table",
        "TableValue": table(["Process", "CPU"], 45.25, "%")});
    rig.load("k", "p", json!([container("c", false, json!([entry]))]));

    let expected = Table {
        columns: vec!["Process".into(), "CPU".into()],
        rows: vec![vec![
            Cell::Text("a.exe".into()),
            Cell::Number {
                numbers: numbers(45.25, 0.0, 0.0, 0.0),
                unit: "%".into(),
            },
        ]],
        default_format: "0:200|1:60".into(),
    };
    assert_eq!(rig.value("/p/c/top"), Value::Table(expected.into()));
}

#[test]
fn what_the_host_leaves_out_takes_the_values_of_the_original() {
    let mut rig = rig();
    let entries = json!([
        {"Id": "s", "Type": "sensor"},
        {"Id": "t", "Type": "text"},
        {"Id": "b", "Type": "table"},
        // Data of no known interface: shown as a text.
        {"Id": "o", "Type": ""},
        {"Id": "nan", "Type": "sensor", "SensorValue": {"Value": "NaN"}},
        {"Id": "odd", "Type": "table", "TableValue": {"Columns": ["a"], "Rows": [
            [{"Type": "sensor"}, {"Type": "text", "TextValue": "beyond the columns"}], []]}},
    ]);
    rig.load("k", "p", json!([container("c", false, entries)]));

    let zero = numbers(0.0, 0.0, 0.0, 0.0);
    assert_eq!(
        rig.value("/p/c/s"),
        Value::Number(Numbers {
            average: Some(0.0),
            ..zero
        })
    );
    assert_eq!(rig.value("/p/c/t"), Value::Text("".into()));
    assert_eq!(rig.value("/p/c/b"), Value::Table(Table::default().into()));
    assert_eq!(rig.value("/p/c/o"), Value::Text("".into()));
    assert!(rig.reading("/p/c/nan").unwrap().now().unwrap().is_nan());
    let Value::Table(odd) = rig.value("/p/c/odd") else {
        panic!("not a table");
    };
    assert_eq!(odd.rows, [vec![Cell::Text("".into())], vec![]]);
}

/// `SENSORHASH[id] = ...`: the last entry of a path is the one the profiles see.
#[test]
fn of_two_entries_with_the_same_path_the_last_is_shown() {
    let mut rig = rig();
    rig.load(
        "k",
        "p",
        json!([
            container("a", true, json!([sensor("x", 1.0, "")])),
            container("b", true, json!([sensor("x", 2.0, "")])),
        ]),
    );
    assert_eq!(rig.paths("p"), ["/p/x"]);
    assert_eq!(rig.reading("/p/x").unwrap().now(), Some(2.0));

    // The hidden one still changes in the host: the profiles do not see it.
    let value = json!({"Value": 5.0});
    let hidden = bridge_common::update("a", "x", "sensor", "SensorValue", value.clone());
    rig.update("p", json!([hidden]));
    assert_eq!(rig.reading("/p/x").unwrap().now(), Some(2.0));
    let shown = bridge_common::update("b", "x", "sensor", "SensorValue", value);
    rig.update("p", json!([shown]));
    assert_eq!(rig.reading("/p/x").unwrap().now(), Some(5.0));
}

#[test]
fn an_unloaded_plugin_leaves_the_store_and_the_others_stay() {
    let mut rig = rig();
    let entries = json!([sensor("e", 1.0, "")]);
    rig.load("k", "p", json!([container("c", false, entries.clone())]));
    rig.load("j", "q", json!([container("c", false, entries)]));
    rig.unload("k", "p");
    assert!(rig.paths("p").is_empty());
    assert_eq!(rig.paths("q"), ["/q/c/e"]);
}

/// The same plugin id in two folders: the one that unloads must not take the other's data.
#[test]
fn an_unload_of_a_folder_that_no_longer_owns_the_id_is_ignored() {
    let mut rig = rig();
    let entries = json!([sensor("e", 1.0, "")]);
    rig.load("k", "p", json!([container("c", false, entries.clone())]));
    rig.load("j", "p", json!([container("c", false, entries)]));
    rig.unload("k", "p");
    assert_eq!(rig.paths("p"), ["/p/c/e"]);
    rig.unload("j", "p");
    assert!(rig.paths("p").is_empty());
}
