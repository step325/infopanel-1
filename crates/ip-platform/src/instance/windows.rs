//! A named auto reset event, as `WpfSingleInstance.cs`: whoever creates it runs, who
//! finds it sets it. A request made before anyone waits stays set until someone does. A
//! second event, set when the window was shown, answers.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CreateEventW, INFINITE, ResetEvent, SetEvent, WaitForMultipleObjects, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

use super::{Answer, Ask, Asking, STEP, instance_name, recorded_process, serve, wait_for};
use crate::PlatformError;
use crate::error::system;

pub(super) enum Found {
    Free(Held),
    Taken(Answer),
}

#[derive(Debug)]
pub(super) struct Held {
    // The only lasting handle: it is what holds the claim.
    show: Arc<OwnedHandle>,
    shown: OwnedHandle,
}

#[derive(Debug)]
pub(super) struct Listener {
    ending: Arc<AtomicBool>,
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

fn reset(event: &OwnedHandle) {
    // SAFETY: the handle is open for as long as it is borrowed.
    unsafe { ResetEvent(event.as_raw_handle()) };
}

/// Waits up to `limit` for `event` to be set.
fn signalled(event: &OwnedHandle, limit: Duration) -> bool {
    let limit = u32::try_from(limit.as_millis()).unwrap_or(INFINITE - 1);
    // SAFETY: the handle is open for as long as it is borrowed.
    unsafe { WaitForSingleObject(event.as_raw_handle(), limit) == WAIT_OBJECT_0 }
}

fn wide(name: &str) -> Vec<u16> {
    name.encode_utf16().chain([0]).collect()
}

/// Takes the claim, or asks its holder for the window and waits up to `wait` for the
/// answer, looking all along whether the holder has ended. Another holder is asked too.
pub(super) fn claim(data: &Path, wait: Duration) -> Result<Found, PlatformError> {
    let name = format!("Local\\{}", instance_name(data));
    let (claimed, answered) = (wide(&name), wide(&format!("{name}-shown")));
    let failed = || system("claim the data folder");
    let until = Instant::now() + wait;
    let mut asking = Asking::default();
    loop {
        let (show, existed) = match event(Some(&claimed), false) {
            // It runs with more rights than this start: it cannot be asked.
            Err(error) if error.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) => {
                return Ok(Found::Taken(Answer::Unreachable));
            }
            found => found.map_err(failed())?,
        };
        // Manual reset: every start waiting for an answer sees it.
        let (shown, _) = event(Some(&answered), true).map_err(failed())?;
        if !existed {
            reset(&shown);
            let show = Arc::new(show);
            return Ok(Found::Free(Held { show, shown }));
        }
        let next = asking.of(recorded_process(data));
        if next != Ask::Wait && !ask(&show, &shown, next == Ask::First) {
            return Ok(Found::Taken(Answer::Unreachable));
        }
        // Not held while waiting, so that the end of the holder is seen.
        drop(show);
        let left = until.saturating_duration_since(Instant::now());
        if signalled(&shown, left.min(STEP)) {
            return Ok(Found::Taken(Answer::Shown));
        }
        if left.is_zero() {
            return Ok(Found::Taken(Answer::Silent));
        }
    }
}

fn ask(show: &OwnedHandle, shown: &OwnedHandle, first: bool) -> bool {
    // This process was just started by the user, so it may hand the right to come to the
    // front to the one that runs. Refused: the window only flashes.
    // SAFETY: takes a process id and touches no memory.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    // The answer to an earlier start is not one to this; that of a new holder is.
    if first {
        reset(shown);
    }
    set(show)
}

/// Waits until `stop` or `show` is set; true for `show`. `stop` wins when both are. A
/// failed wait also ends the listener, which `Instance::listening` then tells.
fn asked(stop: &OwnedHandle, show: &Weak<OwnedHandle>) -> bool {
    // Gone once the claim is dropped.
    let Some(show) = show.upgrade() else {
        return false;
    };
    let handles = [stop.as_raw_handle(), show.as_raw_handle()];
    // SAFETY: two open handles, borrowed for the whole wait.
    let woken = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) };
    woken == WAIT_OBJECT_0 + 1
}

impl Held {
    pub(super) fn listen(
        &self,
        mut show: Box<dyn FnMut() -> bool + Send>,
    ) -> Result<Listener, PlatformError> {
        let failed = || system("listen for other starts");
        let (stop, _) = event(None, true).map_err(failed())?;
        let stopped = stop.try_clone().map_err(failed())?;
        let answer = self.shown.try_clone().map_err(failed())?;
        // Weak: while `show` runs, the thread must not keep the claim alive.
        let request = Arc::downgrade(&self.show);
        let ending = Arc::new(AtomicBool::new(false));
        let over = Arc::clone(&ending);
        let thread = thread::Builder::new()
            .spawn(move || {
                while asked(&stopped, &request) {
                    if serve(&mut *show, &over) {
                        set(&answer);
                    }
                }
            })
            .map_err(failed())?;
        Ok(Listener {
            ending,
            stop,
            thread: Some(thread),
        })
    }
}

impl Listener {
    pub(super) fn is_alive(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.ending.store(true, Ordering::SeqCst);
        // A listener that cannot be told to stop must not be waited for.
        if set(&self.stop) {
            wait_for(self.thread.take());
        }
    }
}
