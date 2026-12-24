//! What `egui` calls a key, under the names of `System.Windows.Input.Key`: the guess
//! for when the program cannot tell the virtual-key code.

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
        Key::IntlBackslash => "Oem102",
        Key::Menu => "Apps",
        Key::ScrollLock => "Scroll",
        Key::AudioVolumeMute => "VolumeMute",
        Key::AudioVolumeDown => "VolumeDown",
        Key::AudioVolumeUp => "VolumeUp",
        Key::MediaTrackNext => "MediaNextTrack",
        Key::MediaTrackPrevious => "MediaPreviousTrack",
        Key::LaunchApp1 => "LaunchApplication1",
        Key::LaunchApp2 => "LaunchApplication2",
        _ => return None,
    })
}

fn is_letter(key: Key) -> bool {
    let name = key.name();
    name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic())
}

fn is_digit(key: Key) -> bool {
    key.name().chars().all(|c| c.is_ascii_digit())
}

/// Which of the two that `egui` tells names what was pressed: a letter follows the
/// layout; a digit stays where it is, so that Shift does not turn it into its sign; the
/// four signs that have one code in every country follow the layout too. Anything else
/// is named by where it is, on a US keyboard.
fn which(pressed: Key, physical: Option<Key>) -> Key {
    let place = physical.unwrap_or(pressed);
    let sign = matches!(pressed, Key::Minus | Key::Plus | Key::Comma | Key::Period);
    if is_letter(pressed) || (sign && !is_digit(place)) {
        pressed
    } else {
        place
    }
}

/// The name of what was pressed; none for a modifier and for what `Key` does not have.
pub(super) fn name_of(pressed: Key, physical: Option<Key>) -> Option<&'static str> {
    let key = which(pressed, physical);
    let own = key.name();
    let name = match renamed(key) {
        Some(name) => name.to_owned(),
        None if is_digit(key) => format!("D{own}"),
        None => own.to_owned(),
    };
    ip_model::Key::from_xml(&name).map(ip_model::Key::name)
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;

    use super::name_of;

    /// WPF has no name for these, or `egui` turns them into events of the clipboard, or
    /// they are modifiers.
    const NOT_CAPTURED: &str = "Copy Cut Paste F25 F26 F27 F28 F29 F30 F31 F32 F33 F34 F35 \
        ShiftLeft ShiftRight ControlLeft ControlRight AltLeft AltRight SuperLeft \
        SuperRight Fn Eject Power";

    #[test]
    fn every_key_of_egui_has_a_name_but_these() {
        let missed: Vec<_> = Key::ALL
            .iter()
            .filter(|key| name_of(**key, None).is_none())
            .map(|key| key.name())
            .collect();
        assert_eq!(missed, NOT_CAPTURED.split_whitespace().collect::<Vec<_>>());
    }
}
