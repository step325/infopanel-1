//! The loading threads: started when there is work, up to [`THREADS`], and ended when
//! there is none.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use ip_svg::{Reader, Request};

use super::{Content, Loaded, fetch};
use crate::image::Network;
use crate::image::asset::NO_READER;

/// The most loading threads of one renderer.
pub(crate) const THREADS: usize = 8;

/// What a job does.
pub(super) enum Task {
    First { from_assets: bool },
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
    /// The answer of a job that did not give one of its own.
    fn failed(&self, reason: String) -> Loaded {
        let content = match self.task {
            Task::First { .. } => Content::First(Err(reason)),
            Task::Sized { size, .. } => Content::Sized(size, Err(reason)),
        };
        Loaded {
            key: self.key.clone(),
            ticket: self.ticket,
            content,
        }
    }

    fn content(&self) -> Content {
        match &self.task {
            &Task::First { from_assets } => {
                let network = self.network.as_ref();
                let svg = self.svg.as_ref();
                Content::First(fetch::first(&self.key, from_assets, network, svg))
            }
            Task::Sized { bytes, size } => {
                let svg = self.svg.as_ref().ok_or_else(|| NO_READER.to_owned());
                let asked = Request::Size(size.0, size.1);
                Content::Sized(*size, svg.and_then(|svg| svg.draw(bytes, asked)))
            }
        }
    }

    fn run(&self) -> Loaded {
        let content = catch_unwind(AssertUnwindSafe(|| self.content()));
        match content {
            Ok(content) => Loaded {
                key: self.key.clone(),
                ticket: self.ticket,
                content,
            },
            // The thread and its place stay.
            Err(_) => self.failed("the load stopped".to_owned()),
        }
    }
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    workers: usize,
}

/// The line of jobs and the threads that take them.
#[derive(Clone, Default)]
pub(super) struct Pool(Arc<Mutex<Queue>>);

impl Pool {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        // A count and a line stay right whoever panicked holding them.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Puts `job` in line, and starts a thread for it when one more may run. Gives the
    /// failure back when there is no thread that could ever take it.
    pub(super) fn submit(&self, job: Job, answers: &Sender<Loaded>) -> Result<(), Loaded> {
        let mut queue = self.lock();
        queue.jobs.push_back(job);
        if queue.workers >= THREADS {
            return Ok(());
        }
        let (pool, answers) = (self.clone(), answers.clone());
        let thread = thread::Builder::new().name("image-loader".to_owned());
        // The thread waits for the lock held here before it looks at the line.
        match thread.spawn(move || pool.work(&answers)) {
            Ok(_) => queue.workers += 1,
            Err(error) if queue.workers == 0 => {
                if let Some(job) = queue.jobs.pop_back() {
                    return Err(job.failed(error.to_string()));
                }
            }
            // The others get to it.
            Err(_) => {}
        }
        Ok(())
    }

    fn work(&self, answers: &Sender<Loaded>) {
        loop {
            let job = {
                let mut queue = self.lock();
                let Some(job) = queue.jobs.pop_front() else {
                    queue.workers -= 1;
                    return;
                };
                job
            };
            if answers.send(job.run()).is_err() {
                // The renderer is gone, and nobody wants any answer.
                let mut queue = self.lock();
                queue.jobs.clear();
                queue.workers -= 1;
                return;
            }
        }
    }
}
