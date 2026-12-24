//! The side of the program: starts the helper for one file and does not trust what it
//! says. The program never parses nor draws an SVG: it gets pixels, of a size it has
//! checked, or an error.

mod answer;
mod process;
mod turn;

use std::path::PathBuf;
use std::time::Duration;

use crate::LARGEST;
use crate::protocol::{Picture, Request};
pub use process::may_pass;

/// How long a helper may take before it is killed, when not told otherwise.
pub const DEFAULT_LIMIT: Duration = Duration::from_secs(5);

/// Draws SVG files through the `infopanel-svg` helper.
#[derive(Debug, Clone)]
pub struct Reader {
    program: PathBuf,
    limit: Duration,
    family: Option<String>,
}

impl Reader {
    /// A reader that starts the helper at `program`.
    pub fn new(program: PathBuf) -> Self {
        Self {
            program,
            limit: DEFAULT_LIMIT,
            family: None,
        }
    }

    /// The same, giving the helper `limit` for each picture. A helper ends by itself
    /// after 15 s whatever the limit.
    pub fn with_limit(self, limit: Duration) -> Self {
        Self { limit, ..self }
    }

    /// The same, with the family of the texts that name none or one not installed:
    /// without it, the sans-serif of the system as `fontdb` finds it. The helper is told
    /// through its environment, as it takes no arguments.
    pub fn with_font_family(self, family: String) -> Self {
        Self {
            family: Some(family),
            ..self
        }
    }

    /// Draws a file, which may take long: not for the drawing thread. See
    /// [`draw_from`](Reader::draw_from).
    pub fn draw(&self, bytes: &[u8], request: Request) -> Result<Picture, String> {
        let drawn = self.draw_from(|| Ok(bytes), request);
        drawn.map(|(_, picture)| picture)
    }

    /// Draws the file `source` gives, and hands it back with the picture. No more than
    /// two helpers run at once in the whole program: the others wait their turn here, in
    /// the order they came, and their time starts when their helper does. `source` is
    /// called once the turn has come, so that nobody waiting holds a file.
    pub fn draw_from<B: AsRef<[u8]>>(
        &self,
        source: impl FnOnce() -> Result<B, String>,
        request: Request,
    ) -> Result<(B, Picture), String> {
        if !request.within_limits() {
            return Err("the size asked for is out of limits".to_owned());
        }
        let _turn = turn::take();
        let bytes = source()?;
        if bytes.as_ref().len() > LARGEST {
            return Err("the SVG is too large".to_owned());
        }
        let family = self.family.as_deref();
        let run = process::Run {
            program: &self.program,
            family,
            limit: self.limit,
        };
        let picture = run.draw(bytes.as_ref(), request)?;
        Ok((bytes, picture))
    }
}
