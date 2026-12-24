//! The Windows launcher for real: this test program is also the host it launches. Run with
//! `cargo xwin test` on Linux (Wine) or `cargo test` on Windows. It checks the pipe, the job
//! objects and the access list, not the .NET host, which `host_live.rs` does.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

#[cfg(windows)]
mod windows_host;

#[cfg(windows)]
fn main() {
    windows_host::main();
}

#[cfg(not(windows))]
fn main() {}
