//! The hidden window of the system thread and its message loop. It is a top level
//! window, not a message only one: power, session and taskbar messages are sent to all
//! top level windows.
//!
//! Windows may send a message while this thread waits for another program, as it does to
//! show the icon, and the menu runs a loop of its own. So the router, the icon and the
//! listener are lent separately, each only for as long as it is used, and the icon is not
//! lent while the shell is called.
//!
//! The shell may be slow, as Explorer at logon, so the thread says it has started before
//! it asks the shell for anything.

mod hotkeys;
mod icon;
mod menu;
mod procedure;
mod window;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::mpsc::Receiver;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, PostMessageW, TranslateMessage,
};

use self::icon::Icon;
use super::{SystemCommand, SystemListener, SystemOptions, SystemReady};
use crate::error::system;
use crate::{Router, SystemEvent};

thread_local! {
    static ROUTER: RefCell<Router> = RefCell::default();
    static ICON: RefCell<Option<Icon>> = const { RefCell::new(None) };
    static COMMANDS: RefCell<Option<Receiver<SystemCommand>>> = const { RefCell::new(None) };
    static LISTENER: RefCell<Option<SystemListener>> = const { RefCell::new(None) };
    static PENDING: RefCell<VecDeque<SystemEvent>> = const { RefCell::new(VecDeque::new()) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Tells the listener, and those told meanwhile, unless it is being told further down
/// the stack, which then does it.
fn tell(event: SystemEvent) {
    PENDING.with(|pending| pending.borrow_mut().push_back(event));
    LISTENER.with(|listener| {
        let Ok(mut listener) = listener.try_borrow_mut() else {
            return;
        };
        let Some(listener) = listener.as_mut() else {
            return;
        };
        while let Some(next) = PENDING.with(|pending| pending.borrow_mut().pop_front()) {
            // A panic must not cross into Windows; the hook of the program reports it.
            let _ = catch_unwind(AssertUnwindSafe(|| listener(next)));
        }
    });
}

fn message_loop() {
    let mut message = MSG::default();
    // SAFETY: `message` is written by the first call and read by the others.
    unsafe {
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// The body of the system thread.
pub(super) fn run(
    options: SystemOptions,
    listener: SystemListener,
    commands: Receiver<SystemCommand>,
    ready: SystemReady,
) {
    let window = match window::create() {
        Ok(window) => window,
        Err(source) => return ready.failed(system("create the system window")(source)),
    };
    COMMANDS.set(Some(commands));
    LISTENER.set(Some(listener));
    TASKBAR_CREATED.set(window::watch_taskbar(window));
    if let Some(file) = options.icon {
        let icon = Icon::new(window, &options.tooltip, file, ready.icon_flag());
        ICON.set(Some(icon));
        // Posted before `up`, so it is ahead of any command: a notification asked right
        // after the start finds the icon there.
        // SAFETY: a window of this thread; a message without pointers.
        unsafe { PostMessageW(window, procedure::ICON_DUE, 0, 0) };
    }
    // A window handle is not `Send`; its number is, and posting to it is thread safe.
    let address = window as isize;
    let listening = ready.up(Box::new(move || {
        // SAFETY: a post to a window that is gone only fails.
        unsafe { PostMessageW(address as _, procedure::COMMANDS_WAITING, 0, 0) };
    }));
    // The program gave up waiting: without it no command, not even to quit, would come.
    if listening {
        message_loop();
    }
    hotkeys::unregister(window);
    drop(ICON.take());
    window::destroy(window);
    drop(LISTENER.take());
}

/// What the system said about the last call that failed.
fn last_error() -> io::Error {
    io::Error::last_os_error()
}
