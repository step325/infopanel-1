//! What the helper answers, checked before anything is made of it.

use crate::{LARGEST, Plain};

pub(super) const INVALID: &str = "the SVG reader gave an invalid answer";
/// The longest first line: numbers, or a reason.
const HEADER: usize = 4096;
/// The longest answer.
pub(super) const LONGEST: usize = HEADER + LARGEST;

fn numbers(line: &str, length: usize) -> Option<((i32, i32), (f32, f32))> {
    let mut fields = line.strip_prefix("ok ")?.split(' ');
    let size = (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
    let side = |field: &str| field.parse::<f32>().ok().filter(|side| side.is_finite());
    let canvas = (side(fields.next()?)?, side(fields.next()?)?);
    let declared: usize = fields.next()?.parse().ok()?;
    let fits = declared == length && length <= LARGEST && fields.next().is_none();
    fits.then_some((size, canvas))
}

pub(super) fn parse(mut said: Vec<u8>) -> Result<Plain, String> {
    let head = &said[..said.len().min(HEADER)];
    let end = head.iter().position(|&byte| byte == b'\n').ok_or(INVALID)?;
    let line = std::str::from_utf8(&head[..end]).map_err(|_| INVALID)?;
    if let Some(reason) = line.strip_prefix("error ") {
        return Err(format!("the SVG reader: {reason}"));
    }
    let (size, canvas) = numbers(line, said.len() - end - 1).ok_or(INVALID)?;
    said.drain(..=end);
    let document = String::from_utf8(said).map_err(|_| INVALID)?;
    Ok(Plain {
        document,
        canvas,
        size,
    })
}
