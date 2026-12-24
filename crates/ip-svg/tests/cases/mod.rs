//! SVG files built to end or to stall whoever draws them: those of the adversarial review
//! (drawn by Skia inside the program they took up to 127 s a frame and 5.9 GB) and of
//! the three rounds before it.

mod bombs;
mod filters;
mod references;

pub const RECT: &str = "<rect width=\"1000\" height=\"1000\" fill=\"#fff\"/>";
/// A region that covers the whole document.
pub const WHOLE: &str = "x=\"0\" y=\"0\" width=\"1000\" height=\"1000\"";

pub type Case = (String, Vec<u8>);

/// A document of 1000 by 1000 around `body`.
pub fn file(name: &str, body: &str) -> Case {
    sized(name, "width=\"1000\" height=\"1000\"", body)
}

pub fn sized(name: &str, root: &str, body: &str) -> Case {
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         {root}>{body}</svg>"
    );
    (name.to_owned(), svg.into_bytes())
}

pub fn all() -> Vec<Case> {
    let mut all = shapes();
    all.extend(filters::cases());
    all.extend(references::cases());
    all.extend(bombs::cases());
    all
}

/// Dashes, strokes and sizes.
fn shapes() -> Vec<Case> {
    let dash = |name: &str, path: &str, stroke: u32, dashes: &str, more: &str| {
        let body = format!(
            "<path d=\"{path}\" stroke=\"#fff\" stroke-width=\"{stroke}\" \
             stroke-dasharray=\"{dashes}\" {more} fill=\"none\"/>"
        );
        file(name, &body)
    };
    let curve = "M0 500C1000 0 0 0 1000 500";
    let round = "<path d=\"M0 500H1000\" stroke=\"#fff\" stroke-width=\"900\" \
                 stroke-dasharray=\"0.0011\" stroke-linecap=\"round\" fill=\"none\"/>";
    let many = "1 2 ".repeat(20_000);
    let strokes = "<path d=\"M0 0H1000\" stroke=\"#fff\"/>".repeat(300);
    let vertices: String = (0..100_000_u64)
        .map(|i| format!("L{} {}", i * 7919 % 1000, i * 104_729 % 1000))
        .collect();
    vec![
        dash("dash1", "M0 0H100000", 2000, "0.11", ""),
        dash("dashcurve", curve, 1000, "0.002", ""),
        dash("dashline", "M0 500H1000", 900, "0.0011", ""),
        file("dash20", &round.repeat(20)),
        file(
            "dasharr",
            &format!("<g stroke-dasharray=\"{many}\">{strokes}</g>"),
        ),
        file(
            "strokehuge",
            "<path d=\"M0 0C1e6 1e6 -1e6 1e6 0 0\" stroke=\"#fff\" stroke-width=\"1e9\"/>\
             <circle r=\"1e8\" cx=\"1e8\" stroke=\"#fff\" stroke-width=\"1e8\"/>",
        ),
        file(
            "fan_circles",
            &format!(
                "<path d=\"M0 0{vertices}\" fill=\"#fff\" stroke=\"#000\" stroke-width=\"300\" \
                 stroke-linejoin=\"round\"/>"
            ),
        ),
        sized("huge", "width=\"1e9\" height=\"1e9\"", RECT),
        sized("hugebox", "width=\"1e30\" height=\"1e30\"", RECT),
        sized("tiny", "width=\"1e-9\" height=\"1e-9\"", RECT),
        file(
            "hugegroup",
            &format!(
                "<g opacity=\"0.5\" transform=\"scale(1e18)\">{RECT}{RECT}</g>\
                 <g transform=\"matrix(0 0 0 0 0 0)\">{RECT}</g>\
                 <g transform=\"rotate(45) skewX(89.99999) scale(1e30 1e-30)\" opacity=\".5\">\
                 {RECT}</g>"
            ),
        ),
    ]
}
