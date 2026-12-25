//! The program from its command line to its end.

mod claim;
mod refused;
mod window;

use std::ffi::OsString;
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use ip_overlay::Overlays;
use ip_platform::AppFolders;
use ip_ui::AppState;

use crate::AppError;
use crate::autostart::{StartupTask, system_task};
use crate::cli::{Command, Options, USAGE, parse};
use crate::panels::{Hardware, SystemHardware};
use crate::plugins::{PluginSystem, SystemPlugins};
use crate::program::Program;
use crate::service::Cancel;
use crate::session::Event;
use crate::shell::{Shell, SystemShell};
use crate::startup;

pub use refused::run_hardened;
pub use window::{Channel, run_window};

use window::run_moved;

/// Windows ends a program five seconds after its console is closed.
const CLOSING: Duration = Duration::from_millis(4500);

/// Where the program works and how.
#[derive(Debug, Clone)]
pub struct Wiring {
    /// Data, logs and program folders.
    pub folders: AppFolders,
    /// Invented sensors instead of HWiNFO.
    pub demo_sensors: bool,
    /// Where the USB panels are listed and opened.
    pub hardware: Arc<dyn Hardware>,
    /// Where the plugins meet the system.
    pub plugins: Arc<dyn PluginSystem>,
    /// The notification icon, the events of the system and the program in front.
    pub shell: Arc<dyn Shell>,
    /// The task of the start with Windows; `None` leaves it as it is.
    pub startup: Option<Arc<dyn StartupTask>>,
    /// This is the process of the program: the log also goes to the console and panics
    /// are reported.
    pub owns_process: bool,
}

/// The main window, on this thread, until the program ends.
fn main_window(state: AppState, program: Program) -> Result<(), AppError> {
    #[cfg(windows)]
    let hook = Some(crate::system::event_loop_hook(
        program.keyboard(),
        program.mail(),
    ));
    #[cfg(not(windows))]
    let hook = None;
    ip_ui::run(state, program, hook)?;
    Ok(())
}

/// The run of the process of the program; `stayed` says why it does not work beside
/// itself, if it does not.
fn start_program(wiring: &Wiring, stayed: Option<std::io::Error>) -> Result<(), AppError> {
    let (events, heard) = crate::mailbox();
    let ended = Cancel::default();
    let (quit, done) = (events.clone(), ended.clone());
    crate::system::on_console_end(move |dying| {
        let _ = quit.send(Event::Quit);
        if dying {
            done.wait(CLOSING);
        }
    });
    let channel = (events, heard);
    let ran = run_moved(wiring, stayed, channel, Overlays::start, main_window);
    ended.cancel();
    ran
}

fn execute(options: Options, out: &mut dyn Write) -> Result<(), AppError> {
    let wiring = |owns_process: bool| -> Result<Wiring, AppError> {
        Ok(Wiring {
            folders: startup::folders(options.data_dir.as_deref())?,
            demo_sensors: options.demo_sensors,
            hardware: Arc::new(SystemHardware),
            plugins: Arc::new(SystemPlugins),
            shell: Arc::new(SystemShell),
            startup: owns_process.then(system_task).flatten(),
            owns_process,
        })
    };
    match &options.command {
        Command::Version => writeln!(out, "infopanel-rs {}", env!("CARGO_PKG_VERSION"))?,
        Command::Help => out.write_all(USAGE.as_bytes())?,
        Command::ListDevices => crate::tools::list_devices(out)?,
        Command::DumpSensors => crate::tools::dump_sensors(&wiring(false)?, out)?,
        Command::RenderOnce { profile, output } => {
            // Its helpers and `ffmpeg` end with it, however it ends.
            if let Err(error) = ip_platform::end_children_with_the_program() {
                writeln!(out, "{error}")?;
            }
            crate::tools::render_once(&wiring(false)?, profile, output, out)?;
        }
        Command::Run => {
            // Before anything is started: from here on nothing needs a console.
            crate::system::leave_own_console();
            let wiring = wiring(true)?;
            // Its paths are absolute now: a second start, which may ask the user with a
            // window of the system, is beside the program too.
            let stayed = startup::work_in(&wiring.folders.program).err();
            start_program(&wiring, stayed)?;
        }
    }
    Ok(())
}

/// Does what the command line asks and gives the exit code: 0 done, 1 failed, 2 a
/// command line that is not understood.
pub fn run_cli(
    arguments: impl IntoIterator<Item = OsString>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let options = match parse(arguments) {
        Ok(options) => options,
        Err(error) => {
            // Nothing to do if the console is gone.
            let _ = writeln!(err, "{error}; try infopanel-rs --help");
            return 2;
        }
    };
    let running = options.command == Command::Run;
    let Err(error) = execute(options, out) else {
        return 0;
    };
    let _ = writeln!(err, "{error}");
    // The program that runs showed its windows, or the user chose to keep it.
    let done = matches!(
        &error,
        AppError::LeftRunning
            | AppError::AlreadyRunning {
                answer: ip_platform::Answer::Shown,
                ..
            }
    );
    if done {
        return 0;
    }
    // Started with a double click, the console closes before it can be read.
    if running {
        crate::system::notify(&error.to_string());
    }
    1
}
