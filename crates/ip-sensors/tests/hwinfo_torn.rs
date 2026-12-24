//! A copy made while HWiNFO was writing is not believed. Deduced: the C# program does not
//! synchronise with the writer at all.

#![allow(clippy::unwrap_used)]

mod common;

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use common::monitor::{LOCAL, now};
use common::sample::Temp;
use common::{pc, put_u32};
use ip_sensors::SensorStore;
use ip_sensors::hwinfo::{
    Memory, MemorySource, Monitor, OpenError, ReadError, Sample, Uncleaned, save_sample,
};

/// Memory whose poll time changes at each of the first `writes` copies.
struct Busy {
    writes: Rc<Cell<u32>>,
    value: f64,
}

struct BusyMemory {
    writes: Rc<Cell<u32>>,
    value: f64,
}

impl Memory for BusyMemory {
    fn copy(&self, len: usize) -> Vec<u8> {
        let left = self.writes.get();
        let mut bytes = pc("a", self.value);
        put_u32(&mut bytes, 12, left);
        self.writes.set(left.saturating_sub(1));
        bytes.extend(b"what an older group left");
        bytes.truncate(len);
        bytes
    }
}

impl MemorySource for Busy {
    type Memory = BusyMemory;

    fn open(&mut self, remote: i32) -> Result<BusyMemory, OpenError> {
        if remote != LOCAL {
            return Err(OpenError::Missing);
        }
        Ok(BusyMemory {
            writes: Rc::clone(&self.writes),
            value: self.value,
        })
    }
}

fn busy_monitor(writes: u32) -> (Arc<SensorStore>, Monitor<Busy>) {
    let store = Arc::new(SensorStore::new());
    let source = Busy {
        writes: Rc::new(Cell::new(writes)),
        value: 1.0,
    };
    (Arc::clone(&store), Monitor::new(source, store))
}

#[test]
fn a_write_during_the_copy_is_retried_at_once() {
    let (store, mut monitor) = busy_monitor(2);

    monitor.tick();

    assert_eq!(now(&store, LOCAL), Some(1.0));
}

#[test]
fn memory_that_never_holds_still_is_not_published() {
    let (store, mut monitor) = busy_monitor(1000);

    monitor.tick();

    assert!(!store.snapshot().hwinfo_available());
    assert_eq!(monitor.status().local_error, Some(ReadError::Busy));
}

#[test]
fn a_sample_of_a_torn_copy_leaves_out_what_is_after_the_arrays() {
    let file = Temp::new("torn");
    let mut source = Busy {
        writes: Rc::new(Cell::new(1000)),
        value: 1.0,
    };

    save_sample(&mut source, &file.0, Uncleaned::Drop).unwrap();

    let saved = Sample::load(&file.0).unwrap().memories.remove(0).1;
    assert_eq!(saved.len(), pc("a", 1.0).len());
}
