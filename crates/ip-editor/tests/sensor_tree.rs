//! Searching the sensor trees and picking a sensor for an item. The original has no
//! search: a word must be in the names that lead to a sensor, as the search of the
//! element list asks of a name.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::trees::{leaf, names, plugin, tree};
use common::{select, session};
use ip_editor::{NewItem, SensorKey, SensorShape, TreeContent, filter_tree, plugin_tree};
use ip_model::{DisplayItem, SensorType};

#[test]
fn search_keeps_the_branches_that_lead_to_a_match() {
    let tree = tree();
    let found = |query: &str| names(&filter_tree(&tree, query));
    let all = "System_Info[Drives[Free_Space Used_Space All_Drives]]";
    assert_eq!(found(""), all);
    assert_eq!(found("  "), all);
    assert_eq!(
        found("drives"),
        all,
        "a branch that matches keeps what it holds"
    );
    assert_eq!(found("FREE"), "System_Info[Drives[Free_Space]]");
    assert_eq!(
        found("system space used"),
        "System_Info[Drives[Used_Space]]"
    );
    assert_eq!(found("cpu"), "");
    // A capital sigma ending a word is lowered as .NET does, never to the final form.
    let greek = plugin_tree(&[plugin("/system/disk/greek", "ΟΔΟΣΑ", None)]);
    let shown = names(&filter_tree(&greek, "ΟΔΟΣ"));
    assert_eq!(shown, "System_Info[Drives[ΟΔΟΣΑ]]");
}

#[test]
fn a_leaf_says_which_items_it_can_make() {
    let tree = tree();
    use SensorShape::{Bar, Donut, Gauge, Graph, HttpImage, Image, Table, Value};
    let plain = [Value, Graph, Bar, Donut, Gauge, Image, HttpImage];
    assert_eq!(leaf(&tree, "Free Space").shapes(), plain);
    let mut with_table = plain.to_vec();
    with_table.push(Table);
    assert_eq!(leaf(&tree, "All Drives").shapes(), with_table);
    assert!(leaf(&tree, "Drives").shapes().is_empty());
    assert_eq!(leaf(&tree, "Drives").hardware_text(), None);
}

#[test]
fn a_picked_sensor_makes_an_item_or_takes_the_place_of_another() {
    let tree = tree();
    let TreeContent::Sensor(sensor) = &leaf(&tree, "All Drives").content else {
        panic!("a sensor");
    };
    let mut session = session("a:sensor b:table c");
    let new = NewItem::Sensor(SensorShape::Table, sensor.pick.clone());
    let added = session.add(&new).unwrap();
    let DisplayItem::TableSensor(table) = session.items().last().unwrap().clone() else {
        panic!("a table");
    };
    assert_eq!(table.table_format, "0:200|1:60");
    assert!(session.is_selected(added));

    select(&mut session, "a");
    assert!(session.can_replace(&sensor.pick));
    session.replace_sensor(&sensor.pick);
    let DisplayItem::Sensor(replaced) = session.items()[0].clone() else {
        panic!("a sensor");
    };
    assert_eq!(
        (replaced.binding.sensor_type, replaced.unit.as_str()),
        (SensorType::Plugin, "GB")
    );
    select(&mut session, "c");
    assert!(
        !session.can_replace(&sensor.pick),
        "a shape shows no sensor"
    );
    select(&mut session, "-");
    assert!(!session.can_replace(&sensor.pick));
}

#[test]
fn a_table_takes_a_plugin_sensor_only() {
    let mut pick = match &leaf(&tree(), "Free Space").content {
        TreeContent::Sensor(sensor) => sensor.pick.clone(),
        _ => panic!("a sensor"),
    };
    pick.key = SensorKey::Libre("/cpu/0".to_owned());
    let mut session = session("b:table");
    select(&mut session, "b");
    assert!(!session.can_replace(&pick));
}
