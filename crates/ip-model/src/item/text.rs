//! Text, clock and calendar items.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ItemBase, TextStyle};

/// A fixed text: the name of the item (`TextDisplayItem`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextItem {
    /// Common properties.
    pub base: ItemBase,
    /// Text properties.
    pub style: TextStyle,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Properties for TextItem {
    const NAMES: &'static [&'static [&'static str]] = &[ItemBase::NAMES, TextStyle::NAMES];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        self.base.slot(name).or_else(|| self.style.slot(name))
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}

/// Declares a text item that shows the time or the date with a .NET format.
macro_rules! date_item {
    ($(#[$doc:meta])* $name:ident, $format:literal, $slot:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name {
            /// Common properties.
            pub base: ItemBase,
            /// Text properties.
            pub style: TextStyle,
            /// A .NET date and time format.
            pub format: String,
            /// The elements of the file it came from.
            pub layout: Layout,
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    base: ItemBase::default(),
                    style: TextStyle::default(),
                    format: $format.to_owned(),
                    layout: Layout::default(),
                }
            }
        }

        impl Properties for $name {
            const NAMES: &'static [&'static [&'static str]] =
                &[ItemBase::NAMES, TextStyle::NAMES, &["Format"]];

            fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
                if name == "Format" {
                    return Some(Slot::$slot(&mut self.format));
                }
                self.base.slot(name).or_else(|| self.style.slot(name))
            }

            fn layout(&mut self) -> &mut Layout {
                &mut self.layout
            }
        }
    };
}

date_item! {
    /// The current time (`ClockDisplayItem`).
    ClockItem, "hh:mm:ss tt", ClockFormat
}

date_item! {
    /// The current date (`CalendarDisplayItem`).
    CalendarItem, "dd/MM/yyyy", CalendarFormat
}
