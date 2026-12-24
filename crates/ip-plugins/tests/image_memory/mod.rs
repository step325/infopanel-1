//! A shared memory and its opener in memory, for the tests of the images.

#![allow(dead_code)] // each test binary uses its own part
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::io;
use std::sync::{Arc, Mutex};

use ip_plugins::{ImageDescriptor, ImageMemory, ImageOpener};

/// What a writer does to the memory while the reader copies the pixels.
type Meanwhile = Box<dyn FnMut(&mut Vec<u8>) + Send>;

pub struct TestMemory {
    bytes: Mutex<Vec<u8>>,
    meanwhile: Mutex<Option<Meanwhile>>,
}

impl TestMemory {
    pub fn new(bytes: Vec<u8>) -> Arc<Self> {
        Arc::new(Self {
            bytes: Mutex::new(bytes),
            meanwhile: Mutex::new(None),
        })
    }

    /// A memory as the host creates it, every pixel byte of buffer `n` set to `fill[n]`.
    pub fn filled(width: u32, height: u32, active: u32, fill: [u8; 2]) -> Arc<Self> {
        let frame = (width * height * 4) as usize;
        let mut bytes = Vec::new();
        for word in [active, width, height, 0] {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes.extend(std::iter::repeat_n(fill[0], frame));
        bytes.extend(std::iter::repeat_n(fill[1], frame));
        Self::new(bytes)
    }

    /// Runs `change` after every copy of pixels, before the reader looks again.
    pub fn during_copies(&self, change: impl FnMut(&mut Vec<u8>) + Send + 'static) {
        *self.meanwhile.lock().unwrap() = Some(Box::new(change));
    }

    pub fn change(&self, change: impl FnOnce(&mut Vec<u8>)) {
        change(&mut self.bytes.lock().unwrap());
    }
}

impl ImageMemory for TestMemory {
    fn size(&self) -> usize {
        self.bytes.lock().unwrap().len()
    }

    fn active_index(&self) -> u32 {
        let bytes = self.bytes.lock().unwrap();
        u32::from_le_bytes(bytes[0..4].try_into().unwrap())
    }

    fn read(&self, offset: usize, into: &mut [u8]) -> bool {
        let mut bytes = self.bytes.lock().unwrap();
        let Some(from) = bytes.get(offset..offset + into.len()) else {
            return false;
        };
        into.copy_from_slice(from);
        let mut meanwhile = self.meanwhile.lock().unwrap();
        if let Some(change) = meanwhile.as_mut().filter(|_| offset >= 16) {
            change(&mut bytes);
        }
        true
    }
}

/// The memories that exist, by name, and the names asked for.
#[derive(Default, Clone)]
pub struct TestOpener {
    memories: Arc<Mutex<BTreeMap<String, Arc<TestMemory>>>>,
    asked: Arc<Mutex<Vec<(String, usize)>>>,
}

impl TestOpener {
    pub fn with(name: &str, memory: Arc<TestMemory>) -> Self {
        let opener = Self::default();
        opener.add(name, memory);
        opener
    }

    pub fn add(&self, name: &str, memory: Arc<TestMemory>) {
        self.memories
            .lock()
            .unwrap()
            .insert(name.to_owned(), memory);
    }

    pub fn asked(&self) -> Vec<(String, usize)> {
        self.asked.lock().unwrap().clone()
    }
}

impl ImageOpener for TestOpener {
    fn open(&self, name: &str, size: usize) -> io::Result<Arc<dyn ImageMemory>> {
        self.asked.lock().unwrap().push((name.to_owned(), size));
        let memories = self.memories.lock().unwrap();
        let memory = memories.get(name).cloned();
        let memory = memory.ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        Ok(memory)
    }
}

/// The descriptor the host would send for an image of this size.
pub fn descriptor(id: &str, name: &str, width: i32, height: i32) -> ImageDescriptor {
    ImageDescriptor {
        id: id.to_owned(),
        name: id.to_owned(),
        width,
        height,
        mmf_name: name.to_owned(),
        buffer_size: 16 + 2 * i64::from(width) * i64::from(height) * 4,
    }
}
