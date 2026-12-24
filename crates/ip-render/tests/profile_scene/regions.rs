//! Where a scene may differ from its reference: the glyphs of small text, which the two
//! builds of Skia hint differently, and the edges of curved and slanted shapes, which they
//! antialias differently (`scenes.rs`, `engine.rs`). Everywhere else, straight frames,
//! guides, grid, marks and pictures included, a frame must be identical but for the coverage
//! rounding of a turned stroke (3 levels).

#![allow(dead_code)]

/// Left, top, width and height.
pub type Region = (usize, usize, usize, usize);

const RIGHT_END: Region = (564, 13, 65, 18);
const TABLE: Region = (12, 100, 188, 76);
const GRAPH: Region = (11, 195, 198, 50);
const DONUT: Region = (461, 183, 68, 66);
const STAR: Region = (559, 185, 66, 69);
const PILL_LEFT: Region = (129, 278, 14, 32);
const PILL_RIGHT: Region = (207, 278, 21, 32);
/// The turned square that leaves the profile, and its cut mark.
const EDGE: Region = (4, 312, 50, 48);

const EVERYTHING: &[Region] = &[RIGHT_END, TABLE, GRAPH, DONUT, STAR, PILL_LEFT, PILL_RIGHT];
const SELECTED: &[Region] = &[
    RIGHT_END, TABLE, GRAPH, DONUT, STAR, PILL_LEFT, PILL_RIGHT, EDGE,
];
/// At font scale 1 more texts are small enough to be hinted differently.
const SMALL_TEXT: &[Region] = &[
    (580, 13, 49, 13),
    (244, 19, 157, 13),
    (198, 68, 82, 14),
    (20, 288, 79, 17),
    TABLE,
    GRAPH,
    DONUT,
    STAR,
    PILL_LEFT,
    PILL_RIGHT,
];
/// Two capsules, the star, the centre pixel of one conic gradient, the turned capsule and
/// plus, and the translucent ellipse.
const SHAPES: &[Region] = &[
    (113, 8, 85, 21),
    (113, 66, 85, 21),
    (322, 101, 86, 75),
    (161, 222, 1, 1),
    (300, 356, 60, 60),
    (505, 365, 51, 66),
    (6, 366, 68, 48),
];
const HALF: &[Region] = &[
    (56, 3, 185, 87),
    (263, 49, 48, 20),
    (4, 50, 42, 35),
    (149, 177, 66, 72),
    (2, 182, 36, 26),
    (252, 182, 26, 34),
];

/// Scene, its regions, pixels over the tolerance allowed in them and worst channel
/// allowed: what was measured plus a fifth. The 255 of `shapes` is the single pixel at
/// the centre of a conic gradient. The `FPS` band differs by one level at most, so it has
/// no region at all.
pub const SCENES: [(&str, &[Region], usize, u8); 9] = [
    ("everything", EVERYTHING, 1990, 147),
    ("selection-on", SELECTED, 2100, 147),
    ("selection-off", SELECTED, 1980, 147),
    ("hover-inner", SMALL_TEXT, 2160, 108),
    ("shapes", SHAPES, 1240, 255),
    ("shapes-later", SHAPES, 1240, 255),
    ("shapes-half", HALF, 1480, 44),
    ("band", &[], 0, 1),
    ("band-narrow", &[], 0, 0),
];
