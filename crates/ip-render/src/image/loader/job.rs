//! One request to the loading threads, and what each step of it does.

use std::sync::Arc;

use ip_svg::{Reader, Request};

use super::pool::Lane;
use super::room::Room;
use super::{Content, Loaded, fetch};
use crate::image::Network;
use crate::image::asset::{NO_READER, Prepared};
use crate::image::source::is_url;

/// What a job does next.
pub(super) enum Task {
    /// Reads or downloads.
    First { from_assets: bool },
    /// Measures the SVG file the key names.
    MeasureFile,
    /// Measures a downloaded SVG, counted while it waits in the SVG line.
    Measure(Arc<[u8]>, Option<Room>),
    /// Draws an SVG in a box of this size.
    Sized { bytes: Arc<[u8]>, size: (u32, u32) },
}

/// One request, with what it needs as it was when asked.
pub(super) struct Job {
    pub(super) key: String,
    pub(super) ticket: u64,
    pub(super) task: Task,
    pub(super) network: Option<Arc<dyn Network>>,
    pub(super) svg: Option<Reader>,
}

impl Job {
    pub(super) fn lane(&self) -> Lane {
        match self.task {
            Task::First { .. } if is_url(&self.key) => Lane::Web,
            Task::First { .. } => Lane::Disk,
            _ => Lane::Svg,
        }
    }

    fn answer(&self, content: Content) -> Loaded {
        Loaded {
            key: self.key.clone(),
            ticket: self.ticket,
            content,
        }
    }

    /// The answer of a job that did not give one of its own.
    pub(super) fn failed(&self, reason: String) -> Loaded {
        self.answer(match self.task {
            Task::Sized { .. } => Content::Sized(Err(reason)),
            _ => Content::First(Err(reason)),
        })
    }

    /// The same request at another step.
    pub(super) fn then(&self, task: Task) -> Self {
        Self {
            key: self.key.clone(),
            ticket: self.ticket,
            task,
            network: self.network.clone(),
            svg: self.svg.clone(),
        }
    }

    /// Does this step: the job that follows it, or the answer.
    pub(super) fn step(&self) -> Result<Self, Loaded> {
        let svg = self.svg.as_ref();
        let content = match &self.task {
            &Task::First { from_assets } => {
                match fetch::first(&self.key, from_assets, self.network.as_ref()) {
                    Ok(fetch::Read::SvgFile) => return Ok(self.then(Task::MeasureFile)),
                    Ok(fetch::Read::SvgBytes(bytes)) => {
                        return Ok(self.then(Task::Measure(bytes.into(), None)));
                    }
                    Ok(fetch::Read::Raster(bytes)) => Content::First(Ok(Prepared::Raster(bytes))),
                    Err(reason) => Content::First(Err(reason)),
                }
            }
            Task::MeasureFile => Content::First(fetch::measure_file(&self.key, svg)),
            Task::Measure(bytes, _) => {
                Content::First(Prepared::measured(|| Ok(bytes.clone()), svg))
            }
            Task::Sized { bytes, size } => {
                let svg = svg.ok_or_else(|| NO_READER.to_owned());
                let asked = Request::Size(size.0, size.1);
                Content::Sized(svg.and_then(|svg| svg.draw(bytes, asked)))
            }
        };
        Err(self.answer(content))
    }
}
