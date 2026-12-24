//! Why the program, or one of its commands, cannot go on.

use ip_overlay::OverlayError;
use ip_platform::{Answer, PlatformError};
use ip_render::RenderError;
use ip_store::StoreError;
use thiserror::Error;

/// A failure that ends the program or the command.
#[derive(Debug, Error)]
pub enum AppError {
    /// The system refused something.
    #[error(transparent)]
    Platform(#[from] PlatformError),
    /// A file of the data folder cannot be read or written.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The overlay windows cannot be made.
    #[error(transparent)]
    Overlay(#[from] OverlayError),
    /// The picture cannot be drawn or saved.
    #[error(transparent)]
    Render(#[from] RenderError),
    /// A service cannot be started.
    #[error(transparent)]
    Service(#[from] crate::service::ServiceError),
    /// Writing the answer of a command failed.
    #[error("cannot write the answer: {0}")]
    Output(#[from] std::io::Error),
    /// Another instance holds the data folder.
    #[error("{}", already_running(.answer, .process))]
    AlreadyRunning {
        /// What came of asking it to show its windows.
        answer: Answer,
        /// Its process number, when known.
        process: Option<u32>,
    },
    /// The other one does not answer and the user chose to leave it.
    #[error("InfoPanel is already running and was left running")]
    LeftRunning,
    /// Every active profile waits for a program, which nothing watches yet.
    #[error(
        "every active profile is bound to a program, which is not watched yet, so there \
         is nothing to show; with the original program, before its data is copied, turn \
         program-specific panels off or clear the program names of a profile"
    )]
    OnlyProgramProfiles,
    /// There is nothing to show and no window to change that from.
    #[error(
        "no profile is active, so there is nothing to show; activate one with the \
         original program before its data is copied, or edit profiles.xml"
    )]
    NoActiveProfile,
    /// There is no list of profiles to draw from.
    #[error("there are no profiles yet: start the program once")]
    NoProfiles,
    /// The profile asked for is not in the list.
    #[error("there is no profile {wanted:?}; the profiles are: {known}")]
    UnknownProfile {
        /// What was asked.
        wanted: String,
        /// The names there are.
        known: String,
    },
}

fn already_running(answer: &Answer, process: &Option<u32>) -> String {
    let process = process.map_or_else(String::new, |id| format!(" (process {id})"));
    let what = match answer {
        Answer::Shown => "its windows have been shown",
        Answer::Silent => "it does not answer: end it from the Task Manager and start again",
        Answer::Unreachable => "it runs with more rights than this start and cannot be asked",
    };
    format!("InfoPanel is already running{process}: {what}")
}
