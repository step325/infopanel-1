//! The console of the process, left when it is only of this program.

use std::ptr;

use windows_sys::Win32::System::Console::{
    FreeConsole, GetConsoleMode, GetConsoleProcessList, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE,
    STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
};

use crate::system::leaves_console;

/// Whether the standard handle `which` leads to a console.
fn of_the_console(which: STD_HANDLE) -> bool {
    let mut mode = 0;
    // SAFETY: a handle of the process, or none, which the call refuses; `mode` is
    // written by the call.
    unsafe { GetConsoleMode(GetStdHandle(which), &mut mode) != 0 }
}

pub(in crate::system) fn leave_own() {
    let mut numbers = [0_u32; 2];
    // SAFETY: the buffer is as long as the count given.
    let processes = unsafe { GetConsoleProcessList(numbers.as_mut_ptr(), 2) };
    if !leaves_console(processes) {
        return;
    }
    // Asked while the console is there.
    let standard = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
    let gone = standard.map(|which| of_the_console(which).then_some(which));
    // SAFETY: takes nothing.
    if unsafe { FreeConsole() } == 0 {
        return;
    }
    // The number of a closed handle may be given to a file opened later, which would
    // then receive what is written to the console: no handle is left in its place.
    for which in gone.into_iter().flatten() {
        // SAFETY: a null handle says there is none; redirected ones are not touched.
        unsafe { SetStdHandle(which, ptr::null_mut()) };
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    use windows_sys::Win32::System::Console::GetConsoleProcessList;
    use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;

    use super::leave_own;
    use crate::logging::{Level, Log};

    /// How many processes the console of this one has; none without a console.
    fn processes() -> u32 {
        let mut numbers = [0_u32; 2];
        // SAFETY: the buffer is as long as the count given.
        unsafe { GetConsoleProcessList(numbers.as_mut_ptr(), 2) }
    }

    /// Runs only as the other process of the test below, with a console of its own.
    #[test]
    #[ignore = "a process for another test to start: it leaves its console"]
    fn leaves_its_console_and_goes_on_writing() {
        assert_eq!(processes(), 1);
        leave_own();
        assert_eq!(processes(), 0);
        // With no console nothing that is written ends the program.
        drop(writeln!(std::io::stdout(), "out"));
        drop(writeln!(std::io::stderr(), "err"));
        let log = Log::silent().echoing(Level::Info);
        log.info("test", "a line");
        log.settle(std::time::Duration::from_secs(1));
    }

    #[test]
    fn a_console_of_its_own_is_left() {
        let name = "system::windows::console::tests::leaves_its_console_and_goes_on_writing";
        let Ok(own) = std::env::current_exe() else {
            unreachable!("the test has a file");
        };
        let done = Command::new(own)
            .args([name, "--exact", "--ignored"])
            .creation_flags(CREATE_NEW_CONSOLE)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .output();
        let Ok(done) = done else {
            unreachable!("the test can be run again");
        };
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
    }
}
