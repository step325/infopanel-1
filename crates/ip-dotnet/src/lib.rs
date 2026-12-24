//! Numbers and dates with the rules of .NET 8 (x64), as the original C# program applies
//! them.
//!
//! - [`xml`]: the text `XmlSerializer` writes and accepts for simple types;
//! - [`format_number`]: `double.ToString(format, culture)` for the formats in use;
//! - [`math`]: `Math.Round` and the truncating casts;
//! - [`format_date_time`]: `DateTime.ToString(format, culture)`.
//!
//! Every rule is checked against tables printed by the programs in `tools/oracle`.

mod culture;
mod date;
mod error;
mod format;
pub mod math;
pub mod xml;

pub use culture::Culture;
pub use date::{DateTimeCulture, DateTimeValue, DayOfWeek, format_date_time, is_valid_date_format};
pub use error::{DateFormatError, FormatError, XmlValueError};
pub use format::{NumberFormat, format_number};
