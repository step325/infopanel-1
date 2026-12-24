//! The bulk transfers over an endpoint made by the test: deadlines, short
//! writes, the rest of a long answer.

use std::collections::VecDeque;
use std::time::Duration;

use ip_transport::pipe::{Fault, Finished, InQueue, Pipe, needs_configuration, send};
use ip_transport::{Timeout, TransportError};

const WAIT: Timeout = Timeout::from_millis(100);

/// What the next transfer does: finish at once, or only once cancelled.
enum Next {
    Done(Result<(), Fault>, Vec<u8>),
    OnCancel(Vec<u8>),
    Never,
}

#[derive(Default)]
struct Scripted {
    next: VecDeque<Next>,
    /// Length of each submitted transfer.
    submitted: Vec<usize>,
    cancelled: bool,
}

impl Pipe for Scripted {
    fn max_packet_size(&self) -> usize {
        512
    }

    fn submit_out(&mut self, data: &[u8]) {
        self.submitted.push(data.len());
    }

    fn submit_in(&mut self, length: usize) {
        self.submitted.push(length);
    }

    fn wait(&mut self, _timeout: Duration) -> Option<Finished> {
        let finished = |status, data: Vec<u8>| Finished {
            status,
            actual: data.len(),
            data,
        };
        match self.next.front()? {
            Next::Never => None,
            Next::OnCancel(_) if !self.cancelled => None,
            _ => match self.next.pop_front()? {
                Next::Done(status, data) => Some(finished(status, data)),
                Next::OnCancel(data) => Some(finished(Err(Fault::Cancelled), data)),
                Next::Never => None,
            },
        }
    }

    fn cancel(&mut self) {
        self.cancelled = true;
    }
}

fn pipe(next: impl IntoIterator<Item = Next>) -> Scripted {
    Scripted {
        next: next.into_iter().collect(),
        ..Scripted::default()
    }
}

#[test]
fn a_write_must_leave_whole() {
    let mut whole = pipe([Next::Done(Ok(()), vec![0; 4])]);
    assert_eq!(send(&mut whole, &[0; 4], WAIT), Ok(()));
    let mut part = pipe([Next::Done(Ok(()), vec![0; 3])]);
    let short = TransportError::ShortWrite {
        expected: 4,
        written: 3,
    };
    assert_eq!(send(&mut part, &[0; 4], WAIT), Err(short));
}

#[test]
fn a_write_past_the_deadline_is_cancelled_and_says_how_much_left() {
    let mut late = pipe([Next::OnCancel(vec![0; 2])]);
    let timeout = TransportError::Timeout { transferred: 2 };
    assert_eq!(send(&mut late, &[0; 4], WAIT), Err(timeout));
    assert!(late.cancelled);
}

#[test]
fn a_transfer_that_does_not_even_come_back_is_given_up() {
    let mut lost = pipe([Next::Never]);
    let failed = send(&mut lost, &[0; 4], WAIT);
    assert!(matches!(failed, Err(TransportError::System(_))));
}

#[test]
fn the_faults_of_the_library_are_told_apart() {
    for (fault, error) in [
        (Fault::Stall, TransportError::Stalled),
        (Fault::Disconnected, TransportError::Disconnected),
        (
            Fault::Other("x".to_owned()),
            TransportError::System("x".to_owned()),
        ),
    ] {
        let mut failing = pipe([Next::Done(Err(fault), vec![])]);
        assert_eq!(send(&mut failing, &[1], WAIT), Err(error));
    }
}

#[test]
fn an_empty_write_is_a_zero_length_packet() {
    let mut zlp = pipe([Next::Done(Ok(()), vec![])]);
    assert_eq!(send(&mut zlp, &[], WAIT), Ok(()));
    assert_eq!(zlp.submitted, [0]);
}

// A read asks a multiple of the packet size and keeps what the buffer does not
// hold for the next one (`BulkTransport::read`).
#[test]
fn the_rest_of_a_long_answer_comes_first_in_the_next_reads() {
    let mut long = pipe([Next::Done(Ok(()), (0..10).collect())]);
    let mut queue = InQueue::default();
    let mut buffer = [0; 4];
    assert_eq!(queue.read(&mut long, &mut buffer, WAIT), Ok(4));
    assert_eq!(buffer, [0, 1, 2, 3]);
    assert_eq!(long.submitted, [512]);
    assert_eq!(queue.read(&mut long, &mut buffer, WAIT), Ok(4));
    assert_eq!(queue.read(&mut long, &mut buffer, WAIT), Ok(2));
    assert_eq!(buffer[..2], [8, 9]);
    assert_eq!(long.submitted, [512], "no transfer for what is kept");
}

#[test]
fn a_read_of_more_than_a_packet_asks_the_next_multiple() {
    let mut big = pipe([Next::Done(Ok(()), vec![7; 513])]);
    let mut buffer = [0; 513];
    assert_eq!(
        InQueue::default().read(&mut big, &mut buffer, WAIT),
        Ok(513)
    );
    assert_eq!(big.submitted, [1024]);
}

#[test]
fn a_read_past_the_deadline_counts_what_had_arrived() {
    let mut late = pipe([Next::OnCancel(vec![1, 2, 3])]);
    let failed = InQueue::default().read(&mut late, &mut [0; 8], WAIT);
    assert_eq!(failed, Err(TransportError::Timeout { transferred: 3 }));
}

#[test]
fn a_read_posted_before_the_write_is_taken_afterwards_or_cancelled() {
    let mut answering = pipe([Next::Done(Ok(()), vec![9])]);
    let mut queue = InQueue::default();
    let posted = queue.post(&mut answering, 4);
    assert_eq!(answering.submitted, [512]);
    let mut buffer = [0; 4];
    assert_eq!(
        queue.finish(&mut answering, posted, &mut buffer, WAIT),
        Ok(1)
    );
    let mut pending = pipe([Next::OnCancel(vec![])]);
    let posted = queue.post(&mut pending, 4);
    queue.abandon(&mut pending, posted);
    assert!(pending.cancelled && pending.next.is_empty());
}

#[test]
fn clearing_forgets_what_was_kept() {
    let mut long = pipe([Next::Done(Ok(()), vec![1; 8]), Next::Done(Ok(()), vec![2])]);
    let mut queue = InQueue::default();
    let mut buffer = [0; 4];
    queue.read(&mut long, &mut buffer, WAIT).unwrap();
    queue.clear();
    assert_eq!(queue.read(&mut long, &mut buffer, WAIT), Ok(1));
    assert_eq!(buffer[0], 2);
}

#[test]
fn configuration_one_is_selected_only_for_interface_zero() {
    assert!(needs_configuration(Some(2), 0) && needs_configuration(None, 0));
    assert!(!needs_configuration(Some(1), 0));
    assert!(!needs_configuration(Some(2), 3), "never on the DS339");
}
