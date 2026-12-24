//! A named auto reset event, as `WpfSingleInstance.cs`: whoever creates it runs, who
//! finds it sets it. A request made before anyone waits stays set until someone does.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr;
use std::thread::{self, JoinHandle};

use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, SetEvent, WaitForMultipleObjects,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

use super::{instance_name, wait_for};
use crate::PlatformError;
use crate::error::system;

pub(super) enum Found {
    Free(Held),
    Taken { asked: bool },
}

#[derive(Debug)]
pub(super) struct Held {
    show: OwnedHandle,
}

#[derive(Debug)]
pub(super) struct Listener {
    stop: OwnedHandle,
    thread: Option<JoinHandle<()>>,
}

/// An event, and whether it was there already. `name` is NUL terminated.
fn event(name: Option<&[u16]>, manual: bool) -> io::Result<(OwnedHandle, bool)> {
    let name = name.map_or(ptr::null(), <[u16]>::as_ptr);
    // SAFETY: `name` is null or NUL terminated and outlives the call.
    let handle = unsafe { CreateEventW(ptr::null(), i32::from(manual), 0, name) };
    let error = io::Error::last_os_error();
    if handle.is_null() {
        return Err(error);
    }
    // SAFETY: a new handle that nothing else owns or closes.
    let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
    let existed = error.raw_os_error() == Some(ERROR_ALREADY_EXISTS as i32);
    Ok((handle, existed))
}

fn set(event: &OwnedHandle) -> bool {
    // SAFETY: the handle is open for as long as it is borrowed.
    unsafe { SetEvent(event.as_raw_handle()) != 0 }
}

pub(super) fn claim(data: &Path) -> Result<Found, PlatformError> {
    let name = format!("Local\\{}", instance_name(data));
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    match event(Some(&name), false) {
        Ok((show, false)) => Ok(Found::Free(Held { show })),
        Ok((show, true)) => {
            // This process was just started by the user, so it may hand the right to
            // come to the front to the one that runs. Refused: the window only flashes.
            // SAFETY: takes a process id and touches no memory.
            unsafe { AllowSetForegroundWindow(ASFW_ANY) };
            Ok(Found::Taken { asked: set(&show) })
        }
        // It runs with more rights than this start: it cannot be asked.
        Err(error) if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) => {
            Ok(Found::Taken { asked: false })
        }
        Err(error) => Err(system("claim the data folder")(error)),
    }
}

/// Waits until `stop` or `show` is set; true for `show`. `stop` wins when both are.
fn asked(stop: &OwnedHandle, show: &OwnedHandle) -> bool {
    let handles = [stop.as_raw_handle(), show.as_raw_handle()];
    // SAFETY: two open handles, borrowed for the whole wait.
    let woken = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
    woken == WAIT_OBJECT_0 + 1
}

impl Held {
    pub(super) fn listen(
        &self,
        mut show: Box<dyn FnMut() + Send>,
    ) -> Result<Listener, PlatformError> {
        let failed = || system("listen for other starts");
        let (stop, _) = event(None, true).map_err(failed())?;
        let stopped = stop.try_clone().map_err(failed())?;
        let request = self.show.try_clone().map_err(failed())?;
        let thread = thread::Builder::new()
            .spawn(move || {
                while asked(&stopped, &request) {
                    show();
                }
            })
            .map_err(failed())?;
        Ok(Listener {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        // A listener that cannot be told to stop must not be waited for.
        if set(&self.stop) {
            wait_for(self.thread.take());
        }
    }
}
