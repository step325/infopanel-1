//! Fakes that stand in for the hardware in the tests.

mod bulk;
mod clock;
mod device;
mod enumerator;
mod hid;
mod journal;
mod lifecycle;
mod opener;
mod scsi;
mod serial;
mod state;

use std::sync::{Mutex, MutexGuard, PoisonError};

pub use clock::FakeClock;
pub use device::FakeDevice;
pub use enumerator::FakeEnumerator;
pub use journal::{Operation, Record};
pub use opener::{FakeOpener, Opening};

/// A test that panicked while holding the lock must not hide its own failure.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
