//! A made up taskbar: a window of class `Shell_TrayWnd` on a thread of its own, which is
//! sent what `Shell_NotifyIconW` asks. Observed under Wine: a `WM_COPYDATA` whose first
//! field is the `NIM_` message.

use std::collections::VecDeque;
use std::ptr;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::NIM_ADD;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowW, GetMessageW, MSG,
    RegisterClassExW, RegisterWindowMessageW, SendMessageW, WM_COPYDATA, WNDCLASSEXW, WS_POPUP,
};

/// No message is waited for.
const NONE: usize = usize::MAX;

static SEEN: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static STALL: AtomicU64 = AtomicU64::new(0);
static RESTART_DURING: AtomicUsize = AtomicUsize::new(NONE);
static ADD_ANSWERS: Mutex<VecDeque<bool>> = Mutex::new(VecDeque::new());

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The `NIM_` messages received, in order.
pub fn seen() -> Vec<usize> {
    SEEN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn forget() {
    SEEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
}

/// The next message is answered only after this long.
pub fn stall_next(time: Duration) {
    STALL.store(time.as_millis() as u64, Ordering::SeqCst);
}

/// The taskbar starts anew while it answers the next message of this kind.
pub fn restart_during(asked: u32) {
    RESTART_DURING.store(asked as usize, Ordering::SeqCst);
}

/// The answers to the next additions, in the order they arrive; then all are taken.
pub fn answer_additions(answers: &[bool]) {
    let mut queue = ADD_ANSWERS.lock().unwrap_or_else(PoisonError::into_inner);
    queue.extend(answers);
}

fn answer(asked: usize) -> bool {
    let mut queue = ADD_ANSWERS.lock().unwrap_or_else(PoisonError::into_inner);
    let next = (asked == NIM_ADD as usize).then(|| queue.pop_front());
    next.flatten().unwrap_or(true)
}

/// Sends `TaskbarCreated` to the system window and waits for it to be handled.
pub fn announce() {
    let (window, message) = (wide("infopanel-rs.system"), wide("TaskbarCreated"));
    // SAFETY: NUL terminated names, and a message without pointers.
    unsafe {
        let target = FindWindowW(window.as_ptr(), ptr::null());
        SendMessageW(target, RegisterWindowMessageW(message.as_ptr()), 0, 0);
    }
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message != WM_COPYDATA {
        // SAFETY: the arguments are those Windows gave.
        return unsafe { DefWindowProcW(window, message, wparam, lparam) };
    }
    // SAFETY: a `COPYDATASTRUCT`, whose first field is a number of pointer size.
    let asked = unsafe { *(lparam as *const usize) };
    SEEN.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(asked);
    // Chosen on arrival, so that an addition made meanwhile gets the one after.
    let taken = answer(asked);
    thread::sleep(Duration::from_millis(STALL.swap(0, Ordering::SeqCst)));
    let wanted = RESTART_DURING.compare_exchange(asked, NONE, Ordering::SeqCst, Ordering::SeqCst);
    if wanted.is_ok() {
        announce();
    }
    LRESULT::from(taken)
}

/// Starts the taskbar, which lasts as long as the tests.
pub fn start() {
    let (ready, started) = channel();
    thread::spawn(move || {
        let name = wide("Shell_TrayWnd");
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            lpszClassName: name.as_ptr(),
            ..Default::default()
        };
        // SAFETY: the structure and the name outlive the calls; the window is never
        // shown, and `message` is written before it is read.
        unsafe {
            RegisterClassExW(&class);
            let none = ptr::null_mut();
            let window = CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                none,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null(),
            );
            ready.send(!window.is_null()).unwrap();
            let mut message = MSG::default();
            while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&message);
            }
        }
    });
    assert!(started.recv().unwrap(), "no fake taskbar");
}
