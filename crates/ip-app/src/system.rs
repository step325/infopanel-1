//! What only this crate asks of the system: the language and the local time of the user,
//! the end of the console and a message box for who started the program with a double
//! click.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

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

/// Calls `asked` when the console asks the program to end: Ctrl+C, or its window closed,
/// or the session ending. It is told whether the process is ended as soon as it
/// returns. Elsewhere than on Windows nothing is done: the system ends the program.
pub(crate) fn on_console_end(asked: impl Fn(bool) + Send + Sync + 'static) {
    #[cfg(windows)]
    windows::on_console_end(Box::new(asked));
    #[cfg(not(windows))]
    drop(asked);
}

/// Shows an error in a box on Windows; elsewhere the console has it already.
pub(crate) fn notify(message: &str) {
    #[cfg(windows)]
    windows::notify(message);
    #[cfg(not(windows))]
    let _ = message;
}
