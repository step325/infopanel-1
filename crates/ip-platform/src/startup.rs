//! What is set once for the whole process, before anything else.

use std::sync::OnceLock;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// Why the junctions of others are still followed, if Windows refused to stop.
static FOLLOWED: OnceLock<String> = OnceLock::new();

/// To be called first thing by the program, before anything of the data folder is
/// opened. On Windows:
///
/// - no error windows for a crash or a missing disk, here and in the processes started
///   from here, which inherit it: a helper that falls, such as the reader of the SVG
///   files on a file made to break it, must not stop the user with a dialog;
/// - the DPI of each monitor, so that positions and sizes are physical pixels, as the
///   manifest of the original asks (`Resources/app.manifest:16-17`);
/// - no junction made without the rights of an administrator is followed, where Windows
///   offers it (the "redirection trust" policy): see [`junctions_followed`].
///
/// Elsewhere it does nothing.
pub fn prepare_process() {
    #[cfg(windows)]
    if let Err(error) = windows::prepare() {
        // Said the same way each time it is called.
        let _ = FOLLOWED.set(format!(
            "Windows does not refuse the junctions made without the rights of an \
             administrator ({error}): links are still checked before each write"
        ));
    }
}

/// What to write in the log when [`prepare_process`] could not have Windows refuse the
/// junctions of others, as on a system that does not know the policy.
pub fn junctions_followed() -> Option<&'static str> {
    FOLLOWED.get().map(String::as_str)
}
