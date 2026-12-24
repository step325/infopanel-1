//! What goes between the program and the helper.
//!
//! The request is one line on the standard input of the helper, `measure`, `natural` or
//! `size <width> <height>`, followed by the file up to the end. The answer to `measure`
//! is a box of nothing and no pixels: only the natural size is told.
//!
//! The answer is one line,
//! `ok <natural width> <natural height> <width> <height> <left> <top> <right> <bottom>`,
//! followed by the pixels, or `error <reason>`. The pixels are BGRA with premultiplied
//! alpha, rows from the top without padding, of `left + width + right` by
//! `top + height + bottom`: the box of `width` by `height` the picture was stretched
//! into, and around it what of the picture leaves that box, which the original draws too.
//! A picture without a natural size is empty: a box of nothing and no pixels.

/// The longest side of a surface, so 16 Mi pixels at most.
pub const MAX_SIDE: u32 = 4096;

/// The size a picture is asked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Request {
    /// No pixels: only what the natural size is, which costs no surface.
    Measure,
    /// Its natural size, reduced in proportion when beyond [`MAX_SIDE`].
    Natural,
    /// A box of this width and height, both from 1 to [`MAX_SIDE`].
    Size(u32, u32),
}

/// A drawn SVG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The natural size of the SVG.
    pub natural: (i32, i32),
    /// The box the SVG was stretched into.
    pub size: (u32, u32),
    /// How far the pixels go beyond the box: left, top, right, bottom.
    pub margins: [u32; 4],
    /// BGRA with premultiplied alpha, [`width`](Picture::width) by
    /// [`height`](Picture::height).
    pub pixels: Vec<u8>,
}

impl Picture {
    /// The width of the pixels, margins included.
    pub fn width(&self) -> u32 {
        self.size.0 + self.margins[0] + self.margins[2]
    }

    /// The height of the pixels, margins included.
    pub fn height(&self) -> u32 {
        self.size.1 + self.margins[1] + self.margins[3]
    }
}

/// The size of `width` by `height` made to fit in [`MAX_SIDE`], in proportion; nothing
/// when a side is not positive.
pub fn fit(width: i32, height: i32) -> (u32, u32) {
    let (Ok(width @ 1..), Ok(height @ 1..)) = (u64::try_from(width), u64::try_from(height)) else {
        return (0, 0);
    };
    let longest = width.max(height).max(u64::from(MAX_SIDE));
    let side = |side: u64| {
        let fitted = (side * u64::from(MAX_SIDE) + longest / 2) / longest;
        // No more than `MAX_SIDE`, as `side` is no more than `longest`.
        fitted.max(1) as u32
    };
    (side(width), side(height))
}

impl Request {
    pub(crate) fn line(self) -> String {
        match self {
            Self::Measure => "measure\n".to_owned(),
            Self::Natural => "natural\n".to_owned(),
            Self::Size(width, height) => format!("size {width} {height}\n"),
        }
    }

    pub(crate) fn parse(line: &str) -> Option<Self> {
        let mut fields = line.strip_suffix('\n')?.split(' ');
        let request = match fields.next()? {
            "measure" => Self::Measure,
            "natural" => Self::Natural,
            "size" => Self::Size(fields.next()?.parse().ok()?, fields.next()?.parse().ok()?),
            _ => return None,
        };
        fields.next().is_none().then_some(request)
    }

    pub(crate) fn within_limits(self) -> bool {
        let side = |side| (1..=MAX_SIDE).contains(&side);
        match self {
            Self::Measure | Self::Natural => true,
            Self::Size(width, height) => side(width) && side(height),
        }
    }

    /// The box of a picture of `natural` size asked so.
    pub(crate) fn box_of(self, natural: (i32, i32)) -> (u32, u32) {
        let fitted = fit(natural.0, natural.1);
        match self {
            Self::Measure => (0, 0),
            Self::Size(width, height) if fitted != (0, 0) => (width, height),
            _ => fitted,
        }
    }
}

/// The first line of an answer that carries a picture.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Header {
    pub(crate) natural: (i32, i32),
    pub(crate) size: (u32, u32),
    pub(crate) margins: [u32; 4],
}

/// Whether a box side and its two margins are within the limits.
fn fits(side: u32, before: u32, after: u32) -> bool {
    let total = u64::from(before) + u64::from(side) + u64::from(after);
    before <= side / 2 && after <= side / 2 && total <= u64::from(MAX_SIDE)
}

impl Header {
    pub(crate) fn line(&self) -> String {
        let (natural, size) = (self.natural, self.size);
        let [left, top, right, bottom] = self.margins;
        format!(
            "ok {} {} {} {} {left} {top} {right} {bottom}\n",
            natural.0, natural.1, size.0, size.1
        )
    }

    /// The header of `line`, without its end, if it answers `request`: nothing it
    /// declares is larger than what was asked for allows.
    pub(crate) fn parse(line: &str, request: Request) -> Option<Self> {
        let mut fields = line.strip_prefix("ok ")?.split(' ');
        let natural = (fields.next()?.parse().ok()?, fields.next()?.parse().ok()?);
        let mut next = || fields.next()?.parse::<u32>().ok();
        let size = (next()?, next()?);
        let margins = [next()?, next()?, next()?, next()?];
        let [left, top, right, bottom] = margins;
        let asked = size == request.box_of(natural);
        let within = fits(size.0, left, right) && fits(size.1, top, bottom);
        let header = Self {
            natural,
            size,
            margins,
        };
        (asked && within && fields.next().is_none()).then_some(header)
    }

    /// How many bytes of pixels follow.
    pub(crate) fn length(&self) -> usize {
        let [left, top, right, bottom] = self.margins;
        let width = (left + self.size.0 + right) as usize;
        width * (top + self.size.1 + bottom) as usize * 4
    }
}

#[cfg(test)]
mod tests {
    use super::{Header, MAX_SIDE, Request};

    #[test]
    fn a_request_is_read_as_it_is_written() {
        let asked = [
            Request::Measure,
            Request::Natural,
            Request::Size(1, MAX_SIDE),
        ];
        for request in asked {
            assert_eq!(Request::parse(&request.line()), Some(request));
        }
        for line in ["natural", "size 1\n", "size 1 2 3\n", "size -1 2\n", "\n"] {
            assert_eq!(Request::parse(line), None, "{line:?}");
        }
    }

    #[test]
    fn a_header_must_answer_what_was_asked() {
        let line = "ok 20 10 40 20 20 10 0 0";
        let found = Header::parse(line, Request::Size(40, 20));
        assert_eq!(found.map(|header| header.length()), Some(60 * 30 * 4));
        assert!(Header::parse(line, Request::Natural).is_none());
        assert!(Header::parse(line, Request::Size(40, 21)).is_none());
    }
}
