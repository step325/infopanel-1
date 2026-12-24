//! An encoder that writes files of chosen sizes and remembers what it was asked.

use std::sync::Mutex;
use std::time::Duration;

use ip_frame::{Frame, JpegEncoder, JpegError, JpegSettings};
use ip_transport::FakeClock;

/// Sizes of the Skia files of the oracle (`jpeg_lengths.txt`): the red frame at
/// quality 90 and the black layer at quality 95.
pub const RED: usize = 5688;
pub const BLACK: usize = 5684;

/// One encoding: width, height, first pixel and quality.
pub type Call = (u32, u32, [u8; 4], u8);
/// Length of a file from its quality.
type Sizes = fn(u8) -> usize;

/// How an encoding can go wrong.
#[derive(Clone, Copy)]
pub enum Fault {
    Error,
    Panic,
}

#[derive(Default)]
pub struct FakeEncoder {
    calls: Mutex<Vec<Call>>,
    /// Length of the file for each quality; the sizes of the oracle if unset.
    sizes: Mutex<Option<Sizes>>,
    /// Time an encoding takes, on this clock.
    takes: Mutex<Option<(FakeClock, Duration)>>,
    /// What goes wrong with the next encoding.
    fault: Mutex<Option<Fault>>,
    /// Whether every encoding fails.
    broken: Mutex<bool>,
}

impl FakeEncoder {
    pub fn resize(&self, size: Sizes) {
        *self.sizes.lock().unwrap() = Some(size);
    }

    pub fn slow(&self, clock: &FakeClock, takes: Duration) {
        *self.takes.lock().unwrap() = Some((clock.clone(), takes));
    }

    pub fn fail_next(&self, fault: Fault) {
        *self.fault.lock().unwrap() = Some(fault);
    }

    pub fn break_for_good(&self) {
        *self.broken.lock().unwrap() = true;
    }

    pub fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }

    /// The qualities asked for, in order.
    pub fn qualities(&self) -> Vec<u8> {
        self.calls().iter().map(|call| call.3).collect()
    }
}

impl JpegEncoder for FakeEncoder {
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        let pixel = frame.data()[..4].try_into().unwrap();
        let call = (frame.width(), frame.height(), pixel, settings.quality);
        self.calls.lock().unwrap().push(call);
        if let Some((clock, takes)) = self.takes.lock().unwrap().clone() {
            clock.advance(takes);
        }
        let fault = self.fault.lock().unwrap().take();
        if *self.broken.lock().unwrap() {
            return Err(JpegError::Encoder("broken".to_owned()));
        }
        match fault {
            Some(Fault::Error) => return Err(JpegError::Encoder("broken".to_owned())),
            Some(Fault::Panic) => panic!("broken encoder"),
            None => {}
        }
        let length = match *self.sizes.lock().unwrap() {
            Some(size) => size(settings.quality),
            None if settings.quality == 95 => BLACK,
            None => RED,
        };
        let mut file = vec![settings.quality; length];
        file[..2].copy_from_slice(&[0xff, 0xd8]);
        Ok(file)
    }
}
