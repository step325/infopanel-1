//! What only this crate asks of the system: the language and the local time of the user,
//! the end of the console, a message box for who started the program with a double
//! click and the process of a program that does not answer.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

use crate::takeover::OtherProgram;

/// This program, as a second start that finds it not answering looks for it. There is
/// no box to ask the user with but on Windows: elsewhere nothing is ever found.
pub(crate) struct ThisProgram;

#[cfg(windows)]
impl OtherProgram for ThisProgram {
    type Process = std::os::windows::io::OwnedHandle;

    fn find(&self, number: u32) -> Option<Self::Process> {
        windows::process::find(number)
    }

    fn ask(&self, number: u32) -> bool {
        windows::process::ask(number)
    }

    fn end(&self, process: Self::Process) -> bool {
        windows::process::end(&process)
    }
}

#[cfg(not(windows))]
impl OtherProgram for ThisProgram {
    type Process = ();

    fn find(&self, _number: u32) -> Option<()> {
        None
    }

    fn ask(&self, _number: u32) -> bool {
        false
    }

    fn end(&self, (): ()) -> bool {
        false
    }
}

/// The locale of the user with the choices made in the settings of Windows; `None` if
/// the system does not tell it.
#[cfg(windows)]
pub(crate) fn user_locale(name: &str) -> Option<crate::locale::system::FromSystem> {
    windows::locale::of_user(name)
}

/// The name of the language of the user, `it-IT` or `it_IT.UTF-8`.
pub(crate) fn language() -> String {
    #[cfg(windows)]
    {
        windows::language()
    }
    #[cfg(not(windows))]
    {
        let set = |name| std::env::var(name).ok().filter(|value| !value.is_empty());
        set("LC_ALL").or_else(|| set("LANG")).unwrap_or_default()
    }
}

/// The local time, as `DateTime.Now` reads it.
#[cfg(windows)]
pub(crate) fn local_time() -> crate::clock::Moment {
    windows::local_time()
}

/// The local time of the moment `at`; `None` if the system cannot say.
#[cfg(windows)]
pub(crate) fn local_time_of(at: std::time::SystemTime) -> Option<crate::clock::Moment> {
    windows::local_time_of(at)
}

/// The hook of the messages of the main window (`ip_ui::run`).
#[cfg(windows)]
pub(crate) fn event_loop_hook(
    keyboard: crate::hook::Keyboard,
    mail: crate::mail::Mail,
) -> ip_ui::EventLoopBuilderHook {
    use winit::platform::windows::EventLoopBuilderExtWindows;

    Box::new(move |builder| {
        let hook = windows::hook::message_hook(keyboard, move || mail.wake());
        builder.with_msg_hook(hook);
    })
}

/// Calls `asked` when the console asks the program to end: Ctrl+C, or its window closed,
/// or the session ending. It is told whether the process is ended as soon as it
/// returns. Elsewhere than on Windows nothing is done: the system ends the program.
pub(crate) fn on_console_end(asked: impl Fn(bool) + Send + Sync + 'static) {
    #[cfg(windows)]
    windows::on_console_end(Box::new(asked));
    #[cfg(not(windows))]
    drop(asked);
}

/// Whether a console that has `processes` processes is to be left: it is, when it was
/// opened for this program alone, as with a double click, a shortcut or the task of the
/// start with Windows. A terminal has at least its shell beside. None is no console.
#[cfg(any(windows, test))]
fn leaves_console(processes: u32) -> bool {
    processes == 1
}

/// Leaves a console opened for this program alone, which would stay on the screen as a
/// black window that ends the program when closed. For the run with the main window:
/// the commands write to the console.
pub(crate) fn leave_own_console() {
    #[cfg(windows)]
    windows::console::leave_own();
}

/// Shows an error in a box on Windows; elsewhere the console has it already.
pub(crate) fn notify(message: &str) {
    #[cfg(windows)]
    windows::notify(message);
    #[cfg(not(windows))]
    let _ = message;
}

#[cfg(test)]
mod tests {
    use super::leaves_console;

    #[test]
    fn only_a_console_of_this_program_alone_is_left() {
        let asked = [0, 1, 2, 5].map(leaves_console);
        assert_eq!(asked, [false, true, false, false]);
    }
}
