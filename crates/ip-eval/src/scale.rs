//! The automatic scale of a value and its unit (`SensorDisplayItem`).

/// The SI prefixes, from milli to peta.
const PREFIXES: [(&str, f64); 7] = [
    ("m", 0.001),
    ("", 1.0),
    ("K", 1e3),
    ("M", 1e6),
    ("G", 1e9),
    ("T", 1e12),
    ("P", 1e15),
];

/// Where the empty prefix is.
const BARE: usize = 1;

/// The units that can be scaled, in the order they are tried.
const BASE_UNITS: [&str; 7] = ["B/s", "Hz", "Pa", "B", "W", "V", "A"];

fn base_unit(unit: &str) -> Option<&'static str> {
    let same = |base: &&&str| unit.eq_ignore_ascii_case(base);
    BASE_UNITS.iter().find(same).copied()
}

/// Splits a unit such as `MB/s` into its base unit and the factor of its prefix.
fn split(unit: &str) -> Option<(&'static str, f64)> {
    let unit = unit.trim();
    // Bare units first, so that `Pa` is pascal and not peta-ampere.
    if let Some(base) = base_unit(unit) {
        return Some((base, 1.0));
    }
    PREFIXES.iter().find_map(|&(prefix, factor)| {
        let rest = match prefix {
            "" => None,
            // Kilo is written both ways; the other prefixes are case sensitive.
            "K" => unit.strip_prefix(['K', 'k']),
            _ => unit.strip_prefix(prefix),
        };
        Some((base_unit(rest?)?, factor))
    })
}

/// The value between 1 and 999 with the matching unit; `None` when the unit is unknown or
/// the value is zero or not finite.
pub(crate) fn scale(value: f64, unit: &str) -> Option<(f64, String)> {
    let (base, factor) = split(unit)?;
    let value = value * factor;
    let mut magnitude = value.abs();
    if magnitude == 0.0 || !magnitude.is_finite() {
        return None;
    }
    // Bytes never go down to "mB".
    let lowest = usize::from(base.starts_with('B'));
    let mut index = BARE;
    while magnitude >= 1000.0 && index < PREFIXES.len() - 1 {
        index += 1;
        magnitude /= 1000.0;
    }
    while magnitude < 1.0 && index > lowest {
        index -= 1;
        magnitude *= 1000.0;
    }
    let (prefix, divisor) = PREFIXES[index];
    Some((value / divisor, format!("{prefix}{base}")))
}
