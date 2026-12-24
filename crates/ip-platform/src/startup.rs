//! What is set once for the whole process, before anything else.

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// To be called first thing by the program. On Windows:
///
/// - no error windows for a crash or a missing disk, here and in the processes started
///   from here, which inherit it: a helper that falls, such as the reader of the SVG
///   files on a file made to break it, must not stop the user with a dialog;
/// - the DPI of each monitor, so that positions and sizes are physical pixels, as the
///   manifest of the original asks (`Resources/app.manifest:16-17`).
///
/// Elsewhere it does nothing.
pub fn prepare_process() {
    #[cfg(windows)]
    windows::prepare();
}
