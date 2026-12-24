//! UYVY as the Linux port feeds it to the MS9132 (BT.601, integer arithmetic).

/// Packs pixels two by two; a trailing odd pixel is dropped.
pub(crate) fn pack(mut colors: impl Iterator<Item = [u8; 3]>) -> Vec<u8> {
    let mut out = Vec::new();
    while let (Some(first), Some(second)) = (colors.next(), colors.next()) {
        out.extend(pair(first, second));
    }
    out
}

fn pair(first: [u8; 3], second: [u8; 3]) -> [u8; 4] {
    let [r1, g1, b1] = first.map(i32::from);
    let [r2, g2, b2] = second.map(i32::from);
    let y1 = (16 << 16) + 16763 * r1 + 32904 * g1 + 6391 * b1;
    let y2 = (16 << 16) + 16763 * r2 + 32904 * g2 + 6391 * b2;
    let (r, g, b) = (r1 + r2, g1 + g2, b1 + b2);
    let u = ((128 << 17) - 9676 * r - 18996 * g + 28672 * b) >> 1;
    let v = ((128 << 17) + 28672 * r - 24009 * g - 4663 * b) >> 1;
    // Every value lies in 16..=240 after the shift, so the cast keeps it whole.
    [u, y1, v, y2].map(|fixed| (fixed >> 16) as u8)
}
