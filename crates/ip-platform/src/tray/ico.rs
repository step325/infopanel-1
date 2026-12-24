//! The images of an `.ico` file.

/// The bytes of one entry of the directory.
const ENTRY: usize = 16;

/// The side and the bytes of the image of an entry, if they are inside the file.
fn image<'a>(file: &'a [u8], entry: &[u8]) -> Option<(u32, u16, &'a [u8])> {
    let number = |at: usize| -> Option<usize> {
        let bytes = entry.get(at..at + 4)?.try_into().ok()?;
        usize::try_from(u32::from_le_bytes(bytes)).ok()
    };
    let (size, from) = (number(8)?, number(12)?);
    let bytes = file.get(from..from.checked_add(size)?)?;
    // A side of 256 is written as zero.
    let side = match entry.first()? {
        0 => 256,
        &side => u32::from(side),
    };
    let depth = u16::from_le_bytes(entry.get(6..8)?.try_into().ok()?);
    Some((side, depth, bytes))
}

/// The image of the `.ico` file `file` that suits a side of `wanted` pixels: the
/// smallest that is not smaller, else the largest, with the most colors. `None` if the
/// file holds no whole image.
pub fn icon_image(file: &[u8], wanted: u32) -> Option<&[u8]> {
    let [0, 0, 1, 0, low, high, entries @ ..] = file else {
        return None;
    };
    let count = usize::from(u16::from_le_bytes([*low, *high]));
    let (entries, _) = entries.as_chunks::<ENTRY>();
    entries
        .iter()
        .take(count)
        .filter_map(|entry| image(file, entry))
        .min_by_key(|&(side, depth, _)| {
            let smaller = side < wanted;
            (smaller, side.abs_diff(wanted), u16::MAX - depth)
        })
        .map(|(_, _, bytes)| bytes)
}
