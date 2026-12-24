//! What the two texts of a hotkey mean (`System.Windows.Input`). The settings keep the
//! texts as read; whoever registers or shows a hotkey asks for their meaning here.

mod names;

use names::NAMES;

/// `System.Windows.Input.ModifierKeys`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// The Alt key.
    pub alt: bool,
    /// The Ctrl key.
    pub control: bool,
    /// The Shift key.
    pub shift: bool,
    /// The Windows key.
    pub windows: bool,
}

impl Modifiers {
    /// The names separated by blanks, as .NET writes them; an empty text is `None`.
    /// Commas, which .NET refuses and the Linux port expects, are read too.
    pub fn from_xml(text: &str) -> Option<Self> {
        let mut found = Self::default();
        let separator = |c: char| c.is_whitespace() || c == ',';
        for name in text.split(separator).filter(|name| !name.is_empty()) {
            match name {
                "None" => {}
                "Alt" => found.alt = true,
                "Control" => found.control = true,
                "Shift" => found.shift = true,
                "Windows" => found.windows = true,
                _ => return None,
            }
        }
        Some(found)
    }

    /// The text .NET writes.
    pub fn to_xml(self) -> String {
        let flags = [
            (self.alt, "Alt"),
            (self.control, "Control"),
            (self.shift, "Shift"),
            (self.windows, "Windows"),
        ];
        let set = flags.iter().filter(|(set, _)| *set);
        let names: Vec<&str> = set.map(|(_, name)| *name).collect();
        if names.is_empty() {
            "None".to_owned()
        } else {
            names.join(" ")
        }
    }
}

/// A member of `System.Windows.Input.Key`, by value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Key(u8);

impl Key {
    /// Reads a member name, with its exact case and any of its aliases.
    pub fn from_xml(text: &str) -> Option<Self> {
        let named = |(names, _): &(&str, u8)| names.split('|').any(|name| name == text);
        let found = NAMES.split_whitespace().zip(0..).find(named);
        found.map(|(_, value)| Self(value))
    }

    /// The number WPF gives the key, which is not the virtual key code of Windows.
    pub fn value(self) -> u8 {
        self.0
    }

    /// The name .NET writes.
    pub fn name(self) -> &'static str {
        let names = NAMES.split_whitespace().nth(usize::from(self.0));
        let first = names.and_then(|names| names.split('|').next());
        first.unwrap_or("None")
    }
}
