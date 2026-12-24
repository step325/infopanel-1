//! Changed rectangles against the original `SKBitmapComparison`, linked as it is.

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

use ip_frame::{Frame, FrameError, PixelFormat, Rect, SectorGrid, changed_rects};

fn numbers(text: &str) -> Vec<u32> {
    text.split([',', ' '])
        .filter(|n| !n.is_empty())
        .map(|n| n.parse().expect("number"))
        .collect()
}

fn paint(frame: &mut Frame, area: Rect) {
    let stride = frame.stride();
    let data = frame.data_mut();
    for y in area.y..area.y + area.height {
        let start = y as usize * stride + area.x as usize * 4;
        data[start..start + area.width as usize * 4].fill(255);
    }
}

#[test]
fn every_case_gives_the_rectangles_of_the_original() {
    let cases = include_str!("data/sectors.txt");
    assert_eq!(cases.lines().count(), 9);
    for line in cases.lines() {
        let mut parts = line.split('|');
        let head: Vec<&str> = parts.next().expect("head").split(' ').collect();
        let size = numbers(&head[1..].join(" "));
        let dirty = numbers(parts.next().expect("changes"));
        let found = numbers(parts.next().expect("rectangles"));
        let first = Frame::black(size[0], size[1], PixelFormat::Bgra8888).expect("frame");
        let mut second = first.clone();
        for area in dirty.as_chunks::<4>().0 {
            paint(&mut second, Rect::new(area[0], area[1], area[2], area[3]));
        }
        let grid = SectorGrid::new(size[2], size[3], size[4], size[5]);
        let expected: Vec<Rect> = found
            .as_chunks::<4>()
            .0
            .iter()
            .map(|r| Rect::new(r[0], r[1], r[2] - r[0], r[3] - r[1]))
            .collect();
        assert_eq!(
            changed_rects(&first, &second, grid).expect("diff"),
            expected,
            "{}",
            head[0]
        );
    }
}

#[test]
fn frames_that_cannot_be_compared_are_errors() {
    let grid = SectorGrid::new(20, 20, 40, 40);
    let small = Frame::black(4, 4, PixelFormat::Bgra8888).expect("frame");
    let wide = Frame::black(5, 4, PixelFormat::Bgra8888).expect("frame");
    let other = Frame::black(4, 4, PixelFormat::Rgba8888).expect("frame");
    let mismatch = Some(FrameError::Mismatch);
    assert_eq!(changed_rects(&small, &wide, grid).err(), mismatch);
    assert_eq!(changed_rects(&small, &other, grid).err(), mismatch);
    let empty = SectorGrid::new(0, 20, 40, 40);
    assert_eq!(
        changed_rects(&small, &small, empty).err(),
        Some(FrameError::EmptySector)
    );
}
