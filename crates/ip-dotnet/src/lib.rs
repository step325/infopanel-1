//! Numbers with the rules of .NET 8 (x64), as the original C# program applies them.
//!
//! - [`xml`]: the text `XmlSerializer` writes and accepts for simple types;
//! - [`format_number`]: `double.ToString(format, culture)` for the formats in use;
//! - [`math`]: `Math.Round` and the truncating casts.
//!
//! Every rule is checked against tables printed by `tools/oracle/numbers`.

mod culture;
mod error;
mod format;
pub mod math;
pub mod xml;

pub use culture::Culture;
pub use error::{FormatError, XmlValueError};
pub use format::{NumberFormat, format_number};
