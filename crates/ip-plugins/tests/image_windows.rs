//! The Win32 opener against a shared memory made by the test itself. Run with
//! `cargo xwin test`: under Wine it proves the calls, not the host nor real Windows.

#![cfg(windows)]
#![allow(unsafe_code, clippy::unwrap_used)]

mod image_memory;

use std::ptr;

use image_memory::descriptor;
use ip_plugins::{ImageError, ImageReader, RgbaImage, WindowsImageOpener};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_WRITE, MapViewOfFile, PAGE_READWRITE, UnmapViewOfFile,
};

/// The memory of a 2x1 image as the host leaves it, gone when dropped.
struct Published(HANDLE);

impl Published {
    fn new(name: &str) -> Self {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut bytes = Vec::new();
        for word in [1_u32, 2, 1, 0] {
            bytes.extend_from_slice(&word.to_ne_bytes());
        }
        bytes.extend([3; 8]);
        bytes.extend([4; 8]);
        // SAFETY: a new pagefile backed mapping; `wide` is NUL terminated and outlives
        // the call, and the view is at least `bytes.len()` long.
        unsafe {
            let mapping = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                ptr::null(),
                PAGE_READWRITE,
                0,
                bytes.len() as u32,
                wide.as_ptr(),
            );
            assert!(!mapping.is_null());
            let view = MapViewOfFile(mapping, FILE_MAP_WRITE, 0, 0, 0);
            assert!(!view.Value.is_null());
            ptr::copy_nonoverlapping(bytes.as_ptr(), view.Value.cast::<u8>(), bytes.len());
            UnmapViewOfFile(view);
            Self(mapping)
        }
    }
}

impl Drop for Published {
    fn drop(&mut self) {
        // SAFETY: the handle was opened by `new` and is closed only here.
        unsafe { CloseHandle(self.0) };
    }
}

fn name(test: &str) -> String {
    format!("ip-plugins-{}-{test}", std::process::id())
}

#[test]
fn the_active_buffer_is_read_even_after_the_writer_has_closed() {
    let name = name("read");
    let published = Published::new(&name);
    let image = descriptor("canvas", &name, 2, 1);
    let mut reader = ImageReader::open(&WindowsImageOpener, &image).unwrap();
    drop(published);
    let mut frame = RgbaImage::default();
    reader.read_into(&mut frame).unwrap();
    assert_eq!((frame.width, frame.pixels), (2, vec![4; 8]));
}

#[test]
fn a_missing_memory_or_one_too_small_cannot_be_opened() {
    let missing = descriptor("canvas", &name("missing"), 2, 1);
    let refused = ImageReader::open(&WindowsImageOpener, &missing);
    assert!(matches!(refused, Err(ImageError::Open(_))));

    let name = name("small");
    let _published = Published::new(&name);
    // More than the page the small object was rounded up to.
    let larger = descriptor("canvas", &name, 64, 64);
    let refused = ImageReader::open(&WindowsImageOpener, &larger);
    assert!(matches!(refused, Err(ImageError::Open(_))));
}
