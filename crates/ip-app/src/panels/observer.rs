//! What one panel tells, turned into its line of the board and of the log.

use ip_panels::{PanelDescription, PanelError, PanelEvent, PanelObserver};
use ip_ui::PanelProblem;

use super::board::Board;
use super::told::Told;
use super::wanted::Identity;
use crate::logging::Log;
use crate::mail::Mail;

pub(super) const SOURCE: &str = "panels";

/// Why a panel is not running, as the page says it.
fn problem(error: &PanelError) -> PanelProblem {
    match error {
        PanelError::NotFound => PanelProblem::NotFound,
        PanelError::Ambiguous => PanelProblem::Ambiguous,
        PanelError::Busy => PanelProblem::Busy,
        PanelError::OtherFamily => PanelProblem::OtherFamily,
        PanelError::NoVideoInterface => PanelProblem::NoVideoInterface,
        PanelError::Unfinished(_) => PanelProblem::Unfinished,
        other => PanelProblem::Other(other.to_string()),
    }
}

pub(super) struct Observer {
    pub(super) panel: Identity,
    pub(super) board: Board,
    pub(super) told: Told,
    pub(super) log: Log,
    pub(super) mail: Mail,
}

impl Observer {
    fn opened(&self, description: &PanelDescription) {
        let facts = self.told.facts();
        let size = (description.width, description.height);
        self.board.update(&self.panel, |report| {
            report.status.running = true;
            report.status.problem = None;
            report.status.firmware.clone_from(&facts.firmware);
            report.status.details.clone_from(&facts.details);
            report.facts = facts;
            report.size = Some(size);
        });
        let said = format!("{}: open, {}", self.panel.name(), description.model);
        self.log.info(SOURCE, &said);
    }

    /// Said once for as long as it stays the same.
    fn failed(&self, why: PanelProblem) {
        let before = self.board.get(&self.panel);
        if before.is_none_or(|report| report.status.problem.as_ref() != Some(&why)) {
            let said = format!("{}: {why}", self.panel.name());
            self.log.warning(SOURCE, &said);
        }
        self.board.update(&self.panel, |report| {
            report.status.running = false;
            report.status.problem = Some(why);
        });
    }

    /// The thread that draws could not be started.
    pub(super) fn cannot_draw(&self, why: &std::io::Error) {
        self.failed(PanelProblem::Other(why.to_string()));
        self.mail.wake();
    }
}

impl PanelObserver for Observer {
    fn event(&mut self, event: PanelEvent<'_>) {
        match event {
            PanelEvent::Opened(description) => self.opened(description),
            PanelEvent::Sent { fps, frame_time } => {
                let millis = u64::try_from(frame_time.as_millis()).unwrap_or(u64::MAX);
                self.board.update(&self.panel, |report| {
                    report.status.frames_per_second = fps;
                    report.status.frame_time_ms = millis;
                });
                return;
            }
            PanelEvent::Dropped(error) => {
                let said = format!("{}: picture not sent: {error}", self.panel.name());
                self.log.warning(SOURCE, &said);
                return;
            }
            PanelEvent::Failed(error) => self.failed(problem(error)),
            PanelEvent::Closed => self.board.update(&self.panel, |report| {
                report.status.running = false;
                report.status.frames_per_second = 0;
                report.status.frame_time_ms = 0;
            }),
        }
        self.mail.wake();
    }
}
