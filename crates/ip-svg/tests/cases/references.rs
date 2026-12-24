//! Masks, clips, patterns and markers used inside one another.

use super::{Case, RECT, WHOLE, file};

/// `links` elements of one kind, each using the one before `uses` times, then one use.
fn chain(name: &str, kind: &str, links: usize, uses: usize) -> Case {
    let (open, attribute) = match kind {
        "mask" => (format!("maskUnits=\"userSpaceOnUse\" {WHOLE}"), "mask"),
        "clipPath" => (String::new(), "clip-path"),
        _ => (format!("patternUnits=\"userSpaceOnUse\" {WHOLE}"), "fill"),
    };
    let used = |link: usize| {
        let rect = match attribute {
            "fill" => RECT.replace(" fill=\"#fff\"", ""),
            _ => RECT.to_owned(),
        };
        rect.replace("/>", &format!(" {attribute}=\"url(#e{link})\"/>"))
    };
    let mut body = String::new();
    for link in 0..links {
        let inside = match link {
            0 => RECT.to_owned(),
            _ => used(link - 1).repeat(uses),
        };
        body += &format!("<{kind} id=\"e{link}\" {open}>{inside}</{kind}>");
    }
    file(name, &(body + &used(links - 1)))
}

/// Masks or clips that name the one before on themselves.
fn on_itself(name: &str, kind: &str, attribute: &str, links: usize) -> Case {
    let mut body = format!("<{kind} id=\"e0\">{RECT}</{kind}>");
    for link in 1..links {
        let before = link - 1;
        body += &format!("<{kind} id=\"e{link}\" {attribute}=\"url(#e{before})\">{RECT}</{kind}>");
    }
    let last = links - 1;
    body += &RECT.replace("/>", &format!(" {attribute}=\"url(#e{last})\"/>"));
    file(name, &body)
}

/// Three masks, each inside the one before, with a second element of one identifier.
fn round_masks() -> Case {
    let masks: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<mask id=\"c{i}\">{}</mask>",
                RECT.replace("/>", &format!(" mask=\"url(#c{next})\"/>"))
            )
        })
        .collect();
    let used = RECT.replace("/>", " mask=\"url(#c0)\"/>");
    file("round_masks", &format!("{masks}{used}<foo id=\"c1\"/>"))
}

fn through_links() -> Case {
    let patterns: String = (0..3)
        .map(|i| {
            let next = (i + 1) % 3;
            format!(
                "<pattern id=\"c{i}\" width=\"1\" height=\"1\">\
                 <text y=\"1\"><a fill=\"url(#c{next})\">x</a></text></pattern>"
            )
        })
        .collect();
    let used = RECT.replace("#fff", "url(#c0)");
    file("pattern_links", &(patterns + &used))
}

/// A marker of many shapes on every vertex of a long path.
fn markers() -> Case {
    let marker = "<path d=\"M0 0L1 1L0 1Z\"/>".repeat(300);
    let vertices: String = (1..8000)
        .map(|i| format!("L{} {}", i % 20, i % 19))
        .collect();
    let body = format!(
        "<marker id=\"m\" markerWidth=\"2\" markerHeight=\"2\">{marker}</marker>\
         <path d=\"M0 0{vertices}\" stroke=\"#000\" marker-mid=\"url(#m)\"/>"
    );
    file("markers", &body)
}

pub fn cases() -> Vec<Case> {
    let many = |name: &str, shapes: usize, uses: usize| {
        let used = RECT.replace("/>", " mask=\"url(#m)\"/>").repeat(uses);
        let body = format!(
            "<mask id=\"m\" maskUnits=\"userSpaceOnUse\" {WHOLE}>{}</mask>{used}",
            RECT.repeat(shapes)
        );
        file(name, &body)
    };
    let small = "<pattern id=\"p\" patternUnits=\"userSpaceOnUse\" width=\"0.01\" height=\"0.01\">\
                 <rect width=\"1\" height=\"1\" fill=\"#fff\"/></pattern>";
    let vast = "<pattern id=\"p\" patternUnits=\"userSpaceOnUse\" width=\"1e6\" height=\"1e6\">\
                <rect width=\"1000000\" height=\"1000000\" fill=\"#fff\"/></pattern>";
    let painted = RECT.replace("#fff", "url(#p)");
    let double = "<defs><g id=\"a\"/><g id=\"a\"><use xlink:href=\"#b\"/></g>\
                  <g id=\"b\"><g><use xlink:href=\"#c\"/></g></g>\
                  <g id=\"c\"><use xlink:href=\"#a\"/></g></defs><use xlink:href=\"#b\"/>";
    vec![
        chain("clipfan", "clipPath", 17, 2),
        chain("patfan", "pattern", 17, 2),
        chain("maskfan40", "mask", 40, 2),
        chain("clipfan40", "clipPath", 40, 2),
        chain("patfan40", "pattern", 40, 2),
        chain("maskchain28", "mask", 28, 1),
        chain("maskchain900", "mask", 900, 1),
        chain("clipchain900", "clipPath", 900, 1),
        chain("patchain900", "pattern", 900, 1),
        on_itself("selfmask5", "mask", "mask", 5),
        on_itself("selfclip900", "clipPath", "clip-path", 900),
        many("masks900", 30, 30),
        many("maskmany", 1100, 1100),
        file("patsmall", &format!("{small}{painted}")),
        file("pathuge", &format!("{vast}{painted}")),
        file("double_ids", double),
        round_masks(),
        through_links(),
        markers(),
    ]
}
