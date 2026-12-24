//! What only Windows needs: no console window beside a program that has none.

use std::os::windows::process::CommandExt;
use std::process::Command;

/// `CREATE_NO_WINDOW` of the Win32 `CreateProcess` flags.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub(super) fn hide_console(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}
