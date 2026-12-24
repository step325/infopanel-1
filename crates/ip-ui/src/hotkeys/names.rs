//! What `egui` calls a key, under the names of `System.Windows.Input.Key`.

use eframe::egui::Key;

/// Those whose name differs. The punctuation is that of a US keyboard.
fn renamed(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::ArrowDown => "Down",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::ArrowUp => "Up",
        Key::Backspace => "Back",
        Key::Comma => "OemComma",
        Key::Period => "OemPeriod",
        Key::Minus => "OemMinus",
        Key::Plus | Key::Equals => "OemPlus",
        Key::Semicolon | Key::Colon => "Oem1",
        Key::Slash | Key::Questionmark => "Oem2",
        Key::Backtick => "Oem3",
        Key::OpenBracket | Key::OpenCurlyBracket => "Oem4",
        Key::Backslash | Key::Pipe => "Oem5",
        Key::CloseBracket | Key::CloseCurlyBracket => "Oem6",
        Key::Quote => "Oem7",
        Key::Exclamationmark => "D1",
        _ => return None,
    })
}

fn is_letter(key: Key) -> bool {
    let name = key.name();
    name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic())
}

/// The name of what was pressed; none for a modifier and for what `Key` does not have.
/// A letter follows the layout; anything else is named by where it is, so that Shift
/// does not turn a digit into its sign.
pub(super) fn name_of(pressed: Key, physical: Option<Key>) -> Option<&'static str> {
    let key = if is_letter(pressed) {
        pressed
    } else {
        physical.unwrap_or(pressed)
    };
    let own = key.name();
    let digit = own.chars().all(|c| c.is_ascii_digit());
    let name = match renamed(key) {
        Some(name) => name.to_owned(),
        None if digit => format!("D{own}"),
        None => own.to_owned(),
    };
    ip_model::Key::from_xml(&name).map(ip_model::Key::name)
}
