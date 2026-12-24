//! A second start that finds the program not answering offers to end it, as the original
//! does with any other instance (`App.xaml.cs:270-306`).

use ip_platform::{Answer, Claim, PlatformError};

/// What the system does about another program that does not answer.
pub trait OtherProgram {
    /// A hold on a process, so that its number stays its own meanwhile.
    type Process;

    /// The process of this number, if it is another one of this program.
    fn find(&self, number: u32) -> Option<Self::Process>;

    /// Asks the user whether to end it.
    fn ask(&self, number: u32) -> bool;

    /// Ends it and waits for its end; `false` if it is still there.
    fn end(&self, process: Self::Process) -> bool;
}

/// `claim`, and when the holder does not answer and is this program, once more after
/// ending it, if the user agrees. `None` when the user chose to leave it running.
pub fn claim_or_end_other<O: OtherProgram>(
    other: &O,
    mut claim: impl FnMut() -> Result<Claim, PlatformError>,
) -> Result<Option<Claim>, PlatformError> {
    let found = claim()?;
    let Claim::Running {
        answer: Answer::Silent,
        process: Some(number),
    } = found
    else {
        return Ok(Some(found));
    };
    let Some(process) = other.find(number) else {
        return Ok(Some(found));
    };
    if !other.ask(number) {
        return Ok(None);
    }
    if !other.end(process) {
        return Ok(Some(found));
    }
    claim().map(Some)
}

/// Whether two program files are the same program: the same file name, in any case. The
/// original compares the process names.
pub fn same_program(one: &str, other: &str) -> bool {
    let name = |path: &str| {
        let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
        name.to_lowercase()
    };
    !name(one).is_empty() && name(one) == name(other)
}
