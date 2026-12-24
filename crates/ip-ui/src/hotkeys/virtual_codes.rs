//! What a virtual-key code is under `System.Windows.Input.Key`
//! (`KeyInterop.KeyFromVirtualKey`), and what `Key.ToString()` calls it.

/// One word for each code from zero to 255, as `tools/oracle/virtual-codes` printed them
/// from `WindowsBase.dll` (8.0.34): the words of `ToString()`. For several values it is
/// not the name `XmlSerializer` writes.
const NAMES: &str = "\
    None None None Cancel None None None None Back Tab None None Clear Return None \
    None LeftShift LeftCtrl LeftAlt Pause Capital KanaMode None JunjaMode FinalMode \
    HanjaMode None Escape ImeConvert ImeNonConvert ImeAccept ImeModeChange Space \
    PageUp Next End Home Left Up Right Down Select Print Execute Snapshot Insert \
    Delete Help D0 D1 D2 D3 D4 D5 D6 D7 D8 D9 None None None None None None None A B \
    C D E F G H I J K L M N O P Q R S T U V W X Y Z LWin RWin Apps None Sleep NumPad0 \
    NumPad1 NumPad2 NumPad3 NumPad4 NumPad5 NumPad6 NumPad7 NumPad8 NumPad9 Multiply \
    Add Separator Subtract Decimal Divide F1 F2 F3 F4 F5 F6 F7 F8 F9 F10 F11 F12 F13 \
    F14 F15 F16 F17 F18 F19 F20 F21 F22 F23 F24 None None None None None None None \
    None NumLock Scroll None None None None None None None None None None None None \
    None None LeftShift RightShift LeftCtrl RightCtrl LeftAlt RightAlt BrowserBack \
    BrowserForward BrowserRefresh BrowserStop BrowserSearch BrowserFavorites \
    BrowserHome VolumeMute VolumeDown VolumeUp MediaNextTrack MediaPreviousTrack \
    MediaStop MediaPlayPause LaunchMail SelectMedia LaunchApplication1 \
    LaunchApplication2 None None Oem1 OemPlus OemComma OemMinus OemPeriod OemQuestion \
    Oem3 AbntC1 AbntC2 None None None None None None None None None None None None \
    None None None None None None None None None None None None OemOpenBrackets Oem5 \
    Oem6 OemQuotes Oem8 None None OemBackslash None None ImeProcessed None None None \
    None None None None None None None OemAttn OemFinish OemCopy DbeSbcsChar OemEnlw \
    OemBackTab DbeNoRoman DbeEnterWordRegisterMode DbeEnterImeConfigureMode EraseEof \
    Play DbeNoCodeInput NoName Pa1 OemClear None \
";

/// `HotkeyCapture_PreviewKeyDown` ignores these: they are held, not pressed.
const MODIFIERS: &str = "None LeftShift RightShift LeftCtrl RightCtrl LeftAlt RightAlt LWin RWin";

/// The name the interface shows (`HotkeyDisplayText`); of a value no code gives, the
/// one of the file.
pub(super) fn shown_name(key: ip_model::Key) -> &'static str {
    let of_the_value = |word: &&str| ip_model::Key::from_xml(word) == Some(key);
    let shown = NAMES.split_whitespace().find(of_the_value);
    shown.unwrap_or_else(|| key.name())
}

/// The name a binding saves for a code; none for a modifier and for what has no `Key`.
pub(super) fn name_of_code(code: u8) -> Option<&'static str> {
    let word = NAMES.split_whitespace().nth(usize::from(code))?;
    let name = ip_model::Key::from_xml(word)?.name();
    let held = MODIFIERS.split_whitespace().any(|held| held == name);
    (!held).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::{NAMES, name_of_code};

    /// Observed by the oracle; the names are the ones the settings file writes.
    #[test]
    fn a_code_is_named_as_the_settings_file_writes_it() {
        assert_eq!(NAMES.split_whitespace().count(), 256);
        let unread = |word: &&str| ip_model::Key::from_xml(word).is_none();
        assert_eq!(NAMES.split_whitespace().find(unread), None);
        let cases = [
            (0x21, "Prior"),
            (0x61, "NumPad1"),
            (0xBF, "Oem2"),
            (0xDB, "Oem4"),
        ];
        for (code, name) in cases {
            assert_eq!(name_of_code(code), Some(name), "{code:#x}");
        }
        for held in [0x00, 0x10, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA5, 0xFF] {
            assert_eq!(name_of_code(held), None, "{held:#x}");
        }
    }
}
