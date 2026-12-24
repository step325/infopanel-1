//! The side of the helper process: the file on standard input, the answer on standard
//! output. It takes no arguments and opens no file that a document names.
//!
//! The answer is one line, `ok <width> <height> <canvas width> <canvas height> <bytes>`
//! followed by the document, or `error <reason>`. The environment variable
//! `INFOPANEL_SVG_FONT`, when set, names the family of the texts that name none.

use std::io::{self, Read, Write};
use std::thread;
use std::time::Duration;

use crate::{LARGEST, Plain, normalize};

/// The most the helper may allocate: its binary sets the allocator so.
pub const MEMORY_LIMIT: usize = 512 * 1024 * 1024;
/// A helper nobody waits for any more does not stay around.
const LIFE: Duration = Duration::from_secs(15);
/// The variable that names the family of the texts that name none.
pub(crate) const FAMILY: &str = "INFOPANEL_SVG_FONT";
/// The exit code of a helper that ran out of time.
pub(crate) const OUT_OF_TIME: i32 = 3;

/// The whole work of the helper.
pub fn main() {
    // A hostile file makes the helper abort: that must not fill the disk with dumps.
    // Lowering a limit is always allowed; were it not, the picture is still read.
    #[cfg(unix)]
    let _ = rlimit::Resource::CORE.set(0, 0);
    let watch = thread::Builder::new().spawn(|| {
        thread::sleep(LIFE);
        std::process::exit(OUT_OF_TIME);
    });
    let answer = watch
        .map_err(|error| error.to_string())
        .and_then(|_| read());
    // A client that has gone away wants no answer.
    let _ = write(&mut io::stdout().lock(), answer);
}

fn read() -> Result<Plain, String> {
    let mut bytes = Vec::new();
    let mut input = io::stdin().lock().take(LARGEST as u64 + 1);
    let read = input.read_to_end(&mut bytes);
    read.map_err(|error| error.to_string())?;
    if bytes.len() > LARGEST {
        return Err("the SVG is too large".to_owned());
    }
    normalize::normalize(&bytes)
}

fn write(out: &mut impl Write, answer: Result<Plain, String>) -> io::Result<()> {
    match answer {
        Ok(plain) => {
            let Plain {
                document,
                canvas,
                size,
            } = plain;
            let length = document.len();
            writeln!(
                out,
                "ok {} {} {} {} {length}",
                size.0, size.1, canvas.0, canvas.1
            )?;
            out.write_all(document.as_bytes())?;
        }
        Err(reason) => writeln!(out, "error {}", reason.replace(['\r', '\n'], " "))?,
    }
    out.flush()
}
