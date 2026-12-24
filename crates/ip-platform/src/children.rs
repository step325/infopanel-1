//! The programs this one starts end with it, however it ends: the reader of the SVG
//! files, `ffmpeg` and `ffprobe`, and the helpers, which also have jobs of their own
//! (`JobObject.cs`).

use crate::PlatformError;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// On Windows, puts this process in a job that ends every process of it when the last
/// handle closes, which Windows does when this process ends, also by a crash. What this
/// process starts afterwards is in the job too, and so is what that starts. What is
/// opened through Explorer is started by Explorer and is not.
///
/// To be called once by the program, before it starts anything. Elsewhere it does
/// nothing: there a child ends when its pipe to the program closes.
pub fn end_children_with_the_program() -> Result<(), PlatformError> {
    #[cfg(windows)]
    {
        windows::hold_own_process()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}
