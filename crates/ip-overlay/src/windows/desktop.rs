//! The [`Desktop`] of Windows: layered windows drawn with `UpdateLayeredWindow`, whose
//! fully transparent pixels let the mouse through.

use std::collections::BTreeMap;
use std::ptr;

use ip_frame::Frame;
use ip_model::Guid;
use ip_platform::{Monitor, Rect};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetSystemMetrics, HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST,
    SM_CXMINTRACK, SM_CYMINTRACK, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SetWindowPos, ShowWindow, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};
use windows_sys::core::w;

use super::dib::Dib;
use super::layered::draw;
use super::setup::{OVERLAY_CLASS, failed, instance};
use crate::{Desktop, OverlayError, compose};

struct Slot {
    window: HWND,
    topmost: bool,
    /// Kept while the size of the window does not change.
    bitmap: Option<Dib>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        // SAFETY: a window of this thread; destroying it twice only fails.
        unsafe { DestroyWindow(self.window) };
    }
}

pub(super) struct Win32Desktop {
    windows: BTreeMap<Guid, Slot>,
}

impl Win32Desktop {
    pub fn new() -> Self {
        Self {
            windows: BTreeMap::new(),
        }
    }

    /// The profile a window shows.
    pub fn id_of(&self, window: HWND) -> Option<Guid> {
        let mut all = self.windows.iter();
        all.find_map(|(&id, slot)| (slot.window == window).then_some(id))
    }

    fn handle(&self, id: Guid) -> Option<HWND> {
        self.windows.get(&id).map(|slot| slot.window)
    }

    /// `SetWindowPos` without ever giving the focus.
    fn set(&self, id: Guid, above: HWND, rect: Rect, flags: u32) {
        let Some(window) = self.handle(id) else {
            return;
        };
        let flags = flags | SWP_NOACTIVATE;
        let Rect {
            x,
            y,
            width,
            height,
        } = rect;
        // SAFETY: a window of this thread. A refusal leaves it as it was.
        unsafe { SetWindowPos(window, above, x, y, width, height, flags) };
    }
}

impl Desktop for Win32Desktop {
    fn monitors(&mut self) -> Result<Vec<Monitor>, OverlayError> {
        Ok(ip_platform::monitors()?)
    }

    fn create(&mut self, id: Guid, topmost: bool) -> Result<(), OverlayError> {
        let above = if topmost { WS_EX_TOPMOST } else { 0 };
        // A tool window is out of Alt+Tab and of the taskbar. Without a maximize box nor
        // a sizing frame, Windows never snaps it to the edges of the screen.
        // SAFETY: the class is registered by this thread; no parent, menu or parameter.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | above,
                OVERLAY_CLASS,
                w!("DisplayWindow"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                ptr::null_mut(),
                ptr::null_mut(),
                instance(),
                ptr::null(),
            )
        };
        if window.is_null() {
            return Err(failed("make an overlay window"));
        }
        let slot = Slot {
            window,
            topmost,
            bitmap: None,
        };
        self.windows.insert(id, slot);
        Ok(())
    }

    fn destroy(&mut self, id: Guid) {
        self.windows.remove(&id);
    }

    fn show(&mut self, id: Guid) {
        let topmost = self.windows.get(&id).is_some_and(|slot| slot.topmost);
        let above = if topmost { HWND_TOPMOST } else { HWND_TOP };
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW;
        self.set(id, above, Rect::default(), flags);
    }

    fn hide(&mut self, id: Guid) {
        if let Some(window) = self.handle(id) {
            // SAFETY: a window of this thread.
            unsafe { ShowWindow(window, SW_HIDE) };
        }
    }

    fn set_topmost(&mut self, id: Guid, topmost: bool) {
        if let Some(slot) = self.windows.get_mut(&id) {
            slot.topmost = topmost;
        }
        let above = if topmost {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        self.set(id, above, Rect::default(), SWP_NOMOVE | SWP_NOSIZE);
    }

    fn place(&mut self, id: Guid, rect: Rect) {
        self.set(id, ptr::null_mut(), rect, SWP_NOZORDER);
    }

    fn present(&mut self, id: Guid, rect: Rect, frame: &Frame) -> Result<(), OverlayError> {
        let Some(slot) = self.windows.get_mut(&id) else {
            return Ok(());
        };
        let fits = |dib: &Dib| (dib.width, dib.height) == (rect.width, rect.height);
        let bitmap = match slot.bitmap.take().filter(fits) {
            Some(bitmap) => bitmap,
            None => Dib::new(rect.width, rect.height)?,
        };
        let bitmap = slot.bitmap.insert(bitmap);
        let (width, height) = (rect.width as u32, rect.height as u32);
        compose(frame, width, height, bitmap.pixels())?;
        draw(slot.window, rect, bitmap)
    }

    fn capture(&mut self, id: Guid) {
        if let Some(window) = self.handle(id) {
            // SAFETY: a window of this thread.
            unsafe { SetCapture(window) };
        }
    }

    fn release_capture(&mut self) {
        // SAFETY: gives back the capture of this thread, if it has one.
        unsafe { ReleaseCapture() };
    }

    fn dpi(&mut self, id: Guid) -> u32 {
        // SAFETY: a window of this thread; zero for one that is gone.
        let dpi = self
            .handle(id)
            .map(|window| unsafe { GetDpiForWindow(window) });
        dpi.unwrap_or(0)
    }

    fn min_size(&mut self) -> (i32, i32) {
        // SAFETY: reads two numbers of the system.
        unsafe {
            (
                GetSystemMetrics(SM_CXMINTRACK),
                GetSystemMetrics(SM_CYMINTRACK),
            )
        }
    }
}
