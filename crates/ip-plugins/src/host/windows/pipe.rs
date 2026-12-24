//! The server end of a named pipe, with overlapped I/O and a limit on each wait.

use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::ptr;
use std::sync::Arc;
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NO_DATA, ERROR_PIPE_CONNECTED,
    ERROR_PIPE_NOT_CONNECTED, INVALID_HANDLE_VALUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, PIPE_ACCESS_DUPLEX, ReadFile, WriteFile,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows_sys::Win32::System::Threading::WaitForMultipleObjects;

use self::operation::Operation;
use super::security::{Security, wide};

mod operation;

pub(super) use operation::milliseconds;

/// Size of the buffers of the pipe, in each direction.
const BUFFER: u32 = 64 * 1024;

/// Longest a request waits for a host that has stopped reading.
const WRITE_LIMIT: Duration = Duration::from_secs(5);

/// A pipe waiting for its only client.
pub(super) struct Server(OwnedHandle);

impl Server {
    /// Creates `\\.\pipe\{name}`: one instance, local clients only.
    pub(super) fn create(name: &str, security: &Security) -> io::Result<Self> {
        let path = wide(&format!(r"\\.\pipe\{name}"));
        let access = PIPE_ACCESS_DUPLEX | FILE_FLAG_OVERLAPPED | FILE_FLAG_FIRST_PIPE_INSTANCE;
        let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
        let attributes = security.attributes()?;
        // SAFETY: `path` ends with a zero, and `attributes` with the descriptor it points
        // to live until the call returns.
        let handle = unsafe {
            CreateNamedPipeW(
                path.as_ptr(),
                access,
                mode,
                1,
                BUFFER,
                BUFFER,
                0,
                &attributes,
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new handle that nothing else owns.
        Ok(Self(unsafe { OwnedHandle::from_raw_handle(handle) }))
    }

    /// Waits for a client, or for `process` to end, at most `limit`.
    pub(super) fn accept(&self, process: RawHandle, limit: Duration) -> io::Result<()> {
        let pipe = self.0.as_raw_handle();
        let mut operation = Operation::new()?;
        // SAFETY: the handle is open and `operation` is not moved nor freed before the
        // connection has completed or has been cancelled, below.
        let connected = unsafe { ConnectNamedPipe(pipe, operation.overlapped()) };
        match io::Error::last_os_error()
            .raw_os_error()
            .map(i32::cast_unsigned)
        {
            _ if connected != 0 => return Ok(()),
            Some(ERROR_PIPE_CONNECTED) => return Ok(()),
            Some(ERROR_IO_PENDING) => {}
            _ => return Err(io::Error::last_os_error()),
        }
        let handles = [operation.event(), process];
        // SAFETY: two open handles, and their count.
        let waited = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, milliseconds(limit)) };
        if waited == WAIT_OBJECT_0 {
            return operation.result(pipe).map(drop);
        }
        operation.cancel(pipe);
        Err(if waited == WAIT_OBJECT_0 + 1 {
            io::Error::other("the host ended before connecting")
        } else {
            io::Error::new(io::ErrorKind::TimedOut, "the host did not connect in time")
        })
    }

    /// Process id of the client.
    pub(super) fn client_id(&self) -> io::Result<u32> {
        let mut id = 0;
        // SAFETY: an open pipe handle and a place for one number.
        let read = unsafe { GetNamedPipeClientProcessId(self.0.as_raw_handle(), &raw mut id) };
        if read == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(id)
    }

    /// The two directions of the connected pipe, which closes when both are dropped.
    pub(super) fn split(self) -> io::Result<(Reader, Writer)> {
        let pipe = Arc::new(self.0);
        let reader = Reader(pipe.clone(), Operation::new()?);
        Ok((reader, Writer(pipe, Operation::new()?)))
    }
}

pub(super) struct Reader(Arc<OwnedHandle>, Operation);

impl Read for Reader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let pipe = self.0.as_raw_handle();
        let length = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
        let target = buffer.as_mut_ptr();
        // SAFETY: `buffer` and the operation stay borrowed until `complete` returns, which
        // is only once Windows is done with them.
        let started =
            unsafe { ReadFile(pipe, target, length, ptr::null_mut(), self.1.overlapped()) };
        match self.1.complete(pipe, started, None) {
            Err(error) if is_closed(&error) => Ok(0),
            read => read,
        }
    }
}

pub(super) struct Writer(Arc<OwnedHandle>, Operation);

impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let pipe = self.0.as_raw_handle();
        let length = u32::try_from(data.len()).unwrap_or(u32::MAX);
        // SAFETY: as for the reading: `data` outlives the operation.
        let started = unsafe {
            WriteFile(
                pipe,
                data.as_ptr(),
                length,
                ptr::null_mut(),
                self.1.overlapped(),
            )
        };
        self.1.complete(pipe, started, Some(WRITE_LIMIT))
    }

    /// Nothing is held here; `FlushFileBuffers` would wait for the host to read.
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Whether the error only says that the host has closed its end.
fn is_closed(error: &io::Error) -> bool {
    let code = error.raw_os_error().map(i32::cast_unsigned);
    matches!(
        code,
        Some(ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED | ERROR_NO_DATA)
    )
}
