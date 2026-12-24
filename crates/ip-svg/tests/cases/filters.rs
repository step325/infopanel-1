//! Filters that cost far more than the file that asks for them.

use super::{Case, RECT, WHOLE, file};

/// A square through a filter of `primitives` over the whole document.
fn filtered(name: &str, primitives: &str) -> Case {
    let body = format!(
        "<filter id=\"f\" filterUnits=\"userSpaceOnUse\" {WHOLE}>{primitives}</filter>\
         <rect width=\"1000\" height=\"1000\" fill=\"#fff\" filter=\"url(#f)\"/>"
    );
    file(name, &body)
}

/// `count` primitives made by `one`, then a merge of them all.
fn merged(name: &str, count: usize, one: impl Fn(usize) -> String) -> Case {
    let mut all: String = (0..count).map(one).collect();
    let nodes: String = (0..count)
        .map(|i| format!("<feMergeNode in=\"r{i}\"/>"))
        .collect();
    all += &format!("<feMerge>{nodes}</feMerge>");
    filtered(name, &all)
}

fn blur(i: usize) -> String {
    let deviation = 1 + i % 300;
    format!("<feGaussianBlur in=\"SourceGraphic\" stdDeviation=\"{deviation}\" result=\"r{i}\"/>")
}

fn noise(i: usize) -> String {
    format!(
        "<feTurbulence baseFrequency=\"0.0{}\" result=\"r{i}\"/>",
        i + 1
    )
}

/// Blurs of one filter, shared by masks that are used many times.
fn shared_blur() -> Case {
    let blurs = "<feGaussianBlur stdDeviation=\"100\"/>".repeat(20);
    let blurred = "<rect width=\"1000\" height=\"1000\" fill=\"#fff\" filter=\"url(#f)\"/>";
    let masked = "<rect width=\"1000\" height=\"1000\" fill=\"#fff\" mask=\"url(#m)\"/>";
    let body = format!(
        "<filter id=\"f\" filterUnits=\"userSpaceOnUse\" {WHOLE}>{blurs}</filter>\
         <mask id=\"m\" maskUnits=\"userSpaceOnUse\" {WHOLE}>{}</mask>{}",
        blurred.repeat(10),
        masked.repeat(10),
    );
    file("blurfan", &body)
}

/// `depth` groups, each with opacity, a mask and a filter.
fn nested(name: &str, depth: usize) -> Case {
    let body = format!(
        "<filter id=\"f\" filterUnits=\"userSpaceOnUse\" {WHOLE}><feOffset/></filter>\
         <mask id=\"m\" maskUnits=\"userSpaceOnUse\" {WHOLE}>{RECT}</mask>\
         <style>g{{opacity:.9;mask:url(#m);filter:url(#f)}}</style>{}{RECT}{RECT}{}",
        "<g>".repeat(depth),
        "</g>".repeat(depth),
    );
    file(name, &body)
}

pub fn cases() -> Vec<Case> {
    let turbulence =
        |octaves: &str| format!("<feTurbulence baseFrequency=\"0.5\" numOctaves=\"{octaves}\"/>");
    let light = "<feDiffuseLighting><fePointLight x=\"1\" y=\"1\" z=\"9\"/></feDiffuseLighting>";
    let morph = |radius: u32| format!("<feMorphology operator=\"dilate\" radius=\"{radius}\"/>");
    vec![
        filtered("blur1", "<feGaussianBlur stdDeviation=\"500\"/>"),
        filtered(
            "blur100",
            &"<feGaussianBlur stdDeviation=\"500\"/>".repeat(100),
        ),
        filtered("blurhuge", "<feGaussianBlur stdDeviation=\"1e30\"/>"),
        filtered("morph", &morph(100_000)),
        filtered("morph100", &morph(250).repeat(100)),
        filtered("morph10", &"<feMorphology radius=\"250\"/>".repeat(10)),
        filtered("turb", &turbulence("1000000000")),
        filtered("turb8", &turbulence("8")),
        filtered("light100", &light.repeat(100)),
        shared_blur(),
        merged("merge400", 400, blur),
        merged("merge1500", 1500, blur),
        merged("mergeturb3000", 3000, noise),
        nested("nestall", 120),
        nested("nestall240", 240),
    ]
}
