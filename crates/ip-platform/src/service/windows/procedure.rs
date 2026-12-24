//! The messages of the window and the carrying out of what the router says.

use std::panic::{AssertUnwindSafe, catch_unwind};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, EndMenu, KillTimer, PostQuitMessage, SetTimer, WM_APP, WM_CLOSE, WM_ENDSESSION,
    WM_HOTKEY, WM_POWERBROADCAST, WM_QUERYENDSESSION, WM_TIMER,
};

use super::icon::{self, Icon};
use super::{COMMANDS, ICON, ROUTER, TASKBAR_CREATED, hotkeys, menu, tell};
use crate::service::SystemCommand;
use crate::{Effect, RESUME_DELAY, Signal, SystemEvent};

/// Commands wait in the channel.
pub(super) const COMMANDS_WAITING: u32 = WM_APP;
/// The message of the icon.
pub(super) const ICON_MESSAGE: u32 = WM_APP + 1;
/// The icon is to be shown for the first time.
pub(super) const ICON_DUE: u32 = WM_APP + 2;

const RESUME_TIMER: usize = 1;
const ICON_TIMER: usize = 2;
/// The wait before the icon is tried again, as when Explorer is not up yet at logon.
const ICON_RETRY_MILLISECONDS: u32 = 2000;

/// Adds the icon, or tries again later if the shell does not take it.
pub(super) fn show_icon(window: HWND) {
    // The borrow ends here: a `TaskbarCreated` handled during the call asks again.
    let Some(addition) = ICON.with(|icon| icon.borrow_mut().as_mut().map(Icon::addition)) else {
        return;
    };
    let number = addition.number();
    let added = addition.send();
    let settle = |icon: &Icon| icon.settle(number, added);
    // A newer addition made during the call has set the flag and the timer already.
    let Some(changed) = ICON.with(|icon| icon.borrow().as_ref().and_then(settle)) else {
        return;
    };
    // SAFETY: a window of this thread; a timer that is not there only fails.
    unsafe {
        if added {
            KillTimer(window, ICON_TIMER);
        } else {
            SetTimer(window, ICON_TIMER, ICON_RETRY_MILLISECONDS, None);
        }
    }
    if changed {
        tell(SystemEvent::IconShown(added));
    }
}

fn carry_out(window: HWND, effect: Effect) {
    match effect {
        Effect::Tell(event) => tell(event),
        Effect::ShowMenu => {
            if let Some(id) = menu::choose(window) {
                act(window, Signal::Chosen(id));
            }
        }
        Effect::AddIcon => show_icon(window),
        Effect::ResumeLater => {
            let wait = u32::try_from(RESUME_DELAY.as_millis()).unwrap_or(u32::MAX);
            // SAFETY: a window of this thread.
            unsafe { SetTimer(window, RESUME_TIMER, wait, None) };
        }
        // SAFETY: a window of this thread; a timer that is not there only fails.
        Effect::CancelResume => unsafe {
            KillTimer(window, RESUME_TIMER);
        },
    }
}

fn act(window: HWND, signal: Signal) {
    let effects = ROUTER.with(|router| router.borrow_mut().route(signal));
    for effect in effects {
        carry_out(window, effect);
    }
}

fn next_command() -> Option<SystemCommand> {
    COMMANDS.with(|commands| commands.borrow().as_ref()?.try_recv().ok())
}

/// Without an icon nothing is shown. Nothing stays lent during the call to the shell.
fn notify(title: &str, text: &str) {
    let made = |icon: &Icon| icon.notification(title, text);
    if let Some(data) = ICON.with(|icon| icon.borrow().as_ref().map(made)) {
        icon::show_notification(&data);
    }
}

fn run_commands(window: HWND) {
    while let Some(command) = next_command() {
        match command {
            SystemCommand::Hotkeys(wanted) => {
                let refused = hotkeys::register(window, wanted);
                tell(SystemEvent::HotkeysRegistered(refused));
            }
            SystemCommand::Notify { title, text } => notify(&title, &text),
            // SAFETY: closes an open menu, whose loop would hold the quit, and ends the
            // loop of this thread.
            SystemCommand::Quit => unsafe {
                EndMenu();
                PostQuitMessage(0);
            },
        }
    }
}

fn timer(window: HWND, which: usize) {
    if which == ICON_TIMER {
        show_icon(window);
    } else {
        // SAFETY: a window of this thread.
        unsafe { KillTimer(window, which) };
        act(window, Signal::ResumeDue);
    }
}

/// The answer to a message of ours; `None` leaves it to the system.
fn handle(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    match message {
        COMMANDS_WAITING => run_commands(window),
        ICON_DUE => show_icon(window),
        ICON_MESSAGE => act(window, Signal::Tray(lparam as u32 & 0xffff)),
        WM_HOTKEY => act(window, Signal::Hotkey(wparam as i32)),
        WM_TIMER => timer(window, wparam),
        // Windows waits for the answer: the program is told before it is given.
        WM_POWERBROADCAST => {
            act(window, Signal::Power(wparam));
            return Some(1);
        }
        WM_QUERYENDSESSION => return Some(1),
        // The process may be ended as soon as this returns.
        WM_ENDSESSION => act(window, Signal::SessionEnd(wparam != 0)),
        // `taskkill` asks every window to close: the program ends from its own window.
        WM_CLOSE => {}
        _ if message != 0 && message == TASKBAR_CREATED.get() => {
            act(window, Signal::TaskbarCreated);
        }
        _ => return None,
    }
    Some(0)
}

pub(super) unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let handled = catch_unwind(AssertUnwindSafe(|| handle(window, message, wparam, lparam)));
    match handled {
        Ok(Some(answer)) => answer,
        // SAFETY: the arguments are those Windows gave.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}
