//! The two HTML pages of the original.

use std::fmt::Write;

use crate::ProfileSummary;

/// Style and title of the list page, as the original writes them. It closes one `div`
/// more than it opens, so the grid is as wide as the window: kept, to look the same.
const HEAD: &str = include_str!("../pages/index-head.html");
const NO_PROFILES: &str = include_str!("../pages/index-empty-state.html");
const TAIL: &str = "    </div>\n</body>\n</html>\n";
/// A copy of `InfoPanel/index.html`.
const VIEWER: &str = include_str!("../pages/viewer.html");

/// `HttpUtility.HtmlEncode` of .NET: the five special characters, and by number the
/// upper half of Latin-1 and what lies beyond the Basic Multilingual Plane.
fn encode_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '\u{a0}'..='\u{ff}' | '\u{10000}'.. => {
                // Writing to a String cannot fail.
                let _ = write!(out, "&#{};", u32::from(character));
            }
            _ => out.push(character),
        }
    }
    out
}

/// One card. The link is relative, where the original writes the address it listens
/// on, which fails when the page is reached by another one: `localhost`, or the name
/// of a proxy listed in `allowed_hosts`.
fn card(index: usize, profile: &ProfileSummary) -> String {
    let number = index.saturating_add(1);
    let name = encode_html(&profile.name);
    let ProfileSummary { width, height, .. } = profile;
    format!(
        "        <a href='/{index}' class='profile-card'>
            <div class='profile-header'>
                <div class='profile-icon'>{number}</div>
                <div class='profile-title'>{name}</div>
            </div>
            <div class='profile-details'>
                <div class='detail-item'>
                    <div class='detail-label'>Width</div>
                    <div class='detail-value'>{width}px</div>
                </div>
                <div class='detail-item'>
                    <div class='detail-label'>Height</div>
                    <div class='detail-value'>{height}px</div>
                </div>
            </div>
        </a>
"
    )
}

/// The list of the profiles.
pub(crate) fn index(profiles: &[ProfileSummary]) -> String {
    let mut page = HEAD.to_owned();
    if profiles.is_empty() {
        page.push_str(NO_PROFILES);
    } else {
        page.push_str("        <div class='profiles-grid'>\n");
        let cards = profiles.iter().enumerate().map(|(i, p)| card(i, p));
        page.extend(cards);
        page.push_str("        </div>\n");
    }
    page.push_str(TAIL);
    page
}

/// The page of one profile; it takes the position from its own address.
pub(crate) fn viewer(refresh_rate_ms: i32) -> String {
    VIEWER.replace("{{REFRESH_RATE}}", &refresh_rate_ms.to_string())
}
