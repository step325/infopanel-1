//! The program `infopanel-rs`: start, services, command line, log and end.
//!
//! The order at start is that of [`app::run_window`]: the process is prepared, the data
//! folder is claimed, filled at the first start with a copy of that of the C# program,
//! the log is opened, settings and profiles are read, the sensor sources are started and
//! one thread draws the profiles that the overlay windows show.
//!
//! Differences from the original, in this minimal form of the program:
//!
//! - a second start asks the first to show its windows and ends; only when the first
//!   does not answer does it propose to end it, on Windows, where the original always
//!   does (`App.xaml.cs:270-306`);
//! - the program in the foreground is not watched yet: with program-specific panels on,
//!   a profile bound to a program is not shown at all, as if its program were never in
//!   front (`ForegroundAppMonitor.ApplyVisibility`);
//! - the numbers and dates of a language are read from the system on Windows only;
//!   elsewhere only Italian, English, German and French are reproduced;
//! - there is no main window yet: the program ends when the last overlay window is
//!   closed (Alt+F4) or its console is (Ctrl+C), and does not start without an active
//!   profile;
//! - a window that is moved or resized is saved half a second later, where the original
//!   waits for "Save position" in its menu: there is no menu here yet;
//! - nothing is sent anywhere when something fails: the report is a local file.

pub mod app;
pub mod cli;
pub mod clock;
pub mod crash;
mod drawing;
mod error;
pub mod locale;
pub mod logging;
pub mod network;
mod redact;
mod scenes;
pub mod service;
pub mod session;
mod sources;
pub mod startup;
mod system;
pub mod takeover;
pub mod tools;

pub use error::AppError;
