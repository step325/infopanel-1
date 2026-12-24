//! The window thread: a message loop that turns what Windows says into calls of the
//! [`Engine`]. A call of the system made by the engine can send a message back at once,
//! so the messages are queued and taken one at a time.

mod desktop;
mod dib;
mod input;
mod layered;
mod procedure;
mod setup;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, MSG, PostMessageW, PostQuitMessage, SetTimer,
    TranslateMessage, WM_APP,
};

use self::desktop::Win32Desktop;
use crate::{Command, Engine, KeyEvent, Listener, PointerInput, Ready};

/// The shortest period of a timer: the sources set the pace of the frames.
const TICK_MILLISECONDS: u32 = 10;

const TIMER: usize = 1;

/// What a window procedure saw.
enum Raw {
    Commands,
    Tick,
    Monitors,
    WorkArea,
    Pointer(HWND, PointerInput),
    CaptureLost(HWND),
    Key(HWND, KeyEvent),
    Close(HWND),
    CloseAsked,
}

/// What the thread keeps between messages.
struct Runtime {
    engine: Engine<Win32Desktop>,
    commands: Receiver<Command>,
    /// The hidden window that gets the commands, the timer and the display changes.
    controller: HWND,
    started: Instant,
    ticking: bool,
}

thread_local! {
    static RUNTIME: RefCell<Option<Runtime>> = const { RefCell::new(None) };
    static INBOX: RefCell<VecDeque<Raw>> = const { RefCell::new(VecDeque::new()) };
}

impl Runtime {
    fn handle(&mut self, raw: Raw) {
        let now = self.started.elapsed();
        let engine = &mut self.engine;
        match raw {
            Raw::CloseAsked => engine.close_asked(),
            Raw::Commands => {
                while let Ok(command) = self.commands.try_recv() {
                    if !engine.apply(command) {
                        // SAFETY: ends the loop of this thread.
                        unsafe { PostQuitMessage(0) };
                        break;
                    }
                }
            }
            Raw::Tick => engine.tick(now),
            Raw::Monitors => engine.monitors_changed(),
            Raw::WorkArea => engine.work_area_changed(),
            Raw::Pointer(window, input) => {
                if let Some(id) = engine.desktop().id_of(window) {
                    engine.pointer(id, input, now);
                }
            }
            Raw::CaptureLost(window) => {
                if let Some(id) = engine.desktop().id_of(window) {
                    engine.capture_lost(id, now);
                }
            }
            Raw::Key(window, event) => {
                if let Some(id) = engine.desktop().id_of(window) {
                    engine.key(id, event);
                }
            }
            Raw::Close(window) => {
                if let Some(id) = engine.desktop().id_of(window) {
                    engine.closed_by_user(id);
                }
            }
        }
        self.pace();
    }

    /// Runs the timer only while there is a window to draw.
    fn pace(&mut self) {
        let wanted = self.engine.needs_ticks();
        if wanted == self.ticking {
            return;
        }
        // SAFETY: the controller is a window of this thread.
        let done = unsafe {
            match wanted {
                true => SetTimer(self.controller, TIMER, TICK_MILLISECONDS, None) != 0,
                false => KillTimer(self.controller, TIMER) != 0,
            }
        };
        if done {
            self.ticking = wanted;
        }
    }
}

/// Queues what a window procedure saw, and handles the queue unless that is being done
/// further down the stack.
fn post(raw: Raw) {
    INBOX.with(|inbox| inbox.borrow_mut().push_back(raw));
    RUNTIME.with(|runtime| {
        let Ok(mut runtime) = runtime.try_borrow_mut() else {
            return;
        };
        let Some(runtime) = runtime.as_mut() else {
            return;
        };
        while let Some(next) = INBOX.with(|inbox| inbox.borrow_mut().pop_front()) {
            // A panic must not cross into Windows, which ends the process. The panic
            // hook of the program has reported it; the original logs it and goes on
            // (`DisplayWindowManager.cs:36-40`).
            let _ = catch_unwind(AssertUnwindSafe(|| runtime.handle(next)));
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

/// The body of the window thread.
pub(crate) fn run(listener: Box<dyn Listener>, commands: Receiver<Command>, ready: Ready) {
    let controller = match setup::prepare() {
        Ok(controller) => controller,
        Err(error) => return ready.failed(error),
    };
    let engine = Engine::new(Win32Desktop::new(), listener);
    RUNTIME.with(|runtime| {
        *runtime.borrow_mut() = Some(Runtime {
            engine,
            commands,
            controller,
            started: Instant::now(),
            ticking: false,
        });
    });
    // A window handle is not `Send`; its number is, and posting to it is thread safe.
    let address = controller as isize;
    let listening = ready.up(Box::new(move || {
        // SAFETY: a post to a window that is gone only fails.
        unsafe { PostMessageW(address as HWND, WM_APP, 0, 0) };
    }));
    // The program gave up waiting: without it no command, not even to quit, would come.
    if listening {
        message_loop();
    }
    let runtime = RUNTIME.with(|runtime| runtime.borrow_mut().take());
    drop(runtime);
    setup::remove(controller);
}
