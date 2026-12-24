//! `Shell_NotifyIconW`: the icon, its tooltip and its notifications.

use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, HICON, IDI_APPLICATION,
    LR_DEFAULTCOLOR, LoadIconW, SM_CXSMICON,
};

use super::procedure::ICON_MESSAGE;
use crate::{copy_wide, icon_image};

/// The version of the format of an icon image.
const IMAGE_VERSION: u32 = 0x0003_0000;

pub(super) struct Icon {
    data: NOTIFYICONDATAW,
    /// The handle made here, to be destroyed; null for that of the system.
    own: HICON,
    shown: Arc<AtomicBool>,
    /// Whether the shell has been asked to show it.
    asked: bool,
}

/// One addition of the icon. The shell may have this thread handle a message while it
/// answers, so it is asked with a copy and nothing stays lent meanwhile.
pub(super) struct Addition {
    data: NOTIFYICONDATAW,
    shown: Arc<AtomicBool>,
    anew: bool,
}

fn send(message: u32, data: &NOTIFYICONDATAW) -> bool {
    // SAFETY: the structure is complete and `cbSize` is its size.
    unsafe { Shell_NotifyIconW(message, data) != 0 }
}

impl Addition {
    /// Shows the icon and says whether the shell took it.
    pub(super) fn send(self) -> bool {
        // A try that seemed to fail may have left an icon, which would refuse this one.
        // The first time there is nothing to delete: one call less to a slow shell.
        if self.anew {
            send(NIM_DELETE, &self.data);
        }
        let added = send(NIM_ADD, &self.data);
        self.shown.store(added, Ordering::SeqCst);
        added
    }
}

/// Shows the notification made by [`Icon::notification`].
pub(super) fn show_notification(data: &NOTIFYICONDATAW) {
    send(NIM_MODIFY, data);
}

/// An icon from the image of the file that suits the notification area.
fn load(file: &[u8]) -> HICON {
    // SAFETY: a metric of the system.
    let side = unsafe { GetSystemMetrics(SM_CXSMICON) };
    let Some(image) = icon_image(file, side.unsigned_abs()) else {
        return ptr::null_mut();
    };
    let length = u32::try_from(image.len()).unwrap_or(0);
    // SAFETY: `image` is read for its whole length, during the call only.
    unsafe {
        CreateIconFromResourceEx(
            image.as_ptr(),
            length,
            1,
            IMAGE_VERSION,
            side,
            side,
            LR_DEFAULTCOLOR,
        )
    }
}

impl Icon {
    /// Prepares the icon of `window`; [`Icon::addition`] shows it.
    pub(super) fn new(window: HWND, tooltip: &str, file: &[u8], shown: Arc<AtomicBool>) -> Self {
        let own = load(file);
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: window,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: ICON_MESSAGE,
            hIcon: own,
            ..Default::default()
        };
        if own.is_null() {
            // SAFETY: a shared icon of the system.
            data.hIcon = unsafe { LoadIconW(ptr::null_mut(), IDI_APPLICATION) };
        }
        copy_wide(&mut data.szTip, tooltip);
        Self {
            data,
            own,
            shown,
            asked: false,
        }
    }

    /// What shows the icon, anew if it was asked before.
    pub(super) fn addition(&mut self) -> Addition {
        Addition {
            data: self.data,
            shown: Arc::clone(&self.shown),
            anew: std::mem::replace(&mut self.asked, true),
        }
    }

    pub(super) fn notification(&self, title: &str, text: &str) -> NOTIFYICONDATAW {
        let mut data = self.data;
        data.uFlags = NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        copy_wide(&mut data.szInfoTitle, title);
        copy_wide(&mut data.szInfo, text);
        data
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        if self.asked {
            send(NIM_DELETE, &self.data);
        }
        self.shown.store(false, Ordering::SeqCst);
        if !self.own.is_null() {
            // SAFETY: made by `load` and no longer used.
            unsafe { DestroyIcon(self.own) };
        }
    }
}
