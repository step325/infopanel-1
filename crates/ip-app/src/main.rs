//! `infopanel-rs`.

use std::process::ExitCode;

fn main() -> ExitCode {
    // First of all: no error windows of crashes, and physical pixels on every monitor.
    ip_platform::prepare_process();
    let arguments = std::env::args_os().skip(1);
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    ExitCode::from(ip_app::app::run_cli(arguments, &mut out, &mut err))
}
