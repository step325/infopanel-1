//! Lines recorded from the C# serializer of the helper (`tools/oracle/libre`), and what a
//! session makes of them.
// Each test binary uses only part of this module.
#![allow(dead_code)]

use ip_sensors::libre::Session;
use ip_sensors::{BlockKey, Numbers, Reading, SensorId, SensorStore, Value};

pub const PROTOCOL: &str = include_str!("../data/libre_protocol.jsonl");

/// One recorded line, by position: 0 hello, 1 catalog 1, 2 values 1, 3 catalog 2,
/// 4 values 2, 5 error.
pub fn line(at: usize) -> &'static str {
    PROTOCOL.lines().nth(at).unwrap()
}

pub fn fed(lines: &[&str]) -> (Session, SensorStore) {
    let (mut session, store) = (Session::default(), SensorStore::new());
    for text in lines {
        session.handle(text, &store);
    }
    (session, store)
}

pub fn published(store: &SensorStore) -> Vec<(String, Reading)> {
    let snapshot = store.snapshot();
    let block = snapshot.block(&BlockKey::Libre);
    block
        .map(|(id, reading)| match id {
            SensorId::Libre(id) => (id.to_string(), reading.clone()),
            other => panic!("not a Libre id: {other:?}"),
        })
        .collect()
}

pub fn numbers(reading: &Reading) -> Numbers {
    match reading.value {
        Value::Number(numbers) => numbers,
        _ => panic!("not a number: {reading:?}"),
    }
}
