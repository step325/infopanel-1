//! The hidden window of the window thread, asked to close from outside as `taskkill`
//! without `/F` does: the program is told and the thread still ends. Without it Windows
//! destroys the window and the thread never ends (seen under Wine). The window is never
//! shown.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use ip_model::Guid;
use ip_overlay::{Listener, OverlayEvent, Overlays, Response};
use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};
use windows_sys::core::w;

struct Asked(Sender<()>);

impl Listener for Asked {
    fn event(&mut self, _profile: Guid, _event: &OverlayEvent) -> Response {
        Response::Pass
    }

    fn close_requested(&mut self) {
        let _ = self.0.send(());
    }
}

#[test]
fn a_close_of_the_control_window_is_passed_on_and_the_thread_still_ends() {
    let (asked, heard) = channel();
    let overlays = Overlays::start(Box::new(Asked(asked))).unwrap();
    // SAFETY: a static name; no title.
    let window = unsafe { FindWindowW(w!("InfoPanelRsOverlayThread"), std::ptr::null()) };
    assert!(!window.is_null());
    // SAFETY: a post of a message with no parameter.
    assert!(unsafe { PostMessageW(window, WM_CLOSE, 0, 0) } != 0);
    heard.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(
        overlays.answers(Duration::from_secs(10)),
        "the window is gone"
    );
    overlays.shutdown().unwrap();
}
