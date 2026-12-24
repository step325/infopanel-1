//! The About page (`AboutPage.xaml`, `AboutViewModel.cs`): the license and the credits
//! of the original, and the libraries this program is really made of.

pub(crate) const HEADING: &str = "About";
pub(crate) const LICENSE: &str = "GNU General Public License v3.0. Copyright © 2024 Habib Rehman.";
pub(crate) const FORK: &str =
    "This is a rewrite of InfoPanel in Rust, made in a fork of the original project.";
pub(crate) const ORIGINAL: &str = "Original project";
pub(crate) const ORIGINAL_URL: &str = "https://github.com/habibrehmansg/infopanel";
pub(crate) const THIS_FORK: &str = "This fork";
pub(crate) const FORK_URL: &str = "https://github.com/step325/infopanel-1";
pub(crate) const HWINFO: &str = "Download HWiNFO";
pub(crate) const HWINFO_URL: &str = "https://www.hwinfo.com/";
pub(crate) const PEOPLE_TITLE: &str = "People";
pub(crate) const PEOPLE_HELP: &str =
    "Fellow humans who helped and continue to make InfoPanel great.";
pub(crate) const LICENSES_TITLE: &str = "Licenses";
pub(crate) const LICENSES_HELP: &str = "Software and licenses used.";

/// `AboutViewModel.cs:351-391`.
pub(crate) const PEOPLE: [(&str, &str); 7] = [
    ("F3NN3X", "For the countless support and awesome plugins."),
    (
        "/u/ME5ER",
        "Special thanks for patiently troubleshooting the early and buggy software \
         iterations over extended periods.",
    ),
    (
        "/u/DRA6N",
        "Better known as RobOnTwoWheels our CM on Discord, without whom it would not have \
         existed.",
    ),
    ("Boredape", "For your graphical musings."),
    (
        "emaspa (bubbl3 on Discord)",
        "For numerous contributions including additional USB LCD panel support, the log \
         viewer, hotkeys, plugin config UI, and many other improvements.",
    ),
    (
        "fweepa",
        "For program-specific panels (auto show/hide by foreground app), the glowing text \
         effect, and other feature contributions.",
    ),
    (
        "Everyone else",
        "For those that messaged me or posted your questions, feedback and panel designs on \
         Reddit, HWiNFO forums and Discord.",
    ),
];

/// A piece of software and its license.
pub(crate) struct License {
    pub name: &'static str,
    pub license: &'static str,
    pub url: &'static str,
}

const fn of(name: &'static str, license: &'static str, url: &'static str) -> License {
    License { name, license, url }
}

const EITHER: &str = "MIT or Apache License 2.0";
const MIT: &str = "MIT License";
const APACHE: &str = "Apache License 2.0";
const MPL: &str = "Mozilla Public License Version 2.0";

/// The Rust libraries by the name of their crate, then what they bring along and the
/// programs of .NET shipped beside this one.
#[rustfmt::skip]
pub(crate) const LICENSES: &[License] = &[
    of("base64", EITHER, "https://github.com/marshallpierce/rust-base64"),
    of("cap", EITHER, "https://github.com/alecmocatta/cap"),
    of("cbc", EITHER, "https://github.com/RustCrypto/block-modes"),
    of("des", EITHER, "https://github.com/RustCrypto/block-ciphers"),
    of("eframe", EITHER, "https://github.com/emilk/egui"),
    of("encoding_rs", "(Apache 2.0 or MIT) and BSD 3-Clause", "https://github.com/hsivonen/encoding_rs"),
    of("getrandom", EITHER, "https://github.com/rust-random/getrandom"),
    of("harfrust", MIT, "https://github.com/harfbuzz/harfrust"),
    of("hidapi", MIT, "https://github.com/ruabmbua/hidapi-rs"),
    of("httparse", EITHER, "https://github.com/seanmonstar/httparse"),
    of("jpeg-encoder", "(MIT or Apache 2.0) and IJG", "https://github.com/vstroebel/jpeg-encoder"),
    of("jiff", "Unlicense or MIT", "https://github.com/BurntSushi/jiff"),
    of("libc", EITHER, "https://github.com/rust-lang/libc"),
    of("nusb", EITHER, "https://github.com/kevinmehall/nusb"),
    of("png", EITHER, "https://github.com/image-rs/image-png"),
    of("quick-xml", MIT, "https://github.com/tafia/quick-xml"),
    of("rfd", MIT, "https://github.com/PolyMeilex/rfd"),
    of("resvg", EITHER, "https://github.com/linebender/resvg"),
    of("rlimit", MIT, "https://github.com/Nugine/rlimit"),
    of("serde", EITHER, "https://github.com/serde-rs/serde"),
    of("serde_json", EITHER, "https://github.com/serde-rs/json"),
    of("serialport", MPL, "https://github.com/serialport/serialport-rs"),
    of("skia-safe", MIT, "https://github.com/rust-skia/rust-skia"),
    of("thiserror", EITHER, "https://github.com/dtolnay/thiserror"),
    of("tiny-skia", "BSD 3-Clause License", "https://github.com/linebender/tiny-skia"),
    of("unicode-bidi", EITHER, "https://github.com/servo/unicode-bidi"),
    of("unicode-linebreak", APACHE, "https://github.com/axelf4/unicode-linebreak"),
    of("unicode-segmentation", EITHER, "https://github.com/unicode-rs/unicode-segmentation"),
    of("ureq", EITHER, "https://github.com/algesten/ureq"),
    of("usvg", EITHER, "https://github.com/linebender/resvg"),
    of("windows", EITHER, "https://github.com/microsoft/windows-rs"),
    of("windows-sys", EITHER, "https://github.com/microsoft/windows-rs"),
    of("winit", APACHE, "https://github.com/rust-windowing/winit"),
    of("zip", MIT, "https://github.com/zip-rs/zip2"),
    of("zune-jpeg", "MIT, Apache 2.0 or Zlib", "https://github.com/etemesi254/zune-image"),
    of("Skia", "BSD 3-Clause License", "https://skia.org/"),
    of("Ubuntu font", "Ubuntu Font Licence 1.0", "https://design.ubuntu.com/font"),
    of("Hack font", "MIT and Bitstream Vera License", "https://github.com/source-foundry/Hack"),
    of("Noto Emoji font", "SIL Open Font License 1.1", "https://github.com/googlefonts/noto-emoji"),
    of("emoji-icon-font", MIT, "https://github.com/jslegers/emoji-icon-font"),
    of("TuringSmartScreenLib", "MIT License. Copyright © 2021 machi_pon.", "https://github.com/usausa/turing-smart-screen"),
    of("LibreHardwareMonitor", MPL, "https://github.com/LibreHardwareMonitor/LibreHardwareMonitor"),
    of("StreamJsonRpc", MIT, "https://github.com/microsoft/vs-streamjsonrpc"),
    of("MessagePack", MIT, "https://github.com/MessagePack-CSharp/MessagePack-CSharp"),
    of("Nerdbank.MessagePack", MIT, "https://github.com/AArnott/Nerdbank.MessagePack"),
    of("Serilog", APACHE, "https://github.com/serilog/serilog"),
    of("System.CommandLine", MIT, "https://github.com/dotnet/command-line-api"),
    of("AsyncKeyedLock", MIT, "https://github.com/MarkCiliaVincenti/AsyncKeyedLock"),
    of("ini-parser-netstandard", MIT, "https://github.com/rickyah/ini-parser"),
    of("NAudio", MIT, "https://github.com/naudio/NAudio"),
    of("OpenWeatherMap.Cache", MIT, "https://github.com/MarkCiliaVincenti/OpenWeatherMap.Cache"),
    of("Sentry", MIT, "https://github.com/getsentry/sentry-dotnet"),
    of("SkiaSharp", MIT, "https://github.com/mono/SkiaSharp"),
    of("FFmpeg", "LGPL or GPL, as built. Run as a separate program.", "https://ffmpeg.org/"),
    of("HWiNFO", "Licensed software. © Martin Malik, REALiX, s.r.o.", "https://www.hwinfo.com/"),
];

#[cfg(test)]
mod tests;
