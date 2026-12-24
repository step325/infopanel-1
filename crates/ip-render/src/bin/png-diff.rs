//! Compares two PNG files: `png-diff [--tolerance N] reference.png actual.png [diff.png]`.
//!
//! Exit code 0 when no pixel has a channel further than the tolerance, 1 when some
//! have, 2 on an error. The third file gets the differences in red.

use std::error::Error;
use std::io::{Write, stderr, stdout};
use std::process::ExitCode;

use ip_render::{Pixels, compare};

const USAGE: &str = "usage: png-diff [--tolerance N] reference.png actual.png [diff.png]";

fn read(path: &str) -> Result<Pixels, Box<dyn Error>> {
    let bytes = std::fs::read(path).map_err(|error| format!("{path}: {error}"))?;
    Ok(Pixels::from_png(&bytes).map_err(|error| format!("{path}: {error}"))?)
}

fn run(mut arguments: Vec<String>) -> Result<bool, Box<dyn Error>> {
    let mut tolerance = 0;
    if arguments.first().is_some_and(|a| a == "--tolerance") {
        tolerance = arguments.get(1).ok_or(USAGE)?.parse()?;
        arguments.drain(..2);
    }
    let (reference, actual, diff) = match arguments.as_slice() {
        [reference, actual] => (reference, actual, None),
        [reference, actual, diff] => (reference, actual, Some(diff)),
        _ => return Err(USAGE.into()),
    };
    let reference = read(reference)?;
    let comparison = compare(&reference, &read(actual)?, tolerance)?;
    let total = u64::from(reference.width()) * u64::from(reference.height());
    writeln!(
        stdout(),
        "max {}, mean {:.4}, over tolerance {tolerance}: {} of {total} pixels",
        comparison.max_delta,
        comparison.mean_delta,
        comparison.different
    )?;
    if let Some(path) = diff {
        std::fs::write(path, comparison.diff.to_png()?)?;
    }
    Ok(comparison.different == 0)
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            // Nothing can be done if even the error cannot be written.
            let _ = writeln!(stderr(), "{error}");
            ExitCode::from(2)
        }
    }
}
