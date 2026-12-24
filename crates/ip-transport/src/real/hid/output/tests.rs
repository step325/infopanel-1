//! The write of Windows against a named pipe in place of the panel: one byte of
//! buffer, so that a report leaves only when the other end reads it.
#![allow(unsafe_code)]

use std::fs::File;
use std::io::Read;
use std::os::windows::io::FromRawHandle;
use std::ptr;
use std::thread;

use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Storage::FileSystem::PIPE_ACCESS_INBOUND;
use windows_sys::Win32::System::Pipes::{CreateNamedPipeW, PIPE_TYPE_BYTE, PIPE_WAIT};

use super::{WRITE_MARGIN, Writer};
use crate::deadline::Guarded;
use crate::{Timeout, TransportError};

const SHORT: Timeout = Timeout::from_millis(300);
const LONG: Timeout = Timeout::from_millis(5000);
/// Data bytes of the longest report.
const OUTPUT: usize = 8;
const STUCK: [u8; 3] = [0x00, 0xaa, 0xaa];
const NEXT: [u8; 3] = [0x00, 0xbb, 0xbb];

/// The end of the panel, and the writer of the other end.
fn panel(name: &str) -> (File, Guarded<Writer>) {
    let path = format!(r"\\.\pipe\ip-transport-{name}-{}", std::process::id());
    let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let mode = PIPE_TYPE_BYTE | PIPE_WAIT;
    // SAFETY: `wide` is zero-terminated and alive; no security attributes.
    let handle = unsafe {
        let name = wide.as_ptr();
        CreateNamedPipeW(name, PIPE_ACCESS_INBOUND, mode, 1, 1, 1, 0, ptr::null())
    };
    assert_ne!(handle, INVALID_HANDLE_VALUE);
    // SAFETY: a handle just created, owned from here by the file alone.
    let end = unsafe { File::from_raw_handle(handle) };
    (end, Guarded::new(Writer::new(&path)))
}

fn send(
    writer: &mut Guarded<Writer>,
    report: [u8; 3],
    timeout: Timeout,
) -> Result<(), TransportError> {
    writer.run_beyond(timeout, WRITE_MARGIN, move |writer| {
        writer.send(&report, OUTPUT, timeout)
    })
}

const NOTHING_LEFT: Result<(), TransportError> = Err(TransportError::Timeout { transferred: 0 });

// As `CancelIo` of HidSharp: a report past its deadline is not left in the system.
#[test]
fn a_report_past_its_deadline_never_reaches_the_panel() {
    let (mut end, mut writer) = panel("cancel");
    assert_eq!(send(&mut writer, STUCK, SHORT), NOTHING_LEFT);
    drop(writer);
    let mut received = [0; OUTPUT + 1];
    // The other end is closed: an error or no byte.
    let length = end.read(&mut received).unwrap_or(0);
    assert_eq!(&received[..length], [0u8; 0]);
}

// The C# sends the init again on the same stream (`TDT:1613-1640`).
#[test]
fn the_report_after_a_deadline_goes_out_alone() {
    let (mut end, mut writer) = panel("again");
    assert_eq!(send(&mut writer, STUCK, SHORT), NOTHING_LEFT);
    let reader = thread::spawn(move || {
        let mut received = [0; OUTPUT + 1];
        end.read_exact(&mut received).map(|()| received)
    });
    assert_eq!(send(&mut writer, NEXT, LONG), Ok(()));
    let received = reader.join().unwrap().unwrap();
    assert_eq!(received, [0x00, 0xbb, 0xbb, 0, 0, 0, 0, 0, 0]);
}
