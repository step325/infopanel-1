//! The side of the program: starts the helper for one file and does not trust what it
//! says.

mod answer;
mod process;
mod turn;

use std::path::PathBuf;
use std::time::Duration;

use crate::{LARGEST, Plain};

/// How long a helper may take before it is killed.
const PATIENCE: Duration = Duration::from_secs(10);

/// Reads SVG files through the `infopanel-svg` helper.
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
            limit: PATIENCE,
            family: None,
        }
    }

    /// The same, giving the helper `limit` for each file.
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

    /// Reads a file, which may take long: not for the drawing thread. No more than two
    /// helpers run at once in the whole program: the others wait here, and their time
    /// starts when their helper does.
    pub fn read(&self, bytes: &[u8]) -> Result<Plain, String> {
        if bytes.len() > LARGEST {
            return Err("the SVG is too large".to_owned());
        }
        let _turn = turn::take();
        let family = self.family.as_deref();
        let output = process::run(&self.program, family, bytes, self.limit)?;
        answer::parse(output)
    }
}
