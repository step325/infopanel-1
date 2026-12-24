//! Reading the mouse, the keyboard and the pointer shape of a message.

use std::ptr;

use windows_sys::Win32::Foundation::{HWND, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_LCONTROL, VK_LSHIFT, VK_MENU, VK_RCONTROL, VK_RSHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessagePos, IDC_ARROW, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, LoadCursorW,
    SetCursor, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE,
    WM_RBUTTONDOWN, WM_RBUTTONUP,
};

use super::RUNTIME;
use crate::{Button, Key, KeyEvent, Modifiers, Point, PointerAction, PointerInput, Zone};

fn held(key: u16) -> bool {
    // SAFETY: reads the state of the keyboard of this thread.
    unsafe { GetKeyState(i32::from(key)) < 0 }
}

fn modifiers() -> Modifiers {
    Modifiers {
        left_shift: held(VK_LSHIFT),
        right_shift: held(VK_RSHIFT),
        left_ctrl: held(VK_LCONTROL),
        right_ctrl: held(VK_RCONTROL),
        alt: held(VK_MENU),
    }
}

/// Where the pointer was, on the desktop, when the message in hand was made.
fn position() -> Point {
    // SAFETY: reads a number kept by the thread.
    let packed = unsafe { GetMessagePos() };
    // Two signed halves: monitors left of or above the main one have negative places.
    Point {
        x: i32::from(packed as u16 as i16),
        y: i32::from((packed >> 16) as u16 as i16),
    }
}

/// What a mouse message says, `None` for the other messages.
pub(super) fn pointer(message: u32) -> Option<PointerInput> {
    let action = match message {
        WM_MOUSEMOVE => PointerAction::Move,
        WM_LBUTTONDOWN => PointerAction::Down(Button::Left),
        WM_LBUTTONUP => PointerAction::Up(Button::Left),
        WM_MBUTTONDOWN => PointerAction::Down(Button::Middle),
        WM_MBUTTONUP => PointerAction::Up(Button::Middle),
        WM_RBUTTONDOWN => PointerAction::Down(Button::Right),
        WM_RBUTTONUP => PointerAction::Up(Button::Right),
        _ => return None,
    };
    Some(PointerInput {
        action,
        screen: position(),
        modifiers: modifiers(),
    })
}

pub(super) fn key(code: WPARAM, pressed: bool) -> KeyEvent {
    KeyEvent {
        key: Key::from_virtual(code as u16),
        pressed,
        modifiers: modifiers(),
    }
}

/// The arrows of a border under the pointer, the plain arrow elsewhere.
pub(super) fn set_cursor(window: HWND) {
    let at = position();
    let zone = RUNTIME.with(|runtime| {
        // While the engine works the shape is left as the plain one.
        let mut runtime = runtime.try_borrow_mut().ok()?;
        let engine = &mut runtime.as_mut()?.engine;
        let id = engine.desktop().id_of(window)?;
        Some(engine.zone(id, at))
    });
    let shape = match zone.unwrap_or(Zone::Inside) {
        Zone::Inside => IDC_ARROW,
        Zone::Left | Zone::Right => IDC_SIZEWE,
        Zone::Top | Zone::Bottom => IDC_SIZENS,
        Zone::TopLeft | Zone::BottomRight => IDC_SIZENWSE,
        Zone::TopRight | Zone::BottomLeft => IDC_SIZENESW,
    };
    // SAFETY: cursors of the system, which are never freed.
    unsafe { SetCursor(LoadCursorW(ptr::null_mut(), shape)) };
}
