//! The side of the helper process: the request and the file on standard input, the answer
//! on standard output, as `protocol.rs` says:
//!
//! - request: one line, `measure`, `natural` or `size <width> <height>`, then the file up
//!   to the end;
//! - answer: `ok <natural width> <natural height> <width> <height> <left> <top> <right>
//!   <bottom>` on one line, then `(left + width + right) * (top + height + bottom) * 4`
//!   bytes of BGRA with premultiplied alpha; or `error <reason>` on one line.
//!
//! It takes no arguments and opens no file that a document names. All the work a file can
//! ask for, reading and drawing, is done here: its memory is capped by the allocator of
//! the binary, its time by the client, and what it dies of ends this process only. The
//! environment variable `INFOPANEL_SVG_FONT`, when set, names the family of the texts
//! that name none.

use std::io::{self, BufRead, Read, Write};
use std::thread;
use std::time::Duration;

use crate::protocol::{Header, Request};
use crate::{LARGEST, document, raster};

/// The most the helper may allocate: its binary sets the allocator so. Everything that
/// reads and draws is Rust, so all of it is counted.
pub const MEMORY_LIMIT: usize = 512 * 1024 * 1024;
/// A helper nobody waits for any more does not stay around.
const LIFE: Duration = Duration::from_secs(15);
/// The variable that names the family of the texts that name none.
pub(crate) const FAMILY: &str = "INFOPANEL_SVG_FONT";
/// The exit code of a helper that ran out of time.
pub(crate) const OUT_OF_TIME: i32 = 3;
/// `usvg` goes down one call per level, to 1024 levels, and so does `resvg`: more than
/// the main thread takes on every system.
const STACK: usize = 32 * 1024 * 1024;
/// No request is longer.
const LINE: u64 = 64;
/// No reason is longer on the wire.
const REASON: usize = 500;

/// The whole work of the helper.
pub fn main() {
    // A hostile file makes the helper abort: that must not fill the disk with dumps.
    // Lowering a limit is always allowed; were it not, the picture is still drawn.
    #[cfg(unix)]
    let _ = rlimit::Resource::CORE.set(0, 0);
    let watch = thread::Builder::new().spawn(|| {
        thread::sleep(LIFE);
        std::process::exit(OUT_OF_TIME);
    });
    let answer = watch
        .map_err(|error| error.to_string())
        .and_then(|_| on_a_large_stack());
    // A client that has gone away wants no answer.
    let _ = write(&mut io::stdout().lock(), answer);
}

fn on_a_large_stack() -> Result<(Header, Vec<u8>), String> {
    let thread = thread::Builder::new().stack_size(STACK).spawn(work);
    let thread = thread.map_err(|error| error.to_string())?;
    // A panic of the parser loses the picture only.
    thread.join().map_err(|_| "the SVG cannot be drawn")?
}

fn work() -> Result<(Header, Vec<u8>), String> {
    let (request, bytes) = read(&mut io::stdin().lock())?;
    raster::draw(&document::read(&bytes)?, request)
}

fn read(input: &mut impl BufRead) -> Result<(Request, Vec<u8>), String> {
    let failed = |error: io::Error| error.to_string();
    let mut line = String::new();
    input.take(LINE).read_line(&mut line).map_err(failed)?;
    let request = Request::parse(&line).ok_or("the request is not one")?;
    if !request.within_limits() {
        return Err("the size asked for is out of limits".to_owned());
    }
    let mut bytes = Vec::new();
    let mut file = input.take(LARGEST as u64 + 1);
    file.read_to_end(&mut bytes).map_err(failed)?;
    if bytes.len() > LARGEST {
        return Err("the SVG is too large".to_owned());
    }
    Ok((request, bytes))
}

fn write(out: &mut impl Write, answer: Result<(Header, Vec<u8>), String>) -> io::Result<()> {
    match answer {
        Ok((header, pixels)) => {
            out.write_all(header.line().as_bytes())?;
            out.write_all(&pixels)?;
        }
        Err(reason) => {
            let reason: String = reason.chars().take(REASON).collect();
            writeln!(out, "error {}", reason.replace(['\r', '\n'], " "))?;
        }
    }
    out.flush()
}
