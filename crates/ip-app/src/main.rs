//! `infopanel-rs`.

use std::process::ExitCode;

fn main() -> ExitCode {
    // The very first instruction, before the log, the folders and any thread: the
    // program is elevated, and what it inherited was chosen by a user who need not be.
    let hardened = ip_platform::harden_environment();
    // Then: no error windows of crashes, and physical pixels on every monitor. No test
    // sees this call: what it sets is observed on Windows alone.
    ip_platform::prepare_process();
    let arguments = std::env::args_os().skip(1);
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let code = ip_app::app::run_hardened(hardened, arguments, &mut out, &mut err);
    ExitCode::from(code)
}
