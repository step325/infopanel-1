//! An encoder whose files have the size a test asks for.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ip_frame::{Frame, JpegEncoder, JpegError, JpegSettings};

/// The pattern of `tools/oracle/thermalright`: never zero, so padding shows.
pub fn pattern(length: usize) -> Vec<u8> {
    (0..length).map(|i| (i % 251) as u8 + 1).collect()
}

#[derive(Default)]
pub struct FakeEncoder {
    /// Size of the file at any quality.
    pub size: AtomicUsize,
    /// Bytes added for each point of quality.
    pub per_point: AtomicUsize,
    /// Quality and first pixel of every frame encoded.
    pub seen: Mutex<Vec<(u8, [u8; 3])>>,
    /// Size and last pixel of every frame encoded.
    pub shapes: Mutex<Vec<(u32, u32, [u8; 3])>>,
}

impl FakeEncoder {
    pub fn sized(&self, size: usize) {
        self.size.store(size, Ordering::Relaxed);
    }

    pub fn qualities(&self) -> Vec<u8> {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .map(|call| call.0)
            .collect()
    }
}

impl JpegEncoder for FakeEncoder {
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        let pixel = frame.data()[..3].try_into().unwrap();
        self.seen.lock().unwrap().push((settings.quality, pixel));
        let data = frame.data();
        let last = data[data.len() - 4..data.len() - 1].try_into().unwrap();
        let shape = (frame.width(), frame.height(), last);
        self.shapes.lock().unwrap().push(shape);
        let points = usize::from(settings.quality) * self.per_point.load(Ordering::Relaxed);
        Ok(pattern(self.size.load(Ordering::Relaxed) + points))
    }
}
