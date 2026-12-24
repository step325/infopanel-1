//! The pictures made for a panel.

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_panels::FramePlan;

use super::made;

/// 03-66: the frame of the profile takes the size, turn and pixels of the panel;
/// those of a BeadaPanel are rounded to RGB565 as Skia does.
#[test]
fn the_picture_is_what_the_panel_takes() {
    // Two pixels side by side, BGRA: a dark blue and a red.
    let data = vec![7, 0, 0, 255, 0, 0, 255, 255];
    let format = PixelFormat::Bgra8888;
    let frame = Frame::new(2, 1, format, AlphaType::Premultiplied, data).unwrap();
    let plan = |format, rotation, size: (u32, u32)| FramePlan {
        width: size.0,
        height: size.1,
        format,
        alpha: AlphaType::Opaque,
        rotation,
    };
    let beada = plan(PixelFormat::Rgb565Le, Rotation::None, (2, 1));
    let picture = made(&frame, &beada).unwrap();
    // 7 of 255 is 0.85 of 31: rounded up to 1, where truncation gives 0.
    assert_eq!(picture.data(), [0x01, 0x00, 0x00, 0xF8]);
    let turned = plan(PixelFormat::Rgba8888, Rotation::Deg90, (1, 2));
    let picture = made(&frame, &turned).unwrap();
    assert_eq!((picture.width(), picture.height()), (1, 2));
    assert_eq!(picture.format(), PixelFormat::Rgba8888);
    assert_eq!(picture.data(), [0, 0, 7, 255, 255, 0, 0, 255]);
}
