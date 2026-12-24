//! What a capture box takes in a round: what the system tells of a press or, where it
//! tells nothing, what `egui` says (`HotkeyCapture_PreviewKeyDown`,
//! `UsbPanelsPage.xaml.cs:337-356`). As there, every press but a modifier is a
//! combination, Escape, Enter and Backspace included. Tab with nothing held is not: it
//! moves to the next control, which the original does not allow from the keyboard.

use eframe::egui::{Event, FocusDirection, Key, Response, Ui};
use ip_model::{Modifiers, Shortcut};

use super::events::chord;
use super::virtual_codes::name_of_code;
use crate::PressedKey;
use crate::pages::Screen;

/// `VK_TAB`.
const TAB: u8 = 0x09;

/// What the box took, and whether its name may be that of another one.
pub(super) struct Taken {
    pub shortcut: Shortcut,
    pub guessed: bool,
}

fn shortcut(modifiers: Modifiers, name: &str) -> Shortcut {
    Shortcut {
        modifiers: modifiers.to_xml(),
        key: name.to_owned(),
    }
}

/// Whether `egui-winit` gives this name both on the keypad and on the main keyboard.
fn on_the_keypad_too(name: &str) -> bool {
    let digit = name
        .strip_prefix('D')
        .is_some_and(|d| d.parse::<u8>().is_ok());
    let signs = ["OemPlus", "OemMinus", "OemPeriod", "OemComma", "Oem2"];
    digit || signs.contains(&name)
}

fn bare_tab(events: &[Event]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            Event::Key { key: Key::Tab, pressed: true, modifiers, .. } if modifiers.is_none()
        )
    })
}

/// The focus goes to the control after the box.
fn leave(ui: &Ui, response: &Response) {
    response.surrender_focus();
    ui.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
}

/// The last combination of these presses, up to a Tab alone, which moves the focus: its
/// event of `egui` is in this round, so `egui` does not move it once more.
fn from_system(ui: &Ui, response: &Response, presses: &[PressedKey]) -> Option<Taken> {
    let mut last = None;
    for press in presses {
        if press.code == TAB && press.modifiers == Modifiers::default() {
            leave(ui, response);
            break;
        }
        if let Some(name) = name_of_code(press.code) {
            last = Some(shortcut(press.modifiers, name));
        }
    }
    last.map(|shortcut| Taken {
        shortcut,
        guessed: false,
    })
}

fn from_egui(ui: &Ui, response: &Response) -> Option<Taken> {
    let (events, held) = ui.input(|input| (input.events.clone(), input.modifiers));
    if bare_tab(&events) {
        leave(ui, response);
        return None;
    }
    let seen = events.iter().filter_map(|e| chord(e, held)).next_back();
    let (held, name) = seen?;
    let modifiers = Modifiers {
        alt: held.alt,
        control: held.ctrl || held.command,
        shift: held.shift,
        windows: false,
    };
    Some(Taken {
        shortcut: shortcut(modifiers, name),
        guessed: on_the_keypad_too(name),
    })
}

/// The combination of this round. In the round the box takes the focus (`entered`) what
/// arrives was pressed before it had it, and is dropped. Once the system has told a
/// press, what `egui` says of the keyboard is not heard again: it may come later.
pub(super) fn taken(
    ui: &Ui,
    response: &Response,
    screen: &mut Screen<'_>,
    entered: bool,
) -> Option<Taken> {
    let presses = std::mem::take(&mut screen.view.presses.round);
    if entered {
        // The filter of the focus holds from the second round: have it before a press.
        ui.ctx().request_repaint();
        return None;
    }
    if screen.view.presses.system_tells {
        from_system(ui, response, &presses)
    } else {
        from_egui(ui, response)
    }
}
