//! The real windows: styles, focus, the clicks that pass, a drag and a resize made with
//! synthetic input. **Run only on a display of its own**, since they open windows and
//! move the mouse, so they are ignored by default. Under Wine on a virtual X server:
//!
//! ```text
//! xvfb-run -a env -u WAYLAND_DISPLAY WINEPREFIX=<an empty folder> \
//!   cargo xwin test -p ip-overlay --target x86_64-pc-windows-msvc -j 4 \
//!   --test real_windows -- --ignored --nocapture
//! ```
//!
//! What they show under Wine is what Wine does, not what Windows does.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

#[path = "real/input.rs"]
mod input;
#[path = "real/system.rs"]
mod system;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_model::{Guid, Profile};
use ip_overlay::{FrameSource, Key, Listener, OverlayEvent, Overlays, Response, SourceFrame};
use ip_platform::Rect;
use windows_sys::Win32::Foundation::HWND;

/// Opaque red on the left half, nothing on the right one.
struct HalfFrame(Arc<Frame>);

impl HalfFrame {
    fn new() -> Self {
        let row: Vec<u8> = (0..300)
            .flat_map(|x| if x < 150 { [0, 0, 255, 255] } else { [0; 4] })
            .collect();
        let data = row.repeat(150);
        let frame = Frame::new(
            300,
            150,
            PixelFormat::Bgra8888,
            AlphaType::Premultiplied,
            data,
        );
        Self(Arc::new(frame.unwrap()))
    }
}

impl FrameSource for HalfFrame {
    fn poll(&mut self, _now: Duration) -> Option<SourceFrame> {
        let frame = self.0.clone();
        Some(SourceFrame { number: 1, frame })
    }
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<OverlayEvent>>>);

impl Listener for Log {
    fn event(&mut self, _profile: Guid, event: &OverlayEvent) -> Response {
        self.0.lock().unwrap().push(event.clone());
        Response::Pass
    }
}

impl Log {
    fn wait_for(&self, what: &str, wanted: impl Fn(&OverlayEvent) -> bool) {
        system::wait(what, || self.0.lock().unwrap().iter().any(&wanted));
    }
}

fn profile() -> Profile {
    Profile {
        guid: Guid::from_bytes([7; 16]),
        width: 300,
        height: 150,
        window_x: 100,
        window_y: 100,
        topmost: true,
        ..Profile::default()
    }
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// Styles, focus and which clicks it takes.
fn check_how_it_looks_to_the_system(window: HWND, before: isize) {
    let styles = system::styles(window);
    assert!(
        styles.layered && styles.tool && styles.topmost && !styles.app,
        "{styles:?}"
    );
    assert!(styles.popup && !styles.framed, "{styles:?}");
    system::settle();
    assert_eq!(system::foreground(), before, "the overlay took the focus");

    assert!(system::hits(window, 150, 150), "opaque pixel");
    // Wine decides the hit test without looking at the alpha (observed): only Windows
    // can say whether the click passes.
    if !system::under_wine() {
        assert!(!system::hits(window, 350, 150), "transparent pixel");
    }
}

/// A drag of the opaque half, then of the left border.
fn drag_and_resize(window: HWND, log: &Log) {
    input::drag((200, 150), (250, 180));
    system::wait_rect(window, rect(150, 130, 300, 150));
    log.wait_for("moved", |event| {
        matches!(event, OverlayEvent::Moved(placed) if (placed.window_x, placed.window_y) == (150, 130))
    });

    input::drag((153, 200), (133, 200));
    system::wait_rect(window, rect(130, 130, 320, 150));
    log.wait_for("resized", |event| {
        matches!(
            event,
            OverlayEvent::Resized {
                width: 320,
                height: 150
            }
        )
    });
}

#[test]
#[ignore = "opens windows and moves the mouse: run on a display of its own"]
fn a_real_overlay_opens_lets_clicks_through_and_follows_the_mouse() {
    ip_platform::prepare_process();
    let before = system::foreground_window_of_the_test();
    let log = Log::default();
    let overlays = Overlays::start(Box::new(log.clone())).unwrap();
    overlays
        .open(profile(), Box::new(HalfFrame::new()))
        .unwrap();
    let window = system::overlay();
    system::wait_rect(window, rect(100, 100, 300, 150));
    log.wait_for("shown", |event| *event == OverlayEvent::Shown);

    check_how_it_looks_to_the_system(window, before);
    drag_and_resize(window, &log);
    // The click gave the window the keyboard.
    input::tap(input::DELETE);
    log.wait_for(
        "delete",
        |event| matches!(event, OverlayEvent::Key(key) if key.key == Key::Delete && !key.pressed),
    );

    let mut below = profile();
    (below.width, below.window_x, below.window_y, below.topmost) = (320, 130, 130, false);
    overlays.update(below).unwrap();
    system::wait("not topmost", || !system::styles(window).topmost);

    input::alt_f4();
    log.wait_for("closed", |event| *event == OverlayEvent::Closed);
    system::wait("destroyed", || !system::exists(window));
    overlays.shutdown().unwrap();
}

#[test]
#[ignore = "opens windows: run on a display of its own"]
fn a_window_thread_can_start_again_and_shutdown_removes_the_windows() {
    for _ in 0..2 {
        let overlays = Overlays::start(Box::new(Log::default())).unwrap();
        overlays
            .open(profile(), Box::new(HalfFrame::new()))
            .unwrap();
        let window = system::overlay();
        system::wait_rect(window, rect(100, 100, 300, 150));
        overlays.shutdown().unwrap();
        assert!(!system::exists(window));
    }
}
