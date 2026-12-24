//! The log: one file a day, a new one at the size limit, the newest files kept, and the
//! shape of the lines of the original (`App.xaml.cs:102-109`). A log that cannot be
//! written never stops the program.
//!
//! The log of the data folder of the elevated program follows its rule about links: one
//! that is refused gives no log file, which is told to the console once.

mod echo;
mod files;
mod line;

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ip_dotnet::DateTimeValue;
use ip_store::DataDir;

use echo::Echo;
use files::Files;
use line::line;

/// How grave a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Something that happened.
    Info,
    /// Something missing the program can do without.
    Warning,
    /// Something that failed.
    Error,
    /// Something that ends the program.
    Fatal,
}

impl Level {
    /// The three letters of `{Level:u3}`.
    fn letters(self) -> &'static str {
        match self {
            Self::Info => "INF",
            Self::Warning => "WRN",
            Self::Error => "ERR",
            Self::Fatal => "FTL",
        }
    }
}

/// How large a file may be and how many are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Bytes of one file.
    pub max_bytes: u64,
    /// Files kept, the current one included.
    pub files: usize,
}

impl Default for Limits {
    /// 100 MB and 7 files, as the original.
    fn default() -> Self {
        Self {
            max_bytes: 104_857_600,
            files: 7,
        }
    }
}

type Clock = Box<dyn Fn() -> DateTimeValue + Send>;

struct Sink {
    files: Option<Files>,
    /// The lines of this level and above also go to the console.
    echo: Option<(Level, Echo)>,
    clock: Clock,
}

/// Where the lines go; clones write to the same place.
#[derive(Clone)]
pub struct Log(Arc<Mutex<Sink>>);

impl Log {
    fn with(files: Option<Files>) -> Self {
        Self(Arc::new(Mutex::new(Sink {
            files,
            echo: None,
            clock: Box::new(crate::clock::local_now),
        })))
    }

    /// A log in the files of `folder`, created at the first line.
    pub fn to_folder(folder: &Path, limits: Limits) -> Self {
        Self::in_data(DataDir::new(folder), folder, limits)
    }

    /// The same for a `folder` of the data folder `data`, asked before anything is
    /// written: in its strict mode a link on the way, or a file with another name,
    /// gives no log file.
    pub fn in_data(data: DataDir, folder: &Path, limits: Limits) -> Self {
        Self::with(Some(Files::new(data, folder, limits)))
    }

    /// A log that keeps nothing.
    pub fn silent() -> Self {
        Self::with(None)
    }

    /// The same, writing the lines of `level` and above to the console too.
    #[must_use]
    pub fn echoing(self, level: Level) -> Self {
        self.echoing_into(level, std::io::stderr())
    }

    /// [`Log::echoing`] with another console.
    #[must_use]
    pub fn echoing_into(self, level: Level, console: impl Write + Send + 'static) -> Self {
        let echo = Echo::to(console).map(|echo| (level, echo));
        self.sink(|sink| sink.echo = echo);
        self
    }

    /// The same, taking the time of the lines from `clock`.
    #[must_use]
    pub fn with_clock(self, clock: impl Fn() -> DateTimeValue + Send + 'static) -> Self {
        self.sink(|sink| sink.clock = Box::new(clock));
        self
    }

    fn sink(&self, change: impl FnOnce(&mut Sink)) {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// Waits for the console to have the lines written so far, `limit` at most.
    pub fn settle(&self, limit: Duration) {
        let mut echo = None;
        self.sink(|sink| echo = sink.echo.as_ref().map(|(_, echo)| echo.clone()));
        // Waited for with the log free for who writes meanwhile.
        if let Some(echo) = echo {
            echo.settle(limit);
        }
    }

    /// Writes one line. `source` says which part of the program speaks.
    pub fn write(&self, level: Level, source: &str, message: &str) {
        self.sink(|sink| {
            let time = (sink.clock)();
            let line = line(time, level, source, message);
            if let Some(files) = &mut sink.files
                && let Err(why) = files.append(time, &line)
            {
                // No file from here on, so that it is said once.
                sink.files = None;
                let why = format!("no log file: {why}\n");
                match &sink.echo {
                    Some((_, console)) => console.line(&why),
                    // Nothing to do if there is no console either.
                    None => drop(std::io::stderr().write_all(why.as_bytes())),
                }
            }
            if let Some((echo, console)) = &sink.echo
                && level >= *echo
            {
                console.line(&line);
            }
        });
    }

    /// A line of level [`Level::Info`].
    pub fn info(&self, source: &str, message: &str) {
        self.write(Level::Info, source, message);
    }

    /// A line of level [`Level::Warning`].
    pub fn warning(&self, source: &str, message: &str) {
        self.write(Level::Warning, source, message);
    }

    /// A line of level [`Level::Error`].
    pub fn error(&self, source: &str, message: &str) {
        self.write(Level::Error, source, message);
    }
}
