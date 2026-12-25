//! The program `infopanel-rs`: start, services, command line, log and end.
//!
//! The order at start is that of [`app::run_window`]: the process is prepared, the data
//! folder is claimed, filled at the first start with a copy of that of the C# program,
//! the log is opened, settings and profiles are read, the sensor sources are started,
//! one thread draws the profiles somebody looks at, and the main window of `ip-ui` opens
//! with the [`Program`] behind it.
//!
//! The main window lives on the main thread, as `winit` asks, and with it the state of
//! the interface and the program: what is saved, what is drawn and which overlay windows
//! are open are decided there. The overlay windows have a thread of their own
//! (`ip-overlay`), the drawing another, which hands them frames: only bytes cross.
//!
//! The band with the frames per second is drawn for the overlay windows alone, as in the
//! original: the profile is drawn once and, when it shows the band, a second copy of the
//! frame gets it; previews, canvas and whoever else asks get the frame without.
//!
//! The overlay windows are also where a profile is edited, as in the original: the mouse
//! and the keyboard go to the one editing session of the edited profile, that of the
//! Design page, and while something is selected its window, alone, shows the grid, the
//! blinking boxes and the group a drag would enter.
//!
//! Differences from the original, as it is now:
//!
//! - a second start asks the first to show its windows and ends; only when the first
//!   does not answer does it propose to end it, on Windows, where the original always
//!   does (`App.xaml.cs:270-306`);
//! - the numbers and dates of a language are read from the system on Windows only;
//!   elsewhere only Italian, English, German and French are reproduced;
//! - the notification of a new version is a balloon of the notification icon, whose
//!   click opens the updates page, where the original shows a toast with a button;
//! - the program is a console one, for its commands: started to show its windows in a
//!   console opened for it alone, it leaves it; started from a terminal, it writes the
//!   log there too;
//! - a window that is moved or resized is saved half a second later, where the original
//!   waits for "Save position" in its menu: there is no menu here yet;
//! - the grid, the boxes and the hovered group are on the overlay window only, where the
//!   original draws them for panels and web page too;
//! - a left press on the window of another profile drops the selection and nothing
//!   else, where the original starts a drag of the selected elements if the point falls
//!   on their rectangles; and the first press beside the selection always moves the
//!   window, which the original does not do while its deselection is still on the way;
//! - the web server answers the name of the computer only when it listens where others
//!   can reach it, and a profile nobody else shows is drawn only while somebody asks
//!   for it;
//! - a hotkey of a panel changes all eight families of panels, where the original
//!   changes five;
//! - the start with Windows is a task of our own, written only for a program that nobody
//!   but administrators can change, and it arrives off from the data of the original;
//! - videos need `ffmpeg.exe` beside the program, on Windows nowhere else;
//! - a plugin the user adds is run only if nobody but administrators can change its
//!   folder, and those of the C# program are not taken along;
//! - a LibreHardwareMonitor already open can be read in place of the helper;
//! - nothing is sent anywhere when something fails: the report is a local file.

pub mod app;
mod autostart;
pub mod cli;
pub mod clock;
pub mod crash;
mod drawing;
mod error;
mod fps;
mod hook;
mod latest;
pub mod locale;
pub mod logging;
mod mail;
pub mod network;
mod panels;
mod plugins;
mod program;
mod publish;
mod redact;
mod relink;
mod saving;
mod scenes;
pub mod service;
pub mod session;
mod shell;
mod sources;
pub mod startup;
mod studio;
mod system;
pub mod takeover;
pub mod tools;
mod web;

pub use autostart::StartupTask;
pub use error::AppError;
pub use mail::{Inbox, Mail, Unheard, mailbox};
pub use panels::{Hardware, SystemHardware};
pub use plugins::{Guard, PluginSystem, Protected, SystemPlugins};
pub use program::Program;
pub use relink::rebind_imported;
pub use shell::{Shell, SystemShell};
