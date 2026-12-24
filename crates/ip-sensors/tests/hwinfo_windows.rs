//! The real Win32 source against a shared memory made by the test itself. Run with
//! `cargo xwin test`: under Wine it proves the calls, not HWiNFO nor real Windows.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

mod common;

use std::ptr;
use std::sync::Arc;

use common::monitor::{LOCAL, now};
use common::pc;
use ip_sensors::SensorStore;
use ip_sensors::hwinfo::{CodePage, Memory, MemorySource, Monitor, OpenError, WindowsSource};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_WRITE, MapViewOfFile, PAGE_READWRITE, UnmapViewOfFile,
};

/// A named shared memory holding `bytes`, gone when dropped.
struct Published(HANDLE);

impl Published {
    fn new(name: &str, bytes: &[u8]) -> Self {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: a new pagefile backed mapping; `wide` is NUL terminated and outlives
        // the call, and the view is at least `bytes.len()` long.
        unsafe {
            let mapping = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                ptr::null(),
                PAGE_READWRITE,
                0,
                bytes.len() as u32,
                wide.as_ptr(),
            );
            assert!(!mapping.is_null());
            let view = MapViewOfFile(mapping, FILE_MAP_WRITE, 0, 0, 0);
            assert!(!view.Value.is_null());
            ptr::copy_nonoverlapping(bytes.as_ptr(), view.Value.cast::<u8>(), bytes.len());
            UnmapViewOfFile(view);
            Self(mapping)
        }
    }
}

impl Drop for Published {
    fn drop(&mut self) {
        // SAFETY: the handle was opened by `new` and is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}

fn name(test: &str) -> String {
    format!("Local\\ip-sensors-{}-{test}", std::process::id())
}

#[test]
fn a_missing_memory_is_missing() {
    let mut source = WindowsSource::with_name(&name("missing"));

    assert!(matches!(source.open(LOCAL), Err(OpenError::Missing)));
}

#[test]
fn the_bytes_published_by_another_handle_are_copied() {
    let bytes = pc("a", 1.0);
    let base = name("copy");
    let _hwinfo = Published::new(&base, &bytes);

    let memory = WindowsSource::with_name(&base).open(LOCAL).unwrap();

    assert_eq!(memory.copy(bytes.len()), bytes);
    assert_eq!(memory.copy(4), bytes[..4]);
    // The view is rounded up to whole pages: asking for more must stop at its end.
    let all = memory.copy(usize::MAX);
    assert!(all.len() >= bytes.len() && all.len() <= bytes.len() + 65_536);
}

#[test]
fn the_monitor_reads_local_and_remote_and_notices_the_close() {
    let base = name("monitor");
    let local = Published::new(&base, &pc("a", 1.0));
    let _remote = Published::new(&format!("{base}_REMOTE_1"), &pc("b", 2.0));
    let store = Arc::new(SensorStore::new());
    let mut monitor = Monitor::new(WindowsSource::with_name(&base), Arc::clone(&store));

    monitor.tick();
    assert_eq!((now(&store, LOCAL), now(&store, 1)), (Some(1.0), Some(2.0)));

    drop(local);
    monitor.tick();
    assert!(!store.snapshot().hwinfo_available());
}

#[test]
fn the_code_page_of_the_system_is_a_supported_one() {
    let source = WindowsSource::new();

    assert!(CodePage::from_number(source.code_page_number()).is_some());
    let computer = std::env::var("COMPUTERNAME").unwrap();
    assert_eq!(source.private_names(), [computer]);
}
