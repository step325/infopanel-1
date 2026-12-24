//! The loading threads, in three lines: the disk, the web and the SVG helper. Each
//! starts them when there is work, up to its own number, and ends them when there is
//! none.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use super::Loaded;
use super::job::{Job, Task};
use super::room::{Turn, Waiting};

/// The most threads reading the disk, and as many downloading.
pub(crate) const THREADS: usize = 8;
/// As many as the helpers that may run at once: more would only wait for one.
const SVG_THREADS: usize = 2;

/// Which line a job waits in.
#[derive(Debug, Clone, Copy)]
pub(super) enum Lane {
    Disk,
    Web,
    Svg,
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    workers: usize,
}

/// One line of jobs and the threads that take them.
#[derive(Clone, Default)]
struct Line(Arc<Mutex<Queue>>);

impl Line {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        // A count and a line stay right whoever panicked holding them.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The three lines.
#[derive(Clone, Default)]
pub(super) struct Pool {
    disk: Line,
    web: Line,
    svg: Line,
    /// The downloaded files that wait for the helper.
    waiting: Waiting,
}

impl Pool {
    fn line(&self, lane: Lane) -> (&Line, usize) {
        match lane {
            Lane::Disk => (&self.disk, THREADS),
            Lane::Web => (&self.web, THREADS),
            Lane::Svg => (&self.svg, SVG_THREADS),
        }
    }

    /// Puts `job` in its line, and starts a thread for it when one more may run. Gives
    /// the failure back when there is no thread that could ever take it.
    pub(super) fn submit(&self, job: Job, answers: &Sender<Loaded>) -> Result<(), Loaded> {
        let lane = job.lane();
        let (line, most) = self.line(lane);
        let mut queue = line.lock();
        queue.jobs.push_back(job);
        if queue.workers >= most {
            return Ok(());
        }
        let (pool, answers) = (self.clone(), answers.clone());
        let thread = thread::Builder::new().name("image-loader".to_owned());
        // The thread waits for the lock held here before it looks at the line.
        match thread.spawn(move || pool.work(lane, &answers)) {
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

    /// What one job leaves to be done: an answer to send, or another job.
    fn run(&self, job: Job, answers: &Sender<Loaded>) -> Option<Loaded> {
        let content = catch_unwind(AssertUnwindSafe(|| job.step()));
        match content {
            Ok(Ok(next)) => self.follow(next, answers),
            Ok(Err(loaded)) => Some(loaded),
            // The thread and its place stay.
            Err(_) => Some(job.failed("the load stopped".to_owned())),
        }
    }

    /// Puts the job that follows in its line. A downloaded SVG with no room to wait
    /// there is measured by the thread that has it, or dropped for now (`room`).
    fn follow(&self, mut next: Job, answers: &Sender<Loaded>) -> Option<Loaded> {
        let again = next.then(Task::First { from_assets: false });
        if let Task::Measure(bytes, room) = &mut next.task {
            match self.waiting.turn(bytes.len(), again) {
                Turn::Wait(taken) => *room = Some(taken),
                Turn::Measure(_place) => return self.run(next, answers),
                Turn::Later => return None,
            }
        }
        self.submit(next, answers).err()
    }

    /// Starts again the downloads whose turn has come.
    fn resume(&self, answers: &Sender<Loaded>) {
        for job in self.waiting.due() {
            if let Err(failed) = self.submit(job, answers) {
                // Nobody left to tell when the renderer is gone.
                let _ = answers.send(failed);
            }
        }
    }

    fn work(&self, lane: Lane, answers: &Sender<Loaded>) {
        let (line, _) = self.line(lane);
        loop {
            let job = {
                let mut queue = line.lock();
                let Some(job) = queue.jobs.pop_front() else {
                    queue.workers -= 1;
                    return;
                };
                job
            };
            let answer = self.run(job, answers);
            self.resume(answers);
            if answer.is_some_and(|answer| answers.send(answer).is_err()) {
                // The renderer is gone, and nobody wants any answer.
                let mut queue = line.lock();
                queue.jobs.clear();
                queue.workers -= 1;
                return;
            }
        }
    }
}
