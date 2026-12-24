use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ip_frame::{
    AlphaType, Frame, JpegEncoder, JpegError, JpegSettings, PixelFormat, RustJpegEncoder,
};
use ip_model::WebServerSettings;
use ip_web::{Limits, PanelSource, ProfileSummary, Server};

/// Profiles and their pictures, changed by the test while the server runs.
#[derive(Default)]
pub struct Source {
    pub profiles: Mutex<Vec<ProfileSummary>>,
    pub frames: Mutex<Vec<Option<Arc<Frame>>>>,
    pub rate: AtomicI32,
    pub asked: AtomicUsize,
    /// Calls to `profiles` and to `refresh_rate_ms`.
    pub listed: AtomicUsize,
    pub rated: AtomicUsize,
    /// What the server said it could not encode.
    pub failures: Mutex<Vec<(usize, String)>>,
    /// How long `frame` takes.
    pub delay_ms: AtomicU64,
}

impl Source {
    pub fn with(profiles: &[(&str, i32, i32)]) -> Arc<Self> {
        let source = Self::default();
        source.rate.store(66, Ordering::SeqCst);
        for &(name, width, height) in profiles {
            let name = name.to_owned();
            let summary = ProfileSummary {
                name,
                width,
                height,
            };
            source.profiles.lock().unwrap().push(summary);
            source.frames.lock().unwrap().push(None);
        }
        Arc::new(source)
    }

    pub fn show(&self, index: usize, frame: Frame) {
        self.frames.lock().unwrap()[index] = Some(Arc::new(frame));
    }
}

impl PanelSource for Source {
    fn profiles(&self) -> Vec<ProfileSummary> {
        self.listed.fetch_add(1, Ordering::SeqCst);
        self.profiles.lock().unwrap().clone()
    }

    fn frame(&self, index: usize) -> Option<Arc<Frame>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let delay = self.delay_ms.load(Ordering::SeqCst);
        thread::sleep(Duration::from_millis(delay));
        self.frames.lock().unwrap().get(index)?.clone()
    }

    fn failed(&self, index: usize, error: &dyn Error) {
        let told = (index, error.to_string());
        self.failures.lock().unwrap().push(told);
    }

    fn refresh_rate_ms(&self) -> i32 {
        self.rated.fetch_add(1, Ordering::SeqCst);
        self.rate.load(Ordering::SeqCst)
    }
}

/// The pure Rust encoder, counted, and made slow or failing on request.
#[derive(Default, Clone)]
pub struct Jpeg {
    pub encoded: Arc<AtomicUsize>,
    pub fail: Arc<AtomicBool>,
    pub slow: bool,
    /// Holds the encoder for as long as the test keeps it locked.
    pub gate: Arc<Mutex<()>>,
}

impl JpegEncoder for Jpeg {
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        self.encoded.fetch_add(1, Ordering::SeqCst);
        if self.slow {
            thread::sleep(Duration::from_millis(100));
        }
        drop(self.gate.lock());
        if self.fail.load(Ordering::SeqCst) {
            return Err(JpegError::Encoder("broken".to_owned()));
        }
        RustJpegEncoder.encode(frame, settings)
    }
}

/// An opaque frame of one gray level.
pub fn frame(width: u32, height: u32, level: u8) -> Frame {
    let data = [level, level, level, 255].repeat((width * height) as usize);
    Frame::new(
        width,
        height,
        PixelFormat::Bgra8888,
        AlphaType::Opaque,
        data,
    )
    .unwrap()
}

/// A server on a free local port.
pub fn start(source: &Arc<Source>) -> Server {
    start_with(source, Jpeg::default(), Limits::default())
}

pub fn start_with(source: &Arc<Source>, jpeg: Jpeg, limits: Limits) -> Server {
    let settings = WebServerSettings {
        listen_port: 0,
        ..WebServerSettings::default()
    };
    Server::start_with_limits(&settings, source.clone(), Box::new(jpeg), limits).unwrap()
}
