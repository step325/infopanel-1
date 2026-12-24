//! What the tests of the real windows ask of the system.

use std::ptr;
use std::thread::sleep;
use std::time::{Duration, Instant};

use ip_platform::Rect;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::w;

pub fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "waited for {what}"
        );
        pump();
        sleep(Duration::from_millis(20));
    }
}

/// Lets the windows of both threads handle what they have.
pub fn settle() {
    for _ in 0..25 {
        pump();
        sleep(Duration::from_millis(20));
    }
}

fn pump() {
    let mut message = MSG::default();
    // SAFETY: the messages of this thread, into a local.
    unsafe {
        while PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&message);
        }
    }
}

/// A plain window of the test, brought to the front, and whatever is in front then.
pub fn foreground_window_of_the_test() -> isize {
    // SAFETY: a system class; the window lives until the process ends.
    unsafe {
        let window = CreateWindowExW(
            0,
            w!("STATIC"),
            w!("test"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            700,
            500,
            200,
            100,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null(),
        );
        assert!(!window.is_null());
        SetForegroundWindow(window);
    }
    settle();
    foreground()
}

pub fn foreground() -> isize {
    // SAFETY: reads a handle.
    unsafe { GetForegroundWindow() as isize }
}

pub fn overlay() -> HWND {
    let mut found: HWND = ptr::null_mut();
    wait("the overlay window", || {
        // SAFETY: two static names.
        found = unsafe { FindWindowW(w!("InfoPanelRsOverlay"), w!("DisplayWindow")) };
        !found.is_null()
    });
    found
}

pub fn exists(window: HWND) -> bool {
    // SAFETY: any number may be asked about.
    unsafe { IsWindow(window) != 0 }
}

pub fn wait_rect(window: HWND, wanted: Rect) {
    let mut seen = Rect::default();
    let started = Instant::now();
    loop {
        let mut rect = RECT::default();
        // SAFETY: writes a local.
        unsafe {
            if IsWindowVisible(window) != 0 && GetWindowRect(window, &mut rect) != 0 {
                seen = Rect {
                    x: rect.left,
                    y: rect.top,
                    width: rect.right - rect.left,
                    height: rect.bottom - rect.top,
                };
            }
        }
        if seen == wanted {
            return settle();
        }
        let late = started.elapsed() > Duration::from_secs(10);
        assert!(!late, "waited for {wanted:?}, the window is at {seen:?}");
        pump();
        sleep(Duration::from_millis(20));
    }
}

#[derive(Debug)]
pub struct Styles {
    pub layered: bool,
    pub tool: bool,
    pub topmost: bool,
    pub app: bool,
    pub popup: bool,
    /// A sizing frame or a maximize box, which would let Windows snap the window.
    pub framed: bool,
}

pub fn styles(window: HWND) -> Styles {
    // SAFETY: reads two numbers of a window.
    let (style, extended) = unsafe {
        (
            GetWindowLongPtrW(window, GWL_STYLE) as u32,
            GetWindowLongPtrW(window, GWL_EXSTYLE) as u32,
        )
    };
    Styles {
        layered: extended & WS_EX_LAYERED != 0,
        tool: extended & WS_EX_TOOLWINDOW != 0,
        topmost: extended & WS_EX_TOPMOST != 0,
        app: extended & WS_EX_APPWINDOW != 0,
        popup: style & WS_POPUP != 0,
        framed: style & (WS_THICKFRAME | WS_MAXIMIZEBOX) != 0,
    }
}

/// Whether a click at a point of the desktop goes to `window`.
pub fn hits(window: HWND, x: i32, y: i32) -> bool {
    // SAFETY: a point by value.
    unsafe { WindowFromPoint(POINT { x, y }) == window }
}

pub fn under_wine() -> bool {
    // SAFETY: a module every process has, and a static name.
    unsafe {
        let ntdll = GetModuleHandleW(w!("ntdll.dll"));
        GetProcAddress(ntdll, c"wine_get_version".as_ptr().cast()).is_some()
    }
}
