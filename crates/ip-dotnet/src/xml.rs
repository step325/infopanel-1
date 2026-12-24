//! The text of simple types inside the XML files, as `XmlSerializer` handles it.
//!
//! Integers are written with their plain `to_string`.

mod float;
mod guid;
mod scalar;

pub use float::{parse_f32, parse_f64, write_f32, write_f64};
pub use guid::Guid;
pub use scalar::{parse_bool, parse_i32, parse_i64, parse_u8, parse_u32, write_bool};

/// The blanks XML knows about; a no-break space is not one of them.
fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r'])
}
