//! Synthetic mouse and keyboard, as real input goes through the system.

use std::mem;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SetCursorPos;

use super::system::settle;

pub const DELETE: u16 = 0x2E;
const ALT: u16 = 0x12;
const F4: u16 = 0x73;

fn send(input: INPUT) {
    // SAFETY: one input of the size given.
    let sent = unsafe { SendInput(1, &input, mem::size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1);
    settle();
}

fn mouse(flags: u32) {
    let mi = MOUSEINPUT {
        dx: 0,
        dy: 0,
        mouseData: 0,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    };
    send(INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi },
    });
}

fn pointer_to((x, y): (i32, i32)) {
    // SAFETY: two numbers.
    unsafe { SetCursorPos(x, y) };
    mouse(MOUSEEVENTF_MOVE);
}

/// Press at `from`, move to `to`, let go.
pub fn drag(from: (i32, i32), to: (i32, i32)) {
    pointer_to(from);
    mouse(MOUSEEVENTF_LEFTDOWN);
    pointer_to(to);
    mouse(MOUSEEVENTF_LEFTUP);
}

fn button(code: u16, flags: u32) {
    let ki = KEYBDINPUT {
        wVk: code,
        wScan: 0,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    };
    send(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki },
    });
}

pub fn tap(code: u16) {
    button(code, 0);
    button(code, KEYEVENTF_KEYUP);
}

pub fn alt_f4() {
    button(ALT, 0);
    tap(F4);
    button(ALT, KEYEVENTF_KEYUP);
}
