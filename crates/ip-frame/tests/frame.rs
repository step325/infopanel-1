//! Construction, black frames and the change version.

use ip_frame::{AlphaType, Frame, FrameError, PixelFormat};

#[test]
fn a_buffer_of_the_wrong_length_is_rejected() {
    let result = Frame::new(2, 2, PixelFormat::Rgb888, AlphaType::Opaque, vec![0; 11]);
    assert_eq!(
        result.err(),
        Some(FrameError::BufferLength {
            expected: 12,
            actual: 11
        })
    );
}

#[test]
fn empty_and_oversized_frames_are_rejected() {
    let empty = Frame::black(0, 4, PixelFormat::Rgba8888);
    assert_eq!(
        empty.err(),
        Some(FrameError::Dimensions {
            width: 0,
            height: 4
        })
    );
    let huge = Frame::black(u32::MAX, u32::MAX, PixelFormat::Rgba8888);
    assert!(matches!(huge, Err(FrameError::Dimensions { .. })));
}

#[test]
fn uyvy_needs_an_even_width() {
    let odd = Frame::black(3, 1, PixelFormat::Uyvy);
    assert_eq!(odd.err(), Some(FrameError::OddWidth(3)));
}

/// Black is `80 10 80 10` in UYVY (a zeroed buffer would be green), as in the
/// Linux port; alpha is 255 in the 32 bit formats.
#[test]
fn black_depends_on_the_format() {
    let black = |format| Frame::black(2, 1, format).expect("frame").into_data();
    assert_eq!(black(PixelFormat::Uyvy), [0x80, 0x10, 0x80, 0x10]);
    assert_eq!(black(PixelFormat::Rgba8888), [0, 0, 0, 255, 0, 0, 0, 255]);
    assert_eq!(black(PixelFormat::Bgra8888), [0, 0, 0, 255, 0, 0, 0, 255]);
    assert_eq!(black(PixelFormat::Rgb565Be), [0; 4]);
    assert_eq!(black(PixelFormat::Bgr888), [0; 6]);
}

#[test]
fn the_version_changes_only_when_the_pixels_may_change() {
    let mut frame = Frame::black(2, 2, PixelFormat::Rgb888).expect("frame");
    let other = Frame::black(2, 2, PixelFormat::Rgb888).expect("frame");
    assert_ne!(frame.version(), other.version());
    let before = frame.version();
    assert_eq!(frame.data().len(), 12);
    assert_eq!(frame.clone().version(), before);
    frame.data_mut()[0] = 9;
    assert!(frame.version() > before);
}

#[test]
fn a_frame_declares_its_shape() {
    let frame = Frame::black(3, 2, PixelFormat::Rgb565Le).expect("frame");
    assert_eq!((frame.width(), frame.height(), frame.stride()), (3, 2, 6));
    assert_eq!(frame.format(), PixelFormat::Rgb565Le);
    assert_eq!(frame.alpha(), AlphaType::Opaque);
}

/// Fitting the picture to the panel is the renderer's job (PIANO.md); a driver
/// refuses a frame of any other size.
#[test]
fn a_frame_of_the_wrong_size_is_refused() {
    let frame = Frame::black(100, 100, PixelFormat::Rgba8888).expect("frame");
    assert_eq!(frame.require_size(100, 100), Ok(()));
    let wrong = FrameError::Size {
        expected: (200, 50),
        actual: (100, 100),
    };
    assert_eq!(frame.require_size(200, 50), Err(wrong));
}
