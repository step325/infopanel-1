//! Numbers and dates with the rules of .NET 8 (x64), as the original C# program applies
//! them.
//!
//! - [`xml`]: the text `XmlSerializer` writes and accepts for simple types;
//! - [`format_number`]: `double.ToString(format, culture)` for the formats in use;
//! - [`math`]: `Math.Round` and the truncating casts;
//! - [`format_date_time`]: `DateTime.ToString(format, culture)`;
//! - [`to_upper`] and [`to_lower`]: `String.ToUpper()` and `ToLower()` under a culture;
//! - [`parse_number_any`]: `double.TryParse` with `NumberStyles.Any`, invariant;
//! - [`format_time_span_clock`]: the `TimeSpan` format of the video bar.
//!
//! Every rule is checked against tables printed by the programs in `tools/oracle`.

mod casing;
mod culture;
mod date;
mod error;
mod format;
pub mod math;
mod parse;
mod time_span;
pub mod xml;

pub use casing::{to_lower, to_upper};
pub use culture::Culture;
pub use date::{Calendar, DateTimeCulture, DateTimeValue, DayOfWeek};
pub use date::{format_date_time, is_valid_date_format};
pub use error::{DateFormatError, FormatError, XmlValueError};
pub use format::{NumberFormat, format_number};
pub use parse::parse_number_any;
pub use time_span::format_time_span_clock;
